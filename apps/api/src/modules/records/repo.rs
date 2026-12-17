use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct RecordViewRow {
    pub id: Uuid,
    pub learned_on: NaiveDate,
    pub occurred_at: DateTime<Utc>,
    pub total_minutes: i32,
    pub created_via: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct RecordEntryRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub content: String,
    pub minutes: i32,
    pub ai_excluded: bool,
}

#[derive(Debug, Clone, FromRow)]
pub struct ArchiveRecordRow {
    pub total_minutes: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct ArchiveEntryRow {
    pub id: Uuid,
    pub record_id: Uuid,
    pub project_id: Uuid,
    pub content: String,
    pub minutes: i32,
    pub ai_excluded: bool,
    pub occurred_at: DateTime<Utc>,
}

pub async fn ensure_archive_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    archive_id: Uuid,
    archive_date: NaiveDate,
    now: DateTime<Utc>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query(
        "INSERT INTO daily_archives (id, user_id, archive_date, created_at) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (user_id, archive_date) DO NOTHING",
    )
    .bind(archive_id)
    .bind(user_id)
    .bind(archive_date)
    .bind(now)
    .execute(&mut *connection)
    .await?;

    sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM daily_archives WHERE user_id = $1 AND archive_date = $2",
    )
    .bind(user_id)
    .bind(archive_date)
    .fetch_one(&mut *connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_record_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
    archive_id: Uuid,
    total_minutes: i32,
    created_via: &str,
    occurred_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO record_sessions \
         (id, user_id, archive_id, total_minutes, occurred_at, created_via, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7)",
    )
    .bind(id)
    .bind(user_id)
    .bind(archive_id)
    .bind(total_minutes)
    .bind(occurred_at)
    .bind(created_via)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_entry_tx(
    connection: &mut PgConnection,
    id: Uuid,
    session_id: Uuid,
    project_id: Uuid,
    content: &str,
    minutes: i32,
    ai_excluded: bool,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO record_entries \
         (id, session_id, project_id, content, minutes, ai_excluded, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7)",
    )
    .bind(id)
    .bind(session_id)
    .bind(project_id)
    .bind(content)
    .bind(minutes)
    .bind(ai_excluded)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_revision_tx(
    connection: &mut PgConnection,
    id: Uuid,
    record_id: Uuid,
    revision_no: i32,
    operation: &str,
    snapshot: &Value,
    created_by: Uuid,
    created_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO record_revisions \
         (id, record_session_id, revision_no, operation, snapshot, created_by, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(record_id)
    .bind(revision_no)
    .bind(operation)
    .bind(Json(snapshot))
    .bind(created_by)
    .bind(created_at)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn next_revision_no_tx(
    connection: &mut PgConnection,
    record_id: Uuid,
) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar::<_, i32>(
        "SELECT COALESCE(MAX(revision_no), 0) + 1 \
         FROM record_revisions WHERE record_session_id = $1",
    )
    .bind(record_id)
    .fetch_one(&mut *connection)
    .await
}

pub async fn lock_record_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    record_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM record_sessions \
         WHERE id = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(record_id)
    .bind(user_id)
    .fetch_optional(&mut *connection)
    .await
}

pub async fn update_record_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    record_id: Uuid,
    total_minutes: i32,
    updated_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE record_sessions SET total_minutes = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(record_id)
    .bind(user_id)
    .bind(total_minutes)
    .bind(updated_at)
    .execute(&mut *connection)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn delete_entries_tx(
    connection: &mut PgConnection,
    record_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM record_entries WHERE session_id = $1")
        .bind(record_id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub async fn find_record(
    pool: &PgPool,
    user_id: Uuid,
    record_id: Uuid,
) -> Result<Option<RecordViewRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordViewRow>(
        "SELECT s.id, a.archive_date AS learned_on, s.occurred_at, s.total_minutes, s.created_via, \
                s.created_at, s.updated_at \
         FROM record_sessions s \
         JOIN daily_archives a ON a.id = s.archive_id \
         WHERE s.id = $1 AND s.user_id = $2",
    )
    .bind(record_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn list_record_entries(
    pool: &PgPool,
    user_id: Uuid,
    record_id: Uuid,
) -> Result<Vec<RecordEntryRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordEntryRow>(
        "SELECT e.id, e.project_id, e.content, e.minutes, e.ai_excluded \
         FROM record_entries e \
         JOIN record_sessions s ON s.id = e.session_id \
         WHERE e.session_id = $1 AND s.user_id = $2 \
         ORDER BY e.created_at ASC, e.id ASC",
    )
    .bind(record_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn list_archive_records(
    pool: &PgPool,
    user_id: Uuid,
    archive_date: NaiveDate,
) -> Result<Vec<ArchiveRecordRow>, sqlx::Error> {
    sqlx::query_as::<_, ArchiveRecordRow>(
        "SELECT s.total_minutes \
         FROM record_sessions s \
         JOIN daily_archives a ON a.id = s.archive_id \
         WHERE s.user_id = $1 AND a.archive_date = $2",
    )
    .bind(user_id)
    .bind(archive_date)
    .fetch_all(pool)
    .await
}

pub async fn list_archive_entries(
    pool: &PgPool,
    user_id: Uuid,
    archive_date: NaiveDate,
) -> Result<Vec<ArchiveEntryRow>, sqlx::Error> {
    sqlx::query_as::<_, ArchiveEntryRow>(
        "SELECT e.id, e.session_id AS record_id, e.project_id, e.content, e.minutes, e.ai_excluded, \
                s.occurred_at \
         FROM record_entries e \
         JOIN record_sessions s ON s.id = e.session_id \
         JOIN daily_archives a ON a.id = s.archive_id \
         WHERE s.user_id = $1 AND a.archive_date = $2 \
         ORDER BY s.occurred_at ASC, e.id ASC",
    )
    .bind(user_id)
    .bind(archive_date)
    .fetch_all(pool)
    .await
}
