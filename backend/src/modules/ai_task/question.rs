//! M12 Phase 3：AI 生成题编排。
//!
//! 与路线生成同构：校验项目 / 内容归属 → 事务外调 ai-service → 二次校验 →
//! 交给题库域单事务写入 `pending_review` 候选。**不 approve、不进入统计**。

use chrono::Utc;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_task::dto::PythonEnvelope;
use crate::modules::ai_task::question_dto::{
    GenerateQuestionsRequest, PythonQuestionBatch, PythonQuestionsRequest, QuestionGenerationData,
};
use crate::modules::ai_task::question_rules;
use crate::modules::question::ai;
use crate::shared::{AppError, AppResult};

pub async fn generate(
    state: &AppState,
    owner_id: Uuid,
    payload: GenerateQuestionsRequest,
) -> AppResult<QuestionGenerationData> {
    let req = question_rules::normalize_request(&payload)?;

    let project_name = match req.project_id {
        Some(project_id) => Some(
            sqlx::query_scalar::<_, String>(
                "SELECT name FROM learning_projects WHERE id = $1 AND owner_id = $2",
            )
            .bind(project_id)
            .bind(owner_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?,
        ),
        None => None,
    };

    let content_title = match req.content_id {
        Some(content_id) => Some(
            sqlx::query_scalar::<_, String>(
                "SELECT title FROM learning_contents WHERE id = $1 AND owner_id = $2",
            )
            .bind(content_id)
            .bind(owner_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("学习内容不存在".to_string()))?,
        ),
        None => None,
    };

    let body = PythonQuestionsRequest {
        question_type: req.question_type.as_str().to_string(),
        count: req.count,
        difficulty: req.difficulty,
        project_name,
        content_title,
        topic: req.topic.clone(),
        reference_text: req.reference_text.clone(),
    };

    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonEnvelope<PythonQuestionBatch> = state
        .ai_client
        .post_internal_with_llm("/internal/questions/generate", &body, llm.as_ref())
        .await?;
    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回题目草案".to_string()))?;

    let model = normalize_model(&data.model)?;
    let drafts = question_rules::validate_output(req.question_type, &data.questions)?;
    let content_ids: Vec<Uuid> = req.content_id.into_iter().collect();

    let items = ai::create_pending(&state.db, owner_id, &content_ids, &model, &drafts).await?;

    Ok(QuestionGenerationData {
        items,
        model,
        generated_at: Utc::now(),
    })
}

fn normalize_model(value: &str) -> AppResult<String> {
    let model = value.trim();
    if model.is_empty() {
        return Err(AppError::Upstream("ai-service 未返回模型标识".to_string()));
    }
    Ok(model.chars().take(200).collect())
}
