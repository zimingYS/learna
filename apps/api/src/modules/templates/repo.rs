use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct TemplateRow {
    pub id: Uuid,
    pub is_builtin: bool,
    pub name: String,
    pub description: String,
    pub project_type: String,
    pub current_version: i32,
    pub snapshot: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct TemplateVersionRow {
    pub version: i32,
    pub snapshot: Value,
    pub created_at: DateTime<Utc>,
}

pub async fn list_visible(pool: &PgPool, user_id: Uuid) -> Result<Vec<TemplateRow>, sqlx::Error> {
    sqlx::query_as::<_, TemplateRow>(
        "SELECT id, user_id, is_builtin, name, description, project_type, current_version, \
                snapshot, deleted_at, created_at, updated_at FROM project_templates \
         WHERE deleted_at IS NULL AND (is_builtin OR user_id = $1) \
         ORDER BY is_builtin DESC, created_at ASC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn find_visible(
    pool: &PgPool,
    user_id: Uuid,
    template_id: Uuid,
) -> Result<Option<TemplateRow>, sqlx::Error> {
    sqlx::query_as::<_, TemplateRow>(
        "SELECT id, user_id, is_builtin, name, description, project_type, current_version, \
                snapshot, deleted_at, created_at, updated_at FROM project_templates \
         WHERE id = $1 AND deleted_at IS NULL AND (is_builtin OR user_id = $2)",
    )
    .bind(template_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn list_versions(
    pool: &PgPool,
    template_id: Uuid,
) -> Result<Vec<TemplateVersionRow>, sqlx::Error> {
    sqlx::query_as::<_, TemplateVersionRow>(
        "SELECT version, name, description, project_type, snapshot, created_at \
         FROM project_template_versions WHERE template_id = $1 ORDER BY version DESC",
    )
    .bind(template_id)
    .fetch_all(pool)
    .await
}

pub async fn find_version(
    pool: &PgPool,
    template_id: Uuid,
    version: i32,
) -> Result<Option<TemplateVersionRow>, sqlx::Error> {
    sqlx::query_as::<_, TemplateVersionRow>(
        "SELECT version, name, description, project_type, snapshot, created_at \
         FROM project_template_versions WHERE template_id = $1 AND version = $2",
    )
    .bind(template_id)
    .bind(version)
    .fetch_optional(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    description: &str,
    project_type: &str,
    snapshot: &Value,
    now: DateTime<Utc>,
) -> Result<TemplateRow, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row = sqlx::query_as::<_, TemplateRow>(
        "INSERT INTO project_templates \
            (id, user_id, is_builtin, name, description, project_type, current_version, snapshot, \
             created_at, updated_at) \
         VALUES ($1, $2, false, $3, $4, $5, 1, $6, $7, $7) \
         RETURNING id, user_id, is_builtin, name, description, project_type, current_version, \
                   snapshot, deleted_at, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(description)
    .bind(project_type)
    .bind(snapshot)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO project_template_versions \
            (template_id, version, name, description, project_type, snapshot, created_at) \
         VALUES ($1, 1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(project_type)
    .bind(snapshot)
    .bind(now)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

#[allow(clippy::too_many_arguments)]
pub async fn update(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    description: &str,
    project_type: &str,
    snapshot: &Value,
    next_version: i32,
    now: DateTime<Utc>,
) -> Result<Option<TemplateRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row = sqlx::query_as::<_, TemplateRow>(
        "UPDATE project_templates \
         SET name = $3, description = $4, project_type = $5, snapshot = $6, \
             current_version = $7, updated_at = $8 \
         WHERE id = $1 AND user_id = $2 AND is_builtin = false AND deleted_at IS NULL \
         RETURNING id, user_id, is_builtin, name, description, project_type, current_version, \
                   snapshot, deleted_at, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(description)
    .bind(project_type)
    .bind(snapshot)
    .bind(next_version)
    .bind(now)
    .fetch_optional(&mut *tx)
    .await?;

    if let Some(row) = &row {
        sqlx::query(
            "INSERT INTO project_template_versions \
                (template_id, version, name, description, project_type, snapshot, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(id)
        .bind(next_version)
        .bind(name)
        .bind(description)
        .bind(project_type)
        .bind(snapshot)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        let _ = row;
    }
    tx.commit().await?;
    Ok(row)
}

pub async fn soft_delete(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE project_templates SET deleted_at = $3, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND is_builtin = false AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(user_id)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
