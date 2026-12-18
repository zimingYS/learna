use sqlx::PgPool;
use uuid::Uuid;

use super::model::{
    AiAttachmentRow, Attachment, AttachmentDownload, AttachmentLink, AttachmentTextResponse,
};

const ATTACHMENT_COLUMNS: &str = "id, project_id, file_name, mime_type, size_bytes, sha256, \
    privacy_level, generated, extraction_status, extractor, extractor_version, \
    created_at, updated_at, deleted_at";

pub async fn find_active_by_sha(
    pool: &PgPool,
    user_id: Uuid,
    sha256: &str,
) -> Result<Option<Attachment>, sqlx::Error> {
    sqlx::query_as::<_, Attachment>(sqlx::AssertSqlSafe(format!(
        "SELECT {ATTACHMENT_COLUMNS} FROM attachments \
         WHERE user_id = $1 AND sha256 = $2 AND deleted_at IS NULL"
    )))
    .bind(user_id)
    .bind(sha256)
    .fetch_optional(pool)
    .await
}

pub async fn find_active(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
) -> Result<Option<Attachment>, sqlx::Error> {
    sqlx::query_as::<_, Attachment>(sqlx::AssertSqlSafe(format!(
        "SELECT {ATTACHMENT_COLUMNS} FROM attachments \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL"
    )))
    .bind(attachment_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    project_id: Option<Uuid>,
    file_name: &str,
    mime_type: &str,
    size_bytes: i64,
    sha256: &str,
    data: &[u8],
    privacy_level: &str,
    generated: bool,
    extraction_status: &str,
    extracted_text: Option<&str>,
    extractor: Option<&str>,
    extractor_version: Option<&str>,
) -> Result<Attachment, sqlx::Error> {
    sqlx::query_as::<_, Attachment>(
        "INSERT INTO attachments \
         (id, user_id, project_id, file_name, mime_type, size_bytes, sha256, data, privacy_level, \
          generated, extraction_status, extracted_text, extractor, extractor_version) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
         RETURNING id, project_id, file_name, mime_type, size_bytes, sha256, privacy_level, \
                   generated, extraction_status, extractor, extractor_version, \
                   created_at, updated_at, deleted_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(file_name)
    .bind(mime_type)
    .bind(size_bytes)
    .bind(sha256)
    .bind(data)
    .bind(privacy_level)
    .bind(generated)
    .bind(extraction_status)
    .bind(extracted_text)
    .bind(extractor)
    .bind(extractor_version)
    .fetch_one(pool)
    .await
}

pub async fn fetch_download(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
) -> Result<Option<AttachmentDownload>, sqlx::Error> {
    sqlx::query_as::<_, AttachmentDownload>(sqlx::AssertSqlSafe(format!(
        "SELECT {ATTACHMENT_COLUMNS}, data FROM attachments \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL"
    )))
    .bind(attachment_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
    entity_type: Option<&str>,
    entity_id: Option<Uuid>,
) -> Result<Vec<Attachment>, sqlx::Error> {
    sqlx::query_as::<_, Attachment>(sqlx::AssertSqlSafe(format!(
        "SELECT {ATTACHMENT_COLUMNS} FROM attachments a \
         WHERE a.user_id = $1 AND a.deleted_at IS NULL \
           AND ($2::uuid IS NULL OR a.project_id = $2 OR EXISTS ( \
             SELECT 1 FROM attachment_links l \
             WHERE l.attachment_id = a.id AND l.user_id = $1 AND l.project_id = $2)) \
           AND ($3::text IS NULL OR EXISTS ( \
             SELECT 1 FROM attachment_links l \
             WHERE l.attachment_id = a.id AND l.user_id = $1 AND l.entity_type = $3 \
               AND ($4::uuid IS NULL OR l.entity_id = $4))) \
         ORDER BY a.updated_at DESC, a.id ASC"
    )))
    .bind(user_id)
    .bind(project_id)
    .bind(entity_type)
    .bind(entity_id)
    .fetch_all(pool)
    .await
}

/// Attachments visible to AI for one project: their extracted text inherits the
/// attachment privacy level, so P0 rows are never returned.
pub async fn list_ai_attachments(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<AiAttachmentRow>, sqlx::Error> {
    sqlx::query_as::<_, AiAttachmentRow>(
        "SELECT a.id, a.file_name, a.extracted_text FROM attachments a \
         WHERE a.user_id = $1 AND a.deleted_at IS NULL \
           AND a.privacy_level <> 'p0' \
           AND a.extracted_text IS NOT NULL \
           AND (a.project_id = $2 OR EXISTS ( \
             SELECT 1 FROM attachment_links l \
             WHERE l.attachment_id = a.id AND l.user_id = $1 AND l.project_id = $2)) \
         ORDER BY a.updated_at DESC, a.id ASC LIMIT 20",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn find_text(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
) -> Result<Option<AttachmentTextResponse>, sqlx::Error> {
    sqlx::query_as::<_, AttachmentTextResponse>(
        "SELECT id, extraction_status, extracted_text, extractor, extractor_version \
         FROM attachments WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(attachment_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn set_manual_text(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
    text: &str,
) -> Result<Option<AttachmentTextResponse>, sqlx::Error> {
    sqlx::query_as::<_, AttachmentTextResponse>(
        "UPDATE attachments \
         SET extracted_text = $3, extraction_status = 'success', extractor = 'manual', \
             extractor_version = '1', updated_at = now() \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL \
         RETURNING id, extraction_status, extracted_text, extractor, extractor_version",
    )
    .bind(attachment_id)
    .bind(user_id)
    .bind(text)
    .fetch_optional(pool)
    .await
}

pub async fn soft_delete(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE attachments SET deleted_at = now(), updated_at = now() \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(attachment_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn insert_link(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
    project_id: Option<Uuid>,
    id: Uuid,
) -> Result<AttachmentLink, sqlx::Error> {
    sqlx::query_as::<_, AttachmentLink>(
        "INSERT INTO attachment_links \
         (id, user_id, attachment_id, entity_type, entity_id, project_id) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         ON CONFLICT (attachment_id, entity_type, entity_id) \
         DO UPDATE SET project_id = COALESCE(attachment_links.project_id, EXCLUDED.project_id) \
         RETURNING id, attachment_id, entity_type, entity_id, project_id, created_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(attachment_id)
    .bind(entity_type)
    .bind(entity_id)
    .bind(project_id)
    .fetch_one(pool)
    .await
}
