use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

/// Internal user row, including the password hash that must never leave this module.
#[derive(Debug, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub display_name: String,
    pub timezone: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Join row returned when authenticating a session.
#[derive(Debug, FromRow)]
pub struct AuthRow {
    pub session_id: Uuid,
    pub csrf_token: String,
    pub user_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub timezone: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub async fn find_user_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, display_name, timezone, created_at, updated_at \
         FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

pub async fn find_user_by_id(pool: &PgPool, user_id: Uuid) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, display_name, timezone, created_at, updated_at \
         FROM users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn update_user(
    pool: &PgPool,
    user_id: Uuid,
    display_name: &str,
    timezone: &str,
    updated_at: DateTime<Utc>,
) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        "UPDATE users SET display_name = $1, timezone = $2, updated_at = $3 \
         WHERE id = $4 \
         RETURNING id, email, password_hash, display_name, timezone, created_at, updated_at",
    )
    .bind(display_name)
    .bind(timezone)
    .bind(updated_at)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn insert_user(connection: &mut PgConnection, user: &UserRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO users (id, email, password_hash, display_name, timezone, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(user.id)
    .bind(&user.email)
    .bind(&user.password_hash)
    .bind(&user.display_name)
    .bind(&user.timezone)
    .bind(user.created_at)
    .bind(user.updated_at)
    .execute(connection)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_session(
    connection: &mut PgConnection,
    session_id: Uuid,
    user_id: Uuid,
    token_hash: &[u8],
    csrf_token: &str,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
    last_seen_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sessions (id, user_id, token_hash, csrf_token, expires_at, created_at, last_seen_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(token_hash)
    .bind(csrf_token)
    .bind(expires_at)
    .bind(created_at)
    .bind(last_seen_at)
    .execute(connection)
    .await?;
    Ok(())
}

pub async fn find_auth_by_token_hash(
    pool: &PgPool,
    token_hash: &[u8],
    now: DateTime<Utc>,
) -> Result<Option<AuthRow>, sqlx::Error> {
    sqlx::query_as::<_, AuthRow>(
        "SELECT s.id AS session_id, s.csrf_token, \
                u.id AS user_id, u.email, u.display_name, u.timezone, u.created_at, u.updated_at \
         FROM sessions s \
         JOIN users u ON u.id = s.user_id \
         WHERE s.token_hash = $1 AND s.expires_at > $2 \
         LIMIT 1",
    )
    .bind(token_hash)
    .bind(now)
    .fetch_optional(pool)
    .await
}

pub async fn delete_session(
    pool: &PgPool,
    session_id: Uuid,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sessions WHERE id = $1 AND user_id = $2")
        .bind(session_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}
