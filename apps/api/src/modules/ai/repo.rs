use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::model::{ChatMessage, ChatSession, Citation};

#[derive(Debug, FromRow)]
struct MessageRow {
    id: Uuid,
    session_id: Uuid,
    role: String,
    content: String,
    citations: Json<Vec<Citation>>,
    model: Option<String>,
    created_at: DateTime<Utc>,
}

impl From<MessageRow> for ChatMessage {
    fn from(row: MessageRow) -> Self {
        Self {
            id: row.id,
            session_id: row.session_id,
            role: row.role,
            content: row.content,
            citations: row.citations.0,
            model: row.model,
            created_at: row.created_at,
        }
    }
}

pub async fn find_session(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<Option<ChatSession>, sqlx::Error> {
    sqlx::query_as::<_, ChatSession>(
        "SELECT id, project_id, title, created_at, updated_at \
         FROM ai_chat_sessions WHERE id = $1 AND user_id = $2",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn find_session_in_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    session_id: Uuid,
) -> Result<Option<ChatSession>, sqlx::Error> {
    sqlx::query_as::<_, ChatSession>(
        "SELECT id, project_id, title, created_at, updated_at \
         FROM ai_chat_sessions \
         WHERE id = $1 AND user_id = $2 AND project_id = $3",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await
}

pub async fn list_sessions(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<ChatSession>, sqlx::Error> {
    sqlx::query_as::<_, ChatSession>(
        "SELECT id, project_id, title, created_at, updated_at \
         FROM ai_chat_sessions \
         WHERE user_id = $1 AND project_id = $2 \
         ORDER BY updated_at DESC, id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn list_account_sessions(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<ChatSession>, sqlx::Error> {
    sqlx::query_as::<_, ChatSession>(
        "SELECT id, project_id, title, created_at, updated_at \
         FROM ai_chat_sessions \
         WHERE user_id = $1 AND project_id IS NULL \
         ORDER BY updated_at DESC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn list_messages(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Vec<ChatMessage>, sqlx::Error> {
    let rows = sqlx::query_as::<_, MessageRow>(
        "SELECT id, session_id, role, content, citations, model, created_at \
         FROM ai_chat_messages WHERE session_id = $1 \
         ORDER BY created_at ASC, id ASC",
    )
    .bind(session_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn recent_messages(
    pool: &PgPool,
    session_id: Uuid,
    limit: i64,
) -> Result<Vec<ChatMessage>, sqlx::Error> {
    let rows = sqlx::query_as::<_, MessageRow>(
        "SELECT id, session_id, role, content, citations, model, created_at FROM (\
             SELECT id, session_id, role, content, citations, model, created_at \
             FROM ai_chat_messages WHERE session_id = $1 \
             ORDER BY created_at DESC, id DESC LIMIT $2\
         ) AS recent \
         ORDER BY created_at ASC, id ASC",
    )
    .bind(session_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn insert_session_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    project_id: Option<Uuid>,
    session_id: Uuid,
    title: &str,
    now: DateTime<Utc>,
) -> Result<ChatSession, sqlx::Error> {
    sqlx::query_as::<_, ChatSession>(
        "INSERT INTO ai_chat_sessions (id, user_id, project_id, title, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $5) \
         RETURNING id, project_id, title, created_at, updated_at",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(project_id)
    .bind(title)
    .bind(now)
    .fetch_one(connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_message_tx(
    connection: &mut PgConnection,
    id: Uuid,
    session_id: Uuid,
    role: &str,
    content: &str,
    citations: &[Citation],
    model: Option<&str>,
    now: DateTime<Utc>,
) -> Result<ChatMessage, sqlx::Error> {
    let row = sqlx::query_as::<_, MessageRow>(
        "INSERT INTO ai_chat_messages \
             (id, session_id, role, content, citations, model, created_at) \
         VALUES ($1, $2, $3, $4, $5::jsonb, $6, $7) \
         RETURNING id, session_id, role, content, citations, model, created_at",
    )
    .bind(id)
    .bind(session_id)
    .bind(role)
    .bind(content)
    .bind(Json(citations.to_vec()))
    .bind(model)
    .bind(now)
    .fetch_one(connection)
    .await?;

    Ok(row.into())
}

pub async fn touch_session_tx(
    connection: &mut PgConnection,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE ai_chat_sessions SET updated_at = $2 WHERE id = $1")
        .bind(session_id)
        .bind(now)
        .execute(connection)
        .await?;
    Ok(())
}

pub async fn delete_session(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM ai_chat_sessions WHERE id = $1 AND user_id = $2")
        .bind(session_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}
