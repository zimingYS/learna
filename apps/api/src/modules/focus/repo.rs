use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct FocusSessionRow {
    pub id: Uuid,
    pub task_id: Uuid,
    pub task_title: String,
    pub project_id: Uuid,
    pub project_name: String,
    pub mode: String,
    pub status: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub minutes: Option<i32>,
    pub record_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub async fn find_running(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<FocusSessionRow>, sqlx::Error> {
    sqlx::query_as::<_, FocusSessionRow>(
        "SELECT fs.id, fs.task_id, t.title AS task_title, t.project_id, p.name AS project_name, \
                fs.mode, fs.status, fs.started_at, fs.ended_at, fs.minutes, fs.record_id, \
                fs.created_at, fs.updated_at \
         FROM focus_sessions fs \
         JOIN tasks t ON t.id = fs.task_id \
         JOIN projects p ON p.id = t.project_id \
         WHERE fs.user_id = $1 AND fs.status = 'running'",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn find_session(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<Option<FocusSessionRow>, sqlx::Error> {
    sqlx::query_as::<_, FocusSessionRow>(
        "SELECT fs.id, fs.task_id, t.title AS task_title, t.project_id, p.name AS project_name, \
                fs.mode, fs.status, fs.started_at, fs.ended_at, fs.minutes, fs.record_id, \
                fs.created_at, fs.updated_at \
         FROM focus_sessions fs \
         JOIN tasks t ON t.id = fs.task_id \
         JOIN projects p ON p.id = t.project_id \
         WHERE fs.id = $1 AND fs.user_id = $2",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn find_session_for_update_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<Option<FocusSessionRow>, sqlx::Error> {
    sqlx::query_as::<_, FocusSessionRow>(
        "SELECT fs.id, fs.task_id, t.title AS task_title, t.project_id, p.name AS project_name, \
                fs.mode, fs.status, fs.started_at, fs.ended_at, fs.minutes, fs.record_id, \
                fs.created_at, fs.updated_at \
         FROM focus_sessions fs \
         JOIN tasks t ON t.id = fs.task_id \
         JOIN projects p ON p.id = t.project_id \
         WHERE fs.id = $1 AND fs.user_id = $2 \
         FOR UPDATE OF fs",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_optional(&mut *connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_running(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    task_id: Uuid,
    mode: &str,
    started_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO focus_sessions \
         (id, user_id, task_id, mode, status, started_at, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, 'running', $5, $6, $6)",
    )
    .bind(id)
    .bind(user_id)
    .bind(task_id)
    .bind(mode)
    .bind(started_at)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn complete_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    session_id: Uuid,
    record_id: Uuid,
    ended_at: DateTime<Utc>,
    minutes: i32,
    updated_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE focus_sessions \
         SET status = 'completed', ended_at = $3, minutes = $4, record_id = $5, updated_at = $6 \
         WHERE id = $1 AND user_id = $2 AND status = 'running'",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(ended_at)
    .bind(minutes)
    .bind(record_id)
    .bind(updated_at)
    .execute(&mut *connection)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn cancel_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    session_id: Uuid,
    ended_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE focus_sessions \
         SET status = 'cancelled', ended_at = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2 AND status = 'running'",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(ended_at)
    .bind(updated_at)
    .execute(&mut *connection)
    .await?;
    Ok(result.rows_affected() > 0)
}
