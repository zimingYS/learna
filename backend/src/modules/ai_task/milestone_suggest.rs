//! AI 阶段里程碑建议：只返回草案，不写 milestones。

use std::collections::HashSet;

use sqlx::PgPool;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_task::context;
use crate::modules::ai_task::dto::PythonEnvelope;
use crate::modules::ai_task::milestone_suggest_dto::{
    MilestoneDraftItem, MilestoneSuggestionData, MilestoneSuggestionRequest,
    PythonMilestoneRequest, PythonMilestoneSuggestion,
};
use crate::shared::{AppError, AppResult};

pub const MAX_MILESTONES: usize = 8;
pub const MAX_TITLE_CHARS: usize = 200;

pub async fn suggest(
    state: &AppState,
    owner_id: Uuid,
    payload: MilestoneSuggestionRequest,
) -> AppResult<MilestoneSuggestionData> {
    let stage = fetch_stage(&state.db, owner_id, payload.project_id, payload.stage_id).await?;
    let goal = match payload.goal_id {
        Some(goal_id) => Some(
            fetch_goal(
                &state.db,
                owner_id,
                payload.project_id,
                payload.stage_id,
                goal_id,
            )
            .await?,
        ),
        None => None,
    };
    let existing_titles =
        fetch_existing_milestone_titles(&state.db, payload.project_id, payload.stage_id).await?;
    let project = context::collect_project(&state.db, owner_id, Some(payload.project_id))
        .await?
        .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;

    let body = PythonMilestoneRequest {
        project_name: project.name.clone(),
        stage_name: stage.0,
        stage_description: stage.1,
        goal_title: goal.as_ref().map(|item| item.0.clone()),
        goal_description: goal.and_then(|item| item.1),
        existing_milestone_titles: existing_titles,
        project_context: Some(project),
    };

    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonEnvelope<PythonMilestoneSuggestion> = state
        .ai_client
        .post_internal_with_llm("/internal/milestones/suggest", &body, llm.as_ref())
        .await?;
    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回里程碑建议".to_string()))?;

    validate_milestones(&data.milestones, &body.existing_milestone_titles)?;

    Ok(MilestoneSuggestionData {
        milestones: data
            .milestones
            .into_iter()
            .map(|item| MilestoneDraftItem {
                title: item.title.trim().to_string(),
                description: item
                    .description
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty()),
                rationale: item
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

async fn fetch_goal(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    stage_id: Uuid,
    goal_id: Uuid,
) -> AppResult<(String, Option<String>)> {
    sqlx::query_as::<_, (String, Option<String>)>(
        r#"
        SELECT g.title, g.description
        FROM project_goals g
        JOIN learning_projects p ON p.id = g.project_id
        WHERE g.id = $1 AND g.project_id = $2 AND g.stage_id = $3 AND p.owner_id = $4
        "#,
    )
    .bind(goal_id)
    .bind(project_id)
    .bind(stage_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("阶段目标不存在".to_string()))
}

async fn fetch_existing_milestone_titles(
    pool: &PgPool,
    project_id: Uuid,
    stage_id: Uuid,
) -> AppResult<Vec<String>> {
    let rows = sqlx::query_as::<_, (String,)>(
        "SELECT m.title FROM milestones m JOIN stages s ON s.id = m.stage_id \
         JOIN roadmaps r ON r.id = s.roadmap_id \
         WHERE r.project_id = $1 AND m.stage_id = $2",
    )
    .bind(project_id)
    .bind(stage_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|row| row.0).collect())
}

fn validate_milestones(
    milestones: &[crate::modules::ai_task::milestone_suggest_dto::PythonMilestoneDraft],
    existing_titles: &[String],
) -> AppResult<()> {
    if milestones.is_empty() || milestones.len() > MAX_MILESTONES {
        return Err(AppError::Upstream(format!(
            "ai-service 返回的里程碑数量必须在 1–{MAX_MILESTONES} 之间"
        )));
    }
    let mut seen = HashSet::with_capacity(milestones.len());
    for milestone in milestones {
        let title = milestone.title.trim();
        if title.is_empty() || title.chars().count() > MAX_TITLE_CHARS {
            return Err(AppError::Upstream("里程碑名称长度不合法".to_string()));
        }
        if !seen.insert(title.to_string()) {
            return Err(AppError::Upstream(
                "ai-service 返回了重复的里程碑名称".to_string(),
            ));
        }
        if existing_titles.iter().any(|item| item == title) {
            return Err(AppError::Upstream("里程碑名称与已有里程碑重复".to_string()));
        }
    }
    Ok(())
}
