//! 项目优先级 AI 建议：只返回建议，不写项目权重。

use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_task::context;
use crate::modules::ai_task::dto::PythonEnvelope;
use crate::modules::ai_task::priority_dto::{
    PrioritySuggestionData, PrioritySuggestionRequest, PythonPriorityRequest,
    PythonPrioritySuggestion,
};
use crate::shared::{AppError, AppResult};

pub async fn suggest(
    state: &AppState,
    owner_id: Uuid,
    payload: PrioritySuggestionRequest,
) -> AppResult<PrioritySuggestionData> {
    let project = context::collect_project(&state.db, owner_id, Some(payload.project_id))
        .await?
        .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;

    let body = PythonPriorityRequest {
        project_name: project.name.clone(),
        project_description: project.description.clone(),
        deadline_type: project.deadline_type.clone(),
        deadline_at: project.deadline_at.clone(),
        project_context: Some(project),
    };

    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonEnvelope<PythonPrioritySuggestion> = state
        .ai_client
        .post_internal_with_llm("/internal/priority/suggest", &body, llm.as_ref())
        .await?;
    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回优先级建议".to_string()))?;

    if !(1..=5).contains(&data.suggested_level) {
        return Err(AppError::Upstream("优先级建议等级不合法".to_string()));
    }
    if data.rationale.trim().is_empty() || data.rationale.chars().count() > 500 {
        return Err(AppError::Upstream("优先级建议理由长度不合法".to_string()));
    }
    if !matches!(data.confidence.as_str(), "high" | "medium" | "low") {
        return Err(AppError::Upstream("优先级建议置信度不合法".to_string()));
    }

    Ok(PrioritySuggestionData {
        suggested_level: data.suggested_level,
        rationale: data.rationale.trim().to_string(),
        confidence: data.confidence,
        model: data.model,
        generated_at: chrono::Utc::now(),
    })
}
