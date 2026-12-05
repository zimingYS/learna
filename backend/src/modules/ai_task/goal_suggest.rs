//! AI 阶段目标建议：只返回草案，不写 project_goals。

use std::collections::HashSet;

use sqlx::PgPool;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_task::context;
use crate::modules::ai_task::dto::PythonEnvelope;
use crate::modules::ai_task::goal_suggest_dto::{
    GoalDraftItem, GoalSuggestionData, GoalSuggestionRequest, PythonGoalRequest,
    PythonGoalSuggestion,
};
use crate::shared::{AppError, AppResult};

pub const MAX_GOALS: usize = 5;
pub const MAX_TITLE_CHARS: usize = 200;
pub const MAX_CRITERIA: usize = 8;
pub const MAX_CRITERION_CHARS: usize = 300;

pub async fn suggest(
    state: &AppState,
    owner_id: Uuid,
    payload: GoalSuggestionRequest,
) -> AppResult<GoalSuggestionData> {
    let stage = fetch_stage(&state.db, owner_id, payload.project_id, payload.stage_id).await?;
    let existing_titles =
        fetch_existing_goal_titles(&state.db, payload.project_id, payload.stage_id).await?;
    let project = context::collect_project(&state.db, owner_id, Some(payload.project_id))
        .await?
        .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;

    let body = PythonGoalRequest {
        project_name: project.name.clone(),
        stage_name: stage.0,
        stage_description: stage.1,
        existing_goal_titles: existing_titles,
        project_context: Some(project),
    };

    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonEnvelope<PythonGoalSuggestion> = state
        .ai_client
        .post_internal_with_llm("/internal/goals/suggest", &body, llm.as_ref())
        .await?;
    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回阶段目标建议".to_string()))?;

    validate_goals(&data.goals, &body.existing_goal_titles)?;

    Ok(GoalSuggestionData {
        goals: data
            .goals
            .into_iter()
            .map(|goal| GoalDraftItem {
                title: goal.title.trim().to_string(),
                description: goal
                    .description
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty()),
                expected_result: goal
                    .expected_result
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty()),
                completion_criteria: goal
                    .completion_criteria
                    .into_iter()
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty())
                    .collect(),
                rationale: goal
                    .rationale
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty()),
            })
            .collect(),
        model: data.model,
        generated_at: chrono::Utc::now(),
    })
}

async fn fetch_stage(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    stage_id: Uuid,
) -> AppResult<(String, Option<String>)> {
    sqlx::query_as::<_, (String, Option<String>)>(
        r#"
        SELECT s.name, s.description
        FROM stages s
        JOIN roadmaps r ON r.id = s.roadmap_id
        JOIN learning_projects p ON p.id = r.project_id
        WHERE s.id = $1 AND r.project_id = $2 AND p.owner_id = $3
        "#,
    )
    .bind(stage_id)
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("阶段不存在".to_string()))
}

async fn fetch_existing_goal_titles(
    pool: &PgPool,
    project_id: Uuid,
    stage_id: Uuid,
) -> AppResult<Vec<String>> {
    let rows = sqlx::query_as::<_, (String,)>(
        "SELECT title FROM project_goals WHERE project_id = $1 AND stage_id = $2",
    )
    .bind(project_id)
    .bind(stage_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|row| row.0).collect())
}

fn validate_goals(
    goals: &[crate::modules::ai_task::goal_suggest_dto::PythonGoalDraft],
    existing_titles: &[String],
) -> AppResult<()> {
    if goals.is_empty() || goals.len() > MAX_GOALS {
        return Err(AppError::Upstream(format!(
            "ai-service 返回的阶段目标数量必须在 1–{MAX_GOALS} 之间"
        )));
    }
    let mut seen = HashSet::with_capacity(goals.len());
    for goal in goals {
        let title = goal.title.trim();
        if title.is_empty() || title.chars().count() > MAX_TITLE_CHARS {
            return Err(AppError::Upstream("阶段目标名称长度不合法".to_string()));
        }
        if !seen.insert(title.to_string()) {
            return Err(AppError::Upstream(
                "ai-service 返回了重复的阶段目标名称".to_string(),
            ));
        }
        if existing_titles.iter().any(|item| item == title) {
            return Err(AppError::Upstream("阶段目标名称与已有目标重复".to_string()));
        }
        if goal.completion_criteria.len() > MAX_CRITERIA {
            return Err(AppError::Upstream("阶段目标完成条件数量过多".to_string()));
        }
        for criterion in &goal.completion_criteria {
            if criterion.trim().is_empty() || criterion.chars().count() > MAX_CRITERION_CHARS {
                return Err(AppError::Upstream("阶段目标完成条件长度不合法".to_string()));
            }
        }
    }
    Ok(())
}
