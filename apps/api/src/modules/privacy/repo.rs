use chrono::{DateTime, Utc};
use sqlx::{PgPool, types::Json};
use uuid::Uuid;

use super::model::{AuditEntry, PrivacyGrant};

pub async fn account_ai_settings(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<(bool, bool), sqlx::Error> {
    let row: Option<(bool, bool)> = sqlx::query_as(
        "SELECT allow_internal_ai, allow_external_ai FROM account_ai_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.unwrap_or((true, true)))
}

pub async fn upsert_account_ai_settings(
    pool: &PgPool,
    user_id: Uuid,
    allow_internal: bool,
    allow_external: bool,
    now: DateTime<Utc>,
) -> Result<(bool, bool), sqlx::Error> {
    sqlx::query_as(
        "INSERT INTO account_ai_settings (user_id, allow_internal_ai, allow_external_ai, updated_at) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (user_id) DO UPDATE SET allow_internal_ai = $2, allow_external_ai = $3, updated_at = $4 \
         RETURNING allow_internal_ai, allow_external_ai",
    )
    .bind(user_id)
    .bind(allow_internal)
    .bind(allow_external)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn project_level(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT level FROM project_privacy WHERE project_id = $1 AND user_id = $2")
        .bind(project_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn upsert_project_level(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    level: &str,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO project_privacy (project_id, user_id, level, updated_at) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (project_id) DO UPDATE SET level = $3, updated_at = $4, user_id = $2",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(level)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_grants(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<PrivacyGrant>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, project_id, purpose, field_scope, granted_at, revoked_at \
         FROM privacy_grants WHERE user_id = $1 AND project_id = $2 \
         ORDER BY granted_at DESC, id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn active_grant_exists(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    purpose: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM privacy_grants \
         WHERE user_id = $1 AND project_id = $2 AND purpose = $3 AND revoked_at IS NULL)",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(purpose)
    .fetch_one(pool)
    .await
}

pub async fn insert_grant(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    project_id: Uuid,
    purpose: &str,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO privacy_grants (id, user_id, project_id, purpose, granted_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(purpose)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn revoke_grant(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    grant_id: Uuid,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE privacy_grants SET revoked_at = $4 \
         WHERE id = $1 AND user_id = $2 AND project_id = $3 AND revoked_at IS NULL",
    )
    .bind(grant_id)
    .bind(user_id)
    .bind(project_id)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn fetch_audit(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    limit: i64,
) -> Result<Vec<AuditEntry>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, action, object_type, object_id, actor, detail, created_at \
         FROM ai_audit_log WHERE user_id = $1 AND project_id = $2 \
         ORDER BY created_at DESC, id DESC LIMIT $3",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_audit(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
    action: &str,
    object_type: Option<&str>,
    object_id: Option<Uuid>,
    actor: &str,
    detail: serde_json::Value,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO ai_audit_log (id, user_id, project_id, action, object_type, object_id, actor, detail, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(Uuid::now_v7())
    .bind(user_id)
    .bind(project_id)
    .bind(action)
    .bind(object_type)
    .bind(object_id)
    .bind(actor)
    .bind(Json(detail))
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}
