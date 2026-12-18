use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::model::{
    ArchiveAnnotation, ArchiveAnnotationView, ArchiveShare, ExportAttachmentRow, ExportEntryRow,
    ExportJob, SharedEntryRow,
};

#[derive(Debug, Clone, FromRow)]
pub struct EntryShareCheckRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub ai_excluded: bool,
}

#[derive(Debug, Clone, FromRow)]
pub struct AnnotationSourceRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub share_id: Option<Uuid>,
    pub entry_id: Uuid,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub source_project_id: Option<Uuid>,
    pub source_project_name: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct SharedEntrySourceRow {
    pub source_project_id: Uuid,
    pub content: String,
    pub minutes: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct AiSharedEntryRow {
    pub entry_id: Uuid,
    pub source_project_id: Uuid,
    pub source_project_name: String,
    pub content: String,
    pub minutes: i32,
    pub learned_on: NaiveDate,
}

pub async fn check_entries(
    pool: &PgPool,
    user_id: Uuid,
    entry_ids: &[Uuid],
) -> Result<Vec<EntryShareCheckRow>, sqlx::Error> {
    sqlx::query_as::<_, EntryShareCheckRow>(
        "SELECT e.id, e.project_id, e.ai_excluded \
         FROM record_entries e \
         JOIN record_sessions s ON s.id = e.session_id \
         WHERE s.user_id = $1 AND e.id = ANY($2)",
    )
    .bind(user_id)
    .bind(entry_ids)
    .fetch_all(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_share_tx(
    connection: &mut PgConnection,
    id: Uuid,
    user_id: Uuid,
    source_project_id: Uuid,
    target_project_id: Uuid,
    ai_read: bool,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO archive_shares \
         (id, user_id, source_project_id, target_project_id, view_allowed, ai_read, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, true, $5, $6, $6)",
    )
    .bind(id)
    .bind(user_id)
    .bind(source_project_id)
    .bind(target_project_id)
    .bind(ai_read)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn insert_share_entry_tx(
    connection: &mut PgConnection,
    share_id: Uuid,
    entry_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO archive_share_entries (share_id, entry_id) VALUES ($1, $2) \
         ON CONFLICT DO NOTHING",
    )
    .bind(share_id)
    .bind(entry_id)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn list_shares(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    include_revoked: bool,
) -> Result<Vec<ArchiveShare>, sqlx::Error> {
    sqlx::query_as::<_, ArchiveShare>(
        "SELECT sh.id, sh.source_project_id, sh.target_project_id, \
                sp.name AS source_project_name, tp.name AS target_project_name, \
                sh.view_allowed, sh.ai_read, \
                COALESCE(array_agg(se.entry_id ORDER BY se.entry_id) \
                    FILTER (WHERE se.entry_id IS NOT NULL), '{}'::uuid[]) AS entry_ids, \
                sh.created_at, sh.updated_at, sh.revoked_at \
         FROM archive_shares sh \
         JOIN projects sp ON sp.id = sh.source_project_id \
         JOIN projects tp ON tp.id = sh.target_project_id \
         LEFT JOIN archive_share_entries se ON se.share_id = sh.id \
         WHERE sh.user_id = $1 AND (sh.source_project_id = $2 OR sh.target_project_id = $2) \
           AND ($3 OR sh.revoked_at IS NULL) \
         GROUP BY sh.id, sp.name, tp.name \
         ORDER BY sh.created_at DESC, sh.id DESC",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(include_revoked)
    .fetch_all(pool)
    .await
}

pub async fn find_share(
    pool: &PgPool,
    user_id: Uuid,
    share_id: Uuid,
) -> Result<Option<ArchiveShare>, sqlx::Error> {
    sqlx::query_as::<_, ArchiveShare>(
        "SELECT sh.id, sh.source_project_id, sh.target_project_id, \
                sp.name AS source_project_name, tp.name AS target_project_name, \
                sh.view_allowed, sh.ai_read, \
                COALESCE(array_agg(se.entry_id ORDER BY se.entry_id) \
                    FILTER (WHERE se.entry_id IS NOT NULL), '{}'::uuid[]) AS entry_ids, \
                sh.created_at, sh.updated_at, sh.revoked_at \
         FROM archive_shares sh \
         JOIN projects sp ON sp.id = sh.source_project_id \
         JOIN projects tp ON tp.id = sh.target_project_id \
         LEFT JOIN archive_share_entries se ON se.share_id = sh.id \
         WHERE sh.id = $1 AND sh.user_id = $2 \
         GROUP BY sh.id, sp.name, tp.name",
    )
    .bind(share_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn revoke_share(
    pool: &PgPool,
    user_id: Uuid,
    share_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<ArchiveShare>, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE archive_shares SET revoked_at = COALESCE(revoked_at, $3), updated_at = $3 \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(share_id)
    .bind(user_id)
    .bind(now)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(None);
    }
    find_share(pool, user_id, share_id).await
}

pub async fn share_has_entry(
    pool: &PgPool,
    share_id: Uuid,
    entry_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM archive_share_entries \
         WHERE share_id = $1 AND entry_id = $2)",
    )
    .bind(share_id)
    .bind(entry_id)
    .fetch_one(pool)
    .await
}

pub async fn list_shared_entries(
    pool: &PgPool,
    user_id: Uuid,
    target_project_id: Uuid,
) -> Result<Vec<SharedEntryRow>, sqlx::Error> {
    sqlx::query_as::<_, SharedEntryRow>(
        "SELECT sh.id AS share_id, sh.source_project_id, sp.name AS source_project_name, \
                sh.ai_read, s.id AS record_id, e.id AS entry_id, e.content, e.minutes, \
                a.archive_date AS learned_on, s.occurred_at \
         FROM archive_shares sh \
         JOIN projects sp ON sp.id = sh.source_project_id \
         JOIN archive_share_entries se ON se.share_id = sh.id \
         JOIN record_entries e ON e.id = se.entry_id \
         JOIN record_sessions s ON s.id = e.session_id \
         JOIN daily_archives a ON a.id = s.archive_id \
         WHERE sh.user_id = $1 AND sh.target_project_id = $2 \
           AND sh.revoked_at IS NULL AND sh.view_allowed = true \
           AND e.ai_excluded = false AND s.user_id = $1 \
         ORDER BY a.archive_date DESC, s.occurred_at DESC, e.id",
    )
    .bind(user_id)
    .bind(target_project_id)
    .fetch_all(pool)
    .await
}

pub async fn list_annotations(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    entry_id: Option<Uuid>,
) -> Result<Vec<ArchiveAnnotationView>, sqlx::Error> {
    sqlx::query_as::<_, ArchiveAnnotationView>(
        "SELECT a.id, a.project_id, a.share_id, a.entry_id, a.body, a.created_at, a.updated_at, \
                COALESCE(( \
                    SELECT (sh.revoked_at IS NULL AND sh.view_allowed AND e.ai_excluded = false) \
                    FROM archive_shares sh \
                    JOIN record_entries e ON e.id = a.entry_id \
                    WHERE sh.id = a.share_id AND sh.user_id = $1 \
                      AND sh.target_project_id = a.project_id \
                ), false) AS source_available \
         FROM archive_annotations a \
         WHERE a.user_id = $1 AND a.project_id = $2 \
           AND ($3::uuid IS NULL OR a.entry_id = $3) \
         ORDER BY a.created_at ASC, a.id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(entry_id)
    .fetch_all(pool)
    .await
}

pub async fn list_annotation_sources(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<AnnotationSourceRow>, sqlx::Error> {
    sqlx::query_as::<_, AnnotationSourceRow>(
        "SELECT a.id, a.project_id, a.share_id, a.entry_id, a.body, a.created_at, a.updated_at, \
                sh.source_project_id, sp.name AS source_project_name \
         FROM archive_annotations a \
         LEFT JOIN archive_shares sh ON sh.id = a.share_id \
         LEFT JOIN projects sp ON sp.id = sh.source_project_id \
         WHERE a.user_id = $1 AND a.project_id = $2 \
         ORDER BY a.created_at ASC, a.id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_annotation(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    project_id: Uuid,
    share_id: Uuid,
    entry_id: Uuid,
    body: &str,
    now: DateTime<Utc>,
) -> Result<ArchiveAnnotation, sqlx::Error> {
    sqlx::query_as::<_, ArchiveAnnotation>(
        "INSERT INTO archive_annotations \
         (id, user_id, project_id, share_id, entry_id, body, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7) \
         RETURNING id, project_id, share_id, entry_id, body, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(share_id)
    .bind(entry_id)
    .bind(body)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn annotation_project(
    pool: &PgPool,
    user_id: Uuid,
    annotation_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "SELECT project_id FROM archive_annotations WHERE id = $1 AND user_id = $2",
    )
    .bind(annotation_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn delete_annotation(
    pool: &PgPool,
    user_id: Uuid,
    annotation_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM archive_annotations WHERE id = $1 AND user_id = $2")
        .bind(annotation_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn find_shared_entry_for_target(
    pool: &PgPool,
    user_id: Uuid,
    target_project_id: Uuid,
    entry_id: Uuid,
) -> Result<Option<SharedEntrySourceRow>, sqlx::Error> {
    sqlx::query_as::<_, SharedEntrySourceRow>(
        "SELECT sh.source_project_id, e.content, e.minutes \
         FROM archive_shares sh \
         JOIN archive_share_entries se ON se.share_id = sh.id \
         JOIN record_entries e ON e.id = se.entry_id \
         JOIN record_sessions s ON s.id = e.session_id \
         WHERE sh.user_id = $1 AND sh.target_project_id = $2 AND se.entry_id = $3 \
           AND sh.revoked_at IS NULL AND sh.view_allowed = true \
           AND e.ai_excluded = false AND s.user_id = $1 \
         LIMIT 1",
    )
    .bind(user_id)
    .bind(target_project_id)
    .bind(entry_id)
    .fetch_optional(pool)
    .await
}

pub async fn list_ai_shared_entries(
    pool: &PgPool,
    user_id: Uuid,
    target_project_id: Uuid,
) -> Result<Vec<AiSharedEntryRow>, sqlx::Error> {
    sqlx::query_as::<_, AiSharedEntryRow>(
        "SELECT e.id AS entry_id, sh.source_project_id, sp.name AS source_project_name, \
                e.content, e.minutes, a.archive_date AS learned_on \
         FROM archive_shares sh \
         JOIN projects sp ON sp.id = sh.source_project_id \
         JOIN archive_share_entries se ON se.share_id = sh.id \
         JOIN record_entries e ON e.id = se.entry_id \
         JOIN record_sessions s ON s.id = e.session_id \
         JOIN daily_archives a ON a.id = s.archive_id \
         WHERE sh.user_id = $1 AND sh.target_project_id = $2 \
           AND sh.revoked_at IS NULL AND sh.ai_read = true AND e.ai_excluded = false \
           AND s.user_id = $1 \
         ORDER BY a.archive_date DESC, s.occurred_at DESC, e.id LIMIT 40",
    )
    .bind(user_id)
    .bind(target_project_id)
    .fetch_all(pool)
    .await
}

pub async fn export_entries(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    include_p0: bool,
) -> Result<Vec<ExportEntryRow>, sqlx::Error> {
    sqlx::query_as::<_, ExportEntryRow>(
        "SELECT a.archive_date AS learned_on, s.occurred_at, s.id AS record_id, s.created_via, \
                e.id AS entry_id, e.project_id, p.name AS project_name, e.content, e.minutes, \
                e.ai_excluded, e.copied_from_entry_id, e.copied_from_project_id \
         FROM record_entries e \
         JOIN record_sessions s ON s.id = e.session_id \
         JOIN daily_archives a ON a.id = s.archive_id \
         JOIN projects p ON p.id = e.project_id \
         WHERE s.user_id = $1 \
           AND ($2::uuid IS NULL OR e.project_id = $2) \
           AND ($3::date IS NULL OR a.archive_date >= $3) \
           AND ($4::date IS NULL OR a.archive_date <= $4) \
           AND ($5 OR e.ai_excluded = false) \
         ORDER BY a.archive_date, s.occurred_at, s.id, e.id",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(from)
    .bind(to)
    .bind(include_p0)
    .fetch_all(pool)
    .await
}

pub async fn export_entry_attachments(
    pool: &PgPool,
    user_id: Uuid,
    entry_ids: &[Uuid],
    include_p0: bool,
) -> Result<Vec<ExportAttachmentRow>, sqlx::Error> {
    sqlx::query_as::<_, ExportAttachmentRow>(
        "SELECT a.id, a.file_name, a.mime_type, a.privacy_level, a.size_bytes, a.sha256, \
                a.data, l.entity_id AS entry_id \
         FROM attachment_links l \
         JOIN attachments a ON a.id = l.attachment_id \
         WHERE l.user_id = $1 AND l.entity_type = 'record_entry' \
           AND l.entity_id = ANY($2) AND a.deleted_at IS NULL \
           AND ($3 OR a.privacy_level <> 'p0') \
         ORDER BY l.entity_id, a.id",
    )
    .bind(user_id)
    .bind(entry_ids)
    .bind(include_p0)
    .fetch_all(pool)
    .await
}

pub async fn cleanup_expired_exports(pool: &PgPool, now: DateTime<Utc>) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM export_jobs WHERE expires_at <= $1")
        .bind(now)
        .execute(pool)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_export(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    project_id: Option<Uuid>,
    file_name: &str,
    filters: &serde_json::Value,
    data: &[u8],
    now: DateTime<Utc>,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO export_jobs \
         (id, user_id, project_id, file_name, filters, status, data, size_bytes, created_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, 'ready', $6, $7, $8, $9)",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(file_name)
    .bind(filters)
    .bind(data)
    .bind(data.len() as i64)
    .bind(now)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_exports(
    pool: &PgPool,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Vec<ExportJob>, sqlx::Error> {
    sqlx::query_as::<_, ExportJob>(
        "SELECT id, project_id, file_name, status, filters, size_bytes, created_at, expires_at \
         FROM export_jobs WHERE user_id = $1 AND status = 'ready' AND expires_at > $2 \
         ORDER BY created_at DESC, id DESC",
    )
    .bind(user_id)
    .bind(now)
    .fetch_all(pool)
    .await
}

pub async fn find_export_data(
    pool: &PgPool,
    user_id: Uuid,
    export_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<(String, Vec<u8>)>, sqlx::Error> {
    sqlx::query_as::<_, (String, Vec<u8>)>(
        "SELECT file_name, data FROM export_jobs \
         WHERE id = $1 AND user_id = $2 AND status = 'ready' AND expires_at > $3",
    )
    .bind(export_id)
    .bind(user_id)
    .bind(now)
    .fetch_optional(pool)
    .await
}

pub async fn delete_export(
    pool: &PgPool,
    user_id: Uuid,
    export_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM export_jobs WHERE id = $1 AND user_id = $2")
        .bind(export_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}
