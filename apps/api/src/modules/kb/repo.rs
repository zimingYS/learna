use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::model::{
    KbAnnotation, KbDocument, KbDocumentRef, KbDocumentReferencingProject, KbDocumentSummary,
    KbDocumentVersion, KbFolder,
};

const FOLDER_COLUMNS: &str = "id, project_id, parent_id, name, scope, created_at, updated_at";
const DOCUMENT_COLUMNS: &str = "d.id, d.project_id, d.folder_id, d.title, d.content_md, \
    d.ai_excluded, d.scope, d.draft_revision, d.current_version_id, v.version AS current_version, \
    d.created_at, d.updated_at";
const DOCUMENT_FROM: &str = "FROM kb_documents d \
    LEFT JOIN kb_document_versions v ON v.id = d.current_version_id";
const SUMMARY_COLUMNS: &str = "d.id, d.project_id, d.folder_id, d.title, d.ai_excluded, d.scope, \
    v.version AS current_version, d.created_at, d.updated_at";

pub async fn list_folders(
    pool: &PgPool,
    user_id: Uuid,
    scope: &str,
    project_id: Option<Uuid>,
) -> Result<Vec<KbFolder>, sqlx::Error> {
    sqlx::query_as::<_, KbFolder>(sqlx::AssertSqlSafe(format!(
        "SELECT {FOLDER_COLUMNS} FROM kb_folders \
         WHERE user_id = $1 AND scope = $2 AND project_id IS NOT DISTINCT FROM $3 \
         ORDER BY name ASC, id ASC"
    )))
    .bind(user_id)
    .bind(scope)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn list_document_summaries(
    pool: &PgPool,
    user_id: Uuid,
    scope: &str,
    project_id: Option<Uuid>,
) -> Result<Vec<KbDocumentSummary>, sqlx::Error> {
    sqlx::query_as::<_, KbDocumentSummary>(sqlx::AssertSqlSafe(format!(
        "SELECT {SUMMARY_COLUMNS} {DOCUMENT_FROM} \
         WHERE d.user_id = $1 AND d.scope = $2 AND d.project_id IS NOT DISTINCT FROM $3 \
           AND d.deleted_at IS NULL \
         ORDER BY d.updated_at DESC, d.id ASC"
    )))
    .bind(user_id)
    .bind(scope)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn list_references(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<KbDocumentRef>, sqlx::Error> {
    sqlx::query_as::<_, KbDocumentRef>(
        "SELECT r.id, r.project_id, d.id AS document_id, d.title, \
                v.version AS current_version, d.updated_at, \
                (d.deleted_at IS NULL) AS source_available \
         FROM kb_document_refs r \
         JOIN kb_documents d ON d.id = r.document_id \
         LEFT JOIN kb_document_versions v ON v.id = d.current_version_id \
         WHERE r.user_id = $1 AND r.project_id = $2 \
         ORDER BY d.updated_at DESC, d.id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn list_document_referencing_projects(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<Vec<KbDocumentReferencingProject>, sqlx::Error> {
    sqlx::query_as(
        "SELECT p.id AS project_id, p.name FROM kb_document_refs r \
         JOIN projects p ON p.id = r.project_id \
         WHERE r.user_id = $1 AND r.document_id = $2 ORDER BY p.name",
    )
    .bind(user_id)
    .bind(document_id)
    .fetch_all(pool)
    .await
}

pub async fn find_folder_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    folder_id: Uuid,
) -> Result<Option<KbFolder>, sqlx::Error> {
    sqlx::query_as::<_, KbFolder>(sqlx::AssertSqlSafe(format!(
        "SELECT {FOLDER_COLUMNS} FROM kb_folders WHERE id = $1 AND user_id = $2"
    )))
    .bind(folder_id)
    .bind(user_id)
    .fetch_optional(&mut *connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_folder_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    scope: &str,
    project_id: Option<Uuid>,
    parent_id: Option<Uuid>,
    id: Uuid,
    name: &str,
    now: DateTime<Utc>,
) -> Result<KbFolder, sqlx::Error> {
    sqlx::query_as::<_, KbFolder>(sqlx::AssertSqlSafe(format!(
        "INSERT INTO kb_folders \
         (id, user_id, scope, project_id, parent_id, name, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7) \
         RETURNING {FOLDER_COLUMNS}"
    )))
    .bind(id)
    .bind(user_id)
    .bind(scope)
    .bind(project_id)
    .bind(parent_id)
    .bind(name)
    .bind(now)
    .fetch_one(&mut *connection)
    .await
}

pub async fn update_folder_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    folder_id: Uuid,
    name: &str,
    parent_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> Result<Option<KbFolder>, sqlx::Error> {
    sqlx::query_as::<_, KbFolder>(sqlx::AssertSqlSafe(format!(
        "UPDATE kb_folders SET name = $3, parent_id = $4, updated_at = $5 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING {FOLDER_COLUMNS}"
    )))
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
        "SELECT EXISTS (SELECT 1 FROM kb_documents \
         WHERE user_id = $1 AND folder_id = $2 AND deleted_at IS NULL)",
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
    sqlx::query_as::<_, KbDocument>(sqlx::AssertSqlSafe(format!(
        "SELECT {DOCUMENT_COLUMNS} {DOCUMENT_FROM} \
         WHERE d.id = $1 AND d.user_id = $2 AND d.deleted_at IS NULL"
    )))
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
    sqlx::query_as::<_, KbDocument>(sqlx::AssertSqlSafe(format!(
        "SELECT {DOCUMENT_COLUMNS} {DOCUMENT_FROM} \
         WHERE d.id = $1 AND d.user_id = $2 AND d.deleted_at IS NULL"
    )))
    .bind(document_id)
    .bind(user_id)
    .fetch_optional(&mut *connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_document_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    scope: &str,
    project_id: Option<Uuid>,
    folder_id: Option<Uuid>,
    id: Uuid,
    title: &str,
    content_md: &str,
    ai_excluded: bool,
    now: DateTime<Utc>,
) -> Result<KbDocument, sqlx::Error> {
    sqlx::query_as::<_, KbDocument>(sqlx::AssertSqlSafe(
        "INSERT INTO kb_documents \
         (id, user_id, scope, project_id, folder_id, title, content_md, ai_excluded, \
          draft_revision, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 1, $9, $9) \
         RETURNING id, project_id, folder_id, title, content_md, ai_excluded, scope, \
                   draft_revision, current_version_id, NULL::integer AS current_version, \
                   created_at, updated_at"
            .to_owned(),
    ))
    .bind(id)
    .bind(user_id)
    .bind(scope)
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
    let result = sqlx::query(
        "UPDATE kb_documents \
         SET folder_id = $3, title = $4, content_md = $5, ai_excluded = $6, \
             draft_revision = draft_revision + 1, updated_at = $7 \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(document_id)
    .bind(user_id)
    .bind(folder_id)
    .bind(title)
    .bind(content_md)
    .bind(ai_excluded)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(None);
    }
    find_document_tx(connection, user_id, document_id).await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_version_tx(
    connection: &mut PgConnection,
    id: Uuid,
    user_id: Uuid,
    document_id: Uuid,
    version: i32,
    content_md: &str,
    attachment_id: Option<Uuid>,
    change_note: Option<&str>,
    is_current: bool,
    now: DateTime<Utc>,
) -> Result<KbDocumentVersion, sqlx::Error> {
    sqlx::query_as::<_, KbDocumentVersion>(
        "INSERT INTO kb_document_versions \
         (id, user_id, document_id, version, content_md, attachment_id, is_current, change_note, \
          created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         RETURNING id, document_id, version, content_md, attachment_id, is_current, \
                   change_note, created_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(document_id)
    .bind(version)
    .bind(content_md)
    .bind(attachment_id)
    .bind(is_current)
    .bind(change_note)
    .bind(now)
    .fetch_one(&mut *connection)
    .await
}

pub async fn clear_current_version_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE kb_document_versions SET is_current = false \
         WHERE document_id = $1 AND user_id = $2 AND is_current",
    )
    .bind(document_id)
    .bind(user_id)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn set_current_version_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
    version_id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE kb_documents SET current_version_id = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(document_id)
    .bind(user_id)
    .bind(version_id)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn list_versions(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<Vec<KbDocumentVersion>, sqlx::Error> {
    sqlx::query_as::<_, KbDocumentVersion>(
        "SELECT id, document_id, version, content_md, attachment_id, is_current, change_note, \
                created_at \
         FROM kb_document_versions WHERE user_id = $1 AND document_id = $2 \
         ORDER BY version DESC",
    )
    .bind(user_id)
    .bind(document_id)
    .fetch_all(pool)
    .await
}

pub async fn find_version(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
    version: i32,
) -> Result<Option<KbDocumentVersion>, sqlx::Error> {
    sqlx::query_as::<_, KbDocumentVersion>(
        "SELECT id, document_id, version, content_md, attachment_id, is_current, change_note, \
                created_at \
         FROM kb_document_versions WHERE user_id = $1 AND document_id = $2 AND version = $3",
    )
    .bind(user_id)
    .bind(document_id)
    .bind(version)
    .fetch_optional(pool)
    .await
}

pub async fn soft_delete_document_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE kb_documents SET deleted_at = now(), updated_at = now() \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(document_id)
    .bind(user_id)
    .execute(&mut *connection)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn restore_document_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<Option<KbDocument>, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE kb_documents SET deleted_at = NULL, updated_at = now() \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NOT NULL",
    )
    .bind(document_id)
    .bind(user_id)
    .execute(&mut *connection)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(None);
    }
    find_document_tx(connection, user_id, document_id).await
}

pub async fn purge_document_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM kb_documents WHERE id = $1 AND user_id = $2 AND deleted_at IS NOT NULL",
    )
    .bind(document_id)
    .bind(user_id)
    .execute(&mut *connection)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn list_recycle(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<KbDocumentSummary>, sqlx::Error> {
    sqlx::query_as::<_, KbDocumentSummary>(sqlx::AssertSqlSafe(format!(
        "SELECT {SUMMARY_COLUMNS} {DOCUMENT_FROM} \
         WHERE d.user_id = $1 AND d.deleted_at IS NOT NULL \
         ORDER BY d.updated_at DESC, d.id ASC"
    )))
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn search_documents(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    pattern: &str,
) -> Result<Vec<(Uuid, Option<Uuid>, String, String, DateTime<Utc>)>, sqlx::Error> {
    sqlx::query_as::<_, (Uuid, Option<Uuid>, String, String, DateTime<Utc>)>(
        "SELECT d.id, d.folder_id, d.title, \
                COALESCE(v.content_md, d.content_md), d.updated_at \
         FROM kb_documents d \
         LEFT JOIN kb_document_versions v ON v.id = d.current_version_id \
         WHERE d.user_id = $1 AND d.deleted_at IS NULL \
           AND ( \
             (d.scope = 'project' AND d.project_id = $2) \
             OR (d.scope = 'public' AND EXISTS ( \
               SELECT 1 FROM kb_document_refs r \
               WHERE r.user_id = $1 AND r.project_id = $2 AND r.document_id = d.id)) \
           ) \
           AND (d.title ILIKE $3 ESCAPE '\\' OR COALESCE(v.content_md, '') ILIKE $3 ESCAPE '\\') \
         ORDER BY d.updated_at DESC, d.id ASC \
         LIMIT 50",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(pattern)
    .fetch_all(pool)
    .await
}

/// Documents accessible from a project for AI: project private docs plus referenced
/// public docs, using only the current published version.
pub async fn list_ai_documents(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<KbDocument>, sqlx::Error> {
    sqlx::query_as::<_, KbDocument>(sqlx::AssertSqlSafe(format!(
        "SELECT d.id, d.project_id, d.folder_id, d.title, \
                COALESCE(v.content_md, d.content_md) AS content_md, \
                d.ai_excluded, d.scope, d.draft_revision, d.current_version_id, \
                v.version AS current_version, d.created_at, d.updated_at \
         {DOCUMENT_FROM} \
         WHERE d.user_id = $1 AND d.ai_excluded = false AND d.deleted_at IS NULL \
           AND v.id IS NOT NULL \
           AND ( \
             (d.scope = 'project' AND d.project_id = $2) \
             OR (d.scope = 'public' AND EXISTS ( \
               SELECT 1 FROM kb_document_refs r \
               WHERE r.user_id = $1 AND r.project_id = $2 AND r.document_id = d.id)) \
           ) \
         ORDER BY d.updated_at DESC, d.id ASC",
    )))
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn insert_reference_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    project_id: Uuid,
    document_id: Uuid,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO kb_document_refs (id, user_id, project_id, document_id) \
         VALUES ($1, $2, $3, $4) ON CONFLICT (project_id, document_id) DO NOTHING",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(document_id)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn delete_reference_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    project_id: Uuid,
    document_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM kb_document_refs \
         WHERE user_id = $1 AND project_id = $2 AND document_id = $3",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(document_id)
    .execute(&mut *connection)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn make_public_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<Option<KbDocument>, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE kb_documents \
         SET scope = 'public', project_id = NULL, folder_id = NULL, updated_at = now() \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(document_id)
    .bind(user_id)
    .execute(&mut *connection)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(None);
    }
    find_document_tx(connection, user_id, document_id).await
}

pub async fn list_annotations(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    document_id: Uuid,
) -> Result<Vec<KbAnnotation>, sqlx::Error> {
    sqlx::query_as::<_, KbAnnotation>(
        "SELECT id, project_id, document_id, body, created_at, updated_at \
         FROM kb_document_annotations \
         WHERE user_id = $1 AND project_id = $2 AND document_id = $3 \
         ORDER BY created_at ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(document_id)
    .fetch_all(pool)
    .await
}

pub async fn insert_annotation(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    project_id: Uuid,
    document_id: Uuid,
    body: &str,
) -> Result<KbAnnotation, sqlx::Error> {
    sqlx::query_as::<_, KbAnnotation>(
        "INSERT INTO kb_document_annotations \
         (id, user_id, project_id, document_id, body) VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, project_id, document_id, body, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(document_id)
    .bind(body)
    .fetch_one(pool)
    .await
}

pub async fn update_annotation(
    pool: &PgPool,
    user_id: Uuid,
    annotation_id: Uuid,
    body: &str,
) -> Result<Option<KbAnnotation>, sqlx::Error> {
    sqlx::query_as::<_, KbAnnotation>(
        "UPDATE kb_document_annotations \
         SET body = $3, updated_at = now() \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, project_id, document_id, body, created_at, updated_at",
    )
    .bind(annotation_id)
    .bind(user_id)
    .bind(body)
    .fetch_optional(pool)
    .await
}

pub async fn delete_annotation(
    pool: &PgPool,
    user_id: Uuid,
    annotation_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM kb_document_annotations WHERE id = $1 AND user_id = $2")
        .bind(annotation_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}
