//! M12 Phase 2：AI 路线生成编排。
//!
//! 三段式：校验项目归属 → 事务外调 ai-service → 校验输出后单事务写
//! `roadmaps(status=draft, source=ai)` + `stages`。AI 只产生草案，永不直接 confirm。

use chrono::Utc;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_task::dto::PythonEnvelope;
use crate::modules::ai_task::roadmap_dto::{
    GenerateRoadmapRequest, PythonRoadmapRequest, PythonRoadmapResponse, RoadmapDraftData,
};
use crate::modules::ai_task::{context, roadmap_rules};
use crate::modules::roadmap::dto::{RoadmapItem, RoadmapRow, StageItem, StageRow};
use crate::shared::{AppError, AppResult};

const ROADMAP_COLUMNS: &str = "id, project_id, version, status, source, change_summary, \
    confirmed_at, created_by, created_at, updated_at";
const STAGE_COLUMNS: &str = "id, roadmap_id, name, description, sequence_no, status, \
    completion_method, planned_start_at, planned_end_at, planned_duration_minutes, completion_rule, \
    started_at, completed_at, created_at, updated_at";

pub async fn generate(
    state: &AppState,
    owner_id: Uuid,
    payload: GenerateRoadmapRequest,
) -> AppResult<RoadmapDraftData> {
    let goal_description = roadmap_rules::normalize_goal(&payload.goal_description)?;

    // 项目归属与上下文在同一次取数中完成：None 即不存在或越权，统一 404
    let project_context = context::collect_project(&state.db, owner_id, Some(payload.project_id))
        .await?
        .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;
    let project_name = project_context.name.clone();

    let existing_stage_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM stages s \
         JOIN roadmaps r ON r.id = s.roadmap_id \
         WHERE r.project_id = $1",
    )
    .bind(payload.project_id)
    .fetch_one(&state.db)
    .await?;

    let body = PythonRoadmapRequest {
        project_name,
        goal_description,
        existing_stage_count,
        project_context,
    };

    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonEnvelope<PythonRoadmapResponse> = state
        .ai_client
        .post_internal_with_llm("/internal/roadmaps/generate", &body, llm.as_ref())
        .await?;
    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回路线草案".to_string()))?;
    roadmap_rules::validate_stages(&data.stages)?;

    let mut tx = state.db.begin().await?;
    let roadmap = insert_roadmap(&mut tx, payload.project_id, owner_id, &data.summary).await?;
    let mut stages = Vec::with_capacity(data.stages.len());
    for (index, stage) in data.stages.iter().enumerate() {
        let row = sqlx::query_as::<_, StageRow>(sqlx::AssertSqlSafe(format!(
            "INSERT INTO stages \
             (roadmap_id, name, description, sequence_no, status, completion_method) \
             VALUES ($1, $2, $3, $4, 'pending', 'user') RETURNING {STAGE_COLUMNS}"
        )))
        .bind(roadmap.id)
        .bind(stage.name.trim())
        .bind(stage.description.as_deref().map(str::trim))
        .bind((index + 1) as i32)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(format!("insert ai stage: {e}")))?;
        stages.push(StageItem::try_from(row)?);
    }
    tx.commit().await?;

    Ok(RoadmapDraftData {
        roadmap,
        stages,
        model: data.model,
        generated_at: Utc::now(),
    })
}

async fn insert_roadmap(
    tx: &mut Transaction<'_, Postgres>,
    project_id: Uuid,
    owner_id: Uuid,
    summary: &str,
) -> AppResult<RoadmapItem> {
    let summary = roadmap_rules::normalize_summary(summary);
    let sql = format!(
        r#"
        INSERT INTO roadmaps (project_id, version, status, source, change_summary, created_by)
        SELECT $1, COALESCE(MAX(version), 0) + 1, 'draft', 'ai', $2, $3
        FROM roadmaps
        WHERE project_id = $1
        RETURNING {ROADMAP_COLUMNS}
        "#
    );

    let mut last_error = None;
    for _ in 0..2 {
        match sqlx::query_as::<_, RoadmapRow>(sqlx::AssertSqlSafe(sql.clone()))
            .bind(project_id)
            .bind(&summary)
            .bind(owner_id)
            .fetch_one(&mut **tx)
            .await
        {
            Ok(row) => return RoadmapItem::try_from(row),
            Err(err) => {
                if is_unique_violation(&err) {
                    last_error = Some(err);
                    continue;
                }
                return Err(AppError::Internal(format!("insert ai roadmap: {err}")));
            }
        }
    }

    Err(AppError::Conflict(format!(
        "路线版本号分配冲突，请重试：{}",
        last_error.map(|e| e.to_string()).unwrap_or_default()
    )))
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}
