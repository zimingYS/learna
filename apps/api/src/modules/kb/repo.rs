use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::model::{KbDocument, KbDocumentSummary, KbFolder};

pub async fn list_folders(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<KbFolder>, sqlx::Error> {
    sqlx::query_as::<_, KbFolder>(
        "SELECT id, project_id, parent_id, name, created_at, updated_at \
         FROM kb_folders WHERE user_id = $1 AND project_id = $2 \
         ORDER BY name ASC, id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn list_document_summaries(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<KbDocumentSummary>, sqlx::Error> {
    sqlx::query_as::<_, KbDocumentSummary>(
        "SELECT id, project_id, folder_id, title, ai_excluded, created_at, updated_at \
         FROM kb_documents WHERE user_id = $1 AND project_id = $2 \
         ORDER BY updated_at DESC, id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn find_folder_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    folder_id: Uuid,
) -> Result<Option<KbFolder>, sqlx::Error> {
    sqlx::query_as::<_, KbFolder>(
        "SELECT id, project_id, parent_id, name, created_at, updated_at \
         FROM kb_folders WHERE id = $1 AND user_id = $2",
    )
    .bind(folder_id)
    .bind(user_id)
    .fetch_optional(&mut *connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_folder_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    project_id: Uuid,
    parent_id: Option<Uuid>,
    id: Uuid,
    name: &str,
    now: DateTime<Utc>,
) -> Result<KbFolder, sqlx::Error> {
    sqlx::query_as::<_, KbFolder>(
        "INSERT INTO kb_folders \
         (id, user_id, project_id, parent_id, name, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $6) \
         RETURNING id, project_id, parent_id, name, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(parent_id)
    .bind(name)
    .bind(now)
    .fetch_one(&mut *connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_folder_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    folder_id: Uuid,
    name: &str,
    parent_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> Result<Option<KbFolder>, sqlx::Error> {
    sqlx::query_as::<_, KbFolder>(
        "UPDATE kb_folders SET name = $3, parent_id = $4, updated_at = $5 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, project_id, parent_id, name, created_at, updated_at",
    )
    .bind(folder_id)
    .bind(user_id)
    .bind(name)
    .bind(parent_id)
    .bind(now)
    .fetch_optional(&mut *connection)
    .await
}

/// Whether `candidate_id` is `ancestor_id` itself or lies below it.
pub async fn is_in_subtree_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    ancestor_id: Uuid,
    candidate_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "WITH RECURSIVE descendants AS ( \
           SELECT id FROM kb_folders WHERE id = $1 AND user_id = $2 \
           UNION ALL \
           SELECT f.id FROM kb_folders f \
           JOIN descendants d ON f.parent_id = d.id \
           WHERE f.user_id = $2 \
         ) \
         SELECT EXISTS (SELECT 1 FROM descendants WHERE id = $3)",
    )
    .bind(ancestor_id)
    .bind(user_id)
    .bind(candidate_id)
    .fetch_one(&mut *connection)
    .await
}

pub async fn folder_has_children_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    folder_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM kb_folders WHERE user_id = $1 AND parent_id = $2)",
    )
    .bind(user_id)
    .bind(folder_id)
    .fetch_one(&mut *connection)
    .await
}

pub async fn folder_has_documents_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    folder_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM kb_documents WHERE user_id = $1 AND folder_id = $2)",
    )
    .bind(user_id)
    .bind(folder_id)
    .fetch_one(&mut *connection)
    .await
}

pub async fn delete_folder_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    folder_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM kb_folders WHERE id = $1 AND user_id = $2")
        .bind(folder_id)
        .bind(user_id)
        .execute(&mut *connection)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn find_document(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<Option<KbDocument>, sqlx::Error> {
    sqlx::query_as::<_, KbDocument>(
        "SELECT id, project_id, folder_id, title, content_md, ai_excluded, created_at, updated_at \
         FROM kb_documents WHERE id = $1 AND user_id = $2",
    )
    .bind(document_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn find_document_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<Option<KbDocument>, sqlx::Error> {
    sqlx::query_as::<_, KbDocument>(
        "SELECT id, project_id, folder_id, title, content_md, ai_excluded, created_at, updated_at \
         FROM kb_documents WHERE id = $1 AND user_id = $2",
    )
    .bind(document_id)
    .bind(user_id)
    .fetch_optional(&mut *connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_document_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    project_id: Uuid,
    folder_id: Option<Uuid>,
    id: Uuid,
    title: &str,
    content_md: &str,
    ai_excluded: bool,
    now: DateTime<Utc>,
) -> Result<KbDocument, sqlx::Error> {
    sqlx::query_as::<_, KbDocument>(
        "INSERT INTO kb_documents \
         (id, user_id, project_id, folder_id, title, content_md, ai_excluded, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8) \
         RETURNING id, project_id, folder_id, title, content_md, ai_excluded, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(folder_id)
    .bind(title)
    .bind(content_md)
    .bind(ai_excluded)
    .bind(now)
    .fetch_one(&mut *connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_document_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
    folder_id: Option<Uuid>,
    title: &str,
    content_md: &str,
    ai_excluded: bool,
    now: DateTime<Utc>,
) -> Result<Option<KbDocument>, sqlx::Error> {
    sqlx::query_as::<_, KbDocument>(
        "UPDATE kb_documents \
         SET folder_id = $3, title = $4, content_md = $5, ai_excluded = $6, updated_at = $7 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, project_id, folder_id, title, content_md, ai_excluded, created_at, updated_at",
    )
    .bind(document_id)
    .bind(user_id)
    .bind(folder_id)
    .bind(title)
    .bind(content_md)
    .bind(ai_excluded)
    .bind(now)
    .fetch_optional(&mut *connection)
    .await
}

pub async fn delete_document_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM kb_documents WHERE id = $1 AND user_id = $2")
        .bind(document_id)
        .bind(user_id)
        .execute(&mut *connection)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn search_documents(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    pattern: &str,
) -> Result<Vec<KbDocument>, sqlx::Error> {
    sqlx::query_as::<_, KbDocument>(
        "SELECT id, project_id, folder_id, title, content_md, ai_excluded, created_at, updated_at \
         FROM kb_documents \
         WHERE user_id = $1 AND project_id = $2 \
           AND (title ILIKE $3 ESCAPE '\\' OR content_md ILIKE $3 ESCAPE '\\') \
         ORDER BY updated_at DESC, id ASC \
         LIMIT 50",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(pattern)
    .fetch_all(pool)
    .await
}

pub async fn list_ai_documents(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<KbDocument>, sqlx::Error> {
    sqlx::query_as::<_, KbDocument>(
        "SELECT id, project_id, folder_id, title, content_md, ai_excluded, created_at, updated_at \
         FROM kb_documents \
         WHERE user_id = $1 AND project_id = $2 AND ai_excluded = false \
         ORDER BY updated_at DESC, id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}
