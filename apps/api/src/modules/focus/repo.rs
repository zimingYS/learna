use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct FocusSessionRow {
    pub id: Uuid,
    pub task_id: Uuid,
    pub task_title: String,
    pub task_notes: String,
    pub project_id: Uuid,
    pub project_name: String,
    pub mode: String,
    pub status: String,
    pub started_at: DateTime<Utc>,
    pub paused_at: Option<DateTime<Utc>>,
    pub paused_seconds: i32,
    pub elapsed_seconds: Option<i32>,
    pub outcome: Option<String>,
    pub completion_request_id: Option<String>,
    pub ended_at: Option<DateTime<Utc>>,
    pub minutes: Option<i32>,
    pub record_id: Option<Uuid>,
    pub dependencies_met: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const SESSION_SELECT: &str = "SELECT fs.id, fs.task_id, t.title AS task_title, t.notes AS task_notes, \
        t.project_id, p.name AS project_name, fs.mode, fs.status, fs.started_at, fs.paused_at, \
        fs.paused_seconds, fs.elapsed_seconds, fs.outcome, fs.completion_request_id, fs.ended_at, \
        fs.minutes, fs.record_id, \
        NOT EXISTS ( \
            SELECT 1 FROM task_dependencies td \
            JOIN tasks pre ON pre.id = td.depends_on_task_id AND pre.user_id = fs.user_id \
            WHERE td.task_id = fs.task_id AND pre.completed_at IS NULL \
        ) AS dependencies_met, \
        fs.created_at, fs.updated_at \
 FROM focus_sessions fs \
 JOIN tasks t ON t.id = fs.task_id \
 JOIN projects p ON p.id = t.project_id ";

pub async fn find_running(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<FocusSessionRow>, sqlx::Error> {
    let query = format!("{SESSION_SELECT} WHERE fs.user_id = $1 AND fs.status = 'running'");
    sqlx::query_as::<_, FocusSessionRow>(sqlx::AssertSqlSafe(query))
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn find_session(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<Option<FocusSessionRow>, sqlx::Error> {
    let query = format!("{SESSION_SELECT} WHERE fs.id = $1 AND fs.user_id = $2");
    sqlx::query_as::<_, FocusSessionRow>(sqlx::AssertSqlSafe(query))
        .bind(session_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn find_by_completion_request(
    pool: &PgPool,
    user_id: Uuid,
    request_id: &str,
) -> Result<Option<FocusSessionRow>, sqlx::Error> {
    let query = format!("{SESSION_SELECT} WHERE fs.user_id = $1 AND fs.completion_request_id = $2");
    sqlx::query_as::<_, FocusSessionRow>(sqlx::AssertSqlSafe(query))
        .bind(user_id)
        .bind(request_id)
        .fetch_optional(pool)
        .await
}

pub async fn find_session_for_update_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<Option<FocusSessionRow>, sqlx::Error> {
    let query = format!("{SESSION_SELECT} WHERE fs.id = $1 AND fs.user_id = $2 FOR UPDATE OF fs");
    sqlx::query_as::<_, FocusSessionRow>(sqlx::AssertSqlSafe(query))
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
    elapsed_seconds: i32,
    outcome: &str,
    completion_request_id: Option<&str>,
    updated_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE focus_sessions \
         SET status = 'completed', ended_at = $3, minutes = $4, record_id = $5, \
             elapsed_seconds = $6, outcome = $7, completion_request_id = $8, \
             paused_at = NULL, updated_at = $9 \
         WHERE id = $1 AND user_id = $2 AND status = 'running'",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(ended_at)
    .bind(minutes)
    .bind(record_id)
    .bind(elapsed_seconds)
    .bind(outcome)
    .bind(completion_request_id)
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
         SET status = 'cancelled', ended_at = $3, outcome = 'cancelled', \
             paused_at = NULL, updated_at = $4 \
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

pub async fn pause_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE focus_sessions SET paused_at = $3, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'running' AND paused_at IS NULL",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn resume_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE focus_sessions \
         SET paused_seconds = paused_seconds + \
                GREATEST(0, FLOOR(EXTRACT(EPOCH FROM ($3 - paused_at))))::int, \
             paused_at = NULL, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'running' AND paused_at IS NOT NULL",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(result.rows_affected() > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_learning_question_tx(
    connection: &mut PgConnection,
    id: Uuid,
    user_id: Uuid,
    project_id: Uuid,
    task_id: Uuid,
    focus_session_id: Uuid,
    question: &str,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO learning_questions \
         (id, user_id, project_id, task_id, focus_session_id, question, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7)",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(task_id)
    .bind(focus_session_id)
    .bind(question)
    .bind(now)
    .execute(connection)
    .await?;
    Ok(())
}
