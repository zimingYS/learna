//! 项目初始化进度：服务端持久化，供刷新/换设备恢复。
//!
//! 只保存流程位置与步骤状态，不保存表单草稿内容；业务数据仍由各领域接口保存。

use axum::Extension;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, AppError, AppResult, RequestId};

const STEPS: &[&str] = &[
    "outcome",
    "planning",
    "stage-goals",
    "tasks",
    "first-schedule",
    "completed",
];

#[derive(Debug, sqlx::FromRow)]
struct SetupProgressRow {
    project_id: Uuid,
    current_step: String,
    completed_steps: serde_json::Value,
    skipped_steps: serde_json::Value,
    updated_at: sqlx::types::chrono::DateTime<sqlx::types::chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct SetupProgressItem {
    pub project_id: Uuid,
    pub current_step: String,
    pub completed_steps: Vec<String>,
    pub skipped_steps: Vec<String>,
    pub updated_at: Option<sqlx::types::chrono::DateTime<sqlx::types::chrono::Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct UpsertSetupProgressRequest {
    pub current_step: String,
    pub completed_steps: Vec<String>,
    pub skipped_steps: Vec<String>,
}

fn parse_steps(value: serde_json::Value) -> Vec<String> {
    serde_json::from_value(value).unwrap_or_default()
}

fn validate_request(payload: &UpsertSetupProgressRequest) -> AppResult<()> {
    if !STEPS.contains(&payload.current_step.as_str()) {
        return Err(AppError::Validation("current_step 不合法".to_string()));
    }
    for step in payload
        .completed_steps
        .iter()
        .chain(payload.skipped_steps.iter())
    {
        if !STEPS.contains(&step.as_str()) || step == "completed" {
            return Err(AppError::Validation("步骤 id 不合法".to_string()));
        }
    }
    Ok(())
}

async fn ensure_project(pool: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .is_some();

    if !exists {
        return Err(AppError::NotFound("项目不存在".to_string()));
    }
    Ok(())
}

fn to_item(row: SetupProgressRow) -> SetupProgressItem {
    SetupProgressItem {
        project_id: row.project_id,
        current_step: row.current_step,
        completed_steps: parse_steps(row.completed_steps),
        skipped_steps: parse_steps(row.skipped_steps),
        updated_at: Some(row.updated_at),
    }
}

async fn load(pool: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<SetupProgressItem> {
    ensure_project(pool, owner_id, project_id).await?;

    let row = sqlx::query_as::<_, SetupProgressRow>(
        r#"
        SELECT project_id, current_step, completed_steps, skipped_steps, updated_at
        FROM project_setup_progress
        WHERE project_id = $1
        "#,
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(to_item).unwrap_or(SetupProgressItem {
        project_id,
        current_step: "outcome".to_string(),
        completed_steps: Vec::new(),
        skipped_steps: Vec::new(),
        updated_at: None,
    }))
}

/// 读取初始化进度
pub async fn get(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
) -> ApiReply<SetupProgressItem> {
    ApiReply(load(&state.db, user_id.0, project_id).await, req_id)
}

/// 保存初始化进度（按 project_id upsert）
pub async fn upsert(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    ApiJson(payload): ApiJson<UpsertSetupProgressRequest>,
) -> ApiReply<SetupProgressItem> {
    let result = async {
        ensure_project(&state.db, user_id.0, project_id).await?;
        validate_request(&payload)?;
        let row = sqlx::query_as::<_, SetupProgressRow>(
            r#"
            INSERT INTO project_setup_progress
                (project_id, current_step, completed_steps, skipped_steps, updated_at)
            VALUES ($1, $2, $3, $4, now())
            ON CONFLICT (project_id) DO UPDATE
            SET current_step = EXCLUDED.current_step,
                completed_steps = EXCLUDED.completed_steps,
                skipped_steps = EXCLUDED.skipped_steps,
                updated_at = now()
            RETURNING project_id, current_step, completed_steps, skipped_steps, updated_at
            "#,
        )
        .bind(project_id)
        .bind(&payload.current_step)
        .bind(serde_json::json!(payload.completed_steps))
        .bind(serde_json::json!(payload.skipped_steps))
        .fetch_one(&state.db)
        .await?;
        Ok::<_, AppError>(to_item(row))
    }
    .await;

    ApiReply(result, req_id)
}
