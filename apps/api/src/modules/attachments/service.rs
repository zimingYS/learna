use base64::{Engine as _, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects;
use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;

use super::model::{
    AiAttachmentRow, Attachment, AttachmentLink, AttachmentList, AttachmentTextResponse,
    LinkAttachmentRequest, ManualTextRequest, UploadAttachmentRequest,
};
use super::repo;

const MAX_FILE_BYTES: usize = 100 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 500_000;
const MAX_TEXT_SCAN_BYTES: usize = 1_000_000;
const ALLOWED_PRIVACY: [&str; 3] = ["p0", "p1", "p2"];
const REJECTED_EXTENSIONS: [&str; 18] = [
    "exe", "dll", "bat", "cmd", "com", "msi", "ps1", "sh", "bash", "js", "mjs", "vbs", "scr",
    "jar", "apk", "app", "bin", "php",
];
const TEXT_EXTENSIONS: [&str; 12] = [
    "txt", "md", "markdown", "csv", "tsv", "json", "yaml", "yml", "log", "xml", "toml", "ini",
];
const TEXT_MIME_PREFIXES: [&str; 2] = ["text/", "application/"];

fn normalize_text(
    raw: Option<&str>,
    field: &str,
    label: &str,
    max_chars: usize,
) -> Result<String, ServiceError> {
    let Some(raw) = raw else {
        return Err(ServiceError::validation(field, format!("{label}不能为空")));
    };
    let value = raw.trim();
    if value.is_empty() || value.chars().count() > max_chars {
        return Err(ServiceError::validation(
            field,
            format!("{label}长度需为 1–{max_chars} 个字符"),
        ));
    }
    Ok(value.to_owned())
}

fn validate_privacy(raw: Option<&str>) -> Result<String, ServiceError> {
    match raw.unwrap_or("p2") {
        value if ALLOWED_PRIVACY.contains(&value) => Ok(value.to_owned()),
        _ => Err(ServiceError::validation(
            "privacyLevel",
            "privacyLevel 只能是 p0、p1 或 p2",
        )),
    }
}

fn file_extension(file_name: &str) -> Option<String> {
    file_name
        .rsplit_once('.')
        .map(|(_, extension)| extension.trim().to_ascii_lowercase())
        .filter(|extension| !extension.is_empty())
}

fn looks_like_text(file_name: &str, mime_type: &str) -> bool {
    let extension = file_extension(file_name).unwrap_or_default();
    if TEXT_EXTENSIONS.contains(&extension.as_str()) {
        return true;
    }
    let mime = mime_type.to_ascii_lowercase();
    mime == "application/json"
        || mime == "application/xml"
        || mime == "application/x-yaml"
        || mime == "application/yaml"
        || mime == "application/toml"
        || mime
            .split('/')
            .next()
            .is_some_and(|top| TEXT_MIME_PREFIXES[0].starts_with(top))
            && mime.starts_with("text/")
}

fn extract_text(file_name: &str, mime_type: &str, data: &[u8]) -> (String, Option<String>) {
    if !looks_like_text(file_name, mime_type) {
        return ("unsupported".to_owned(), None);
    }
    let slice = &data[..data.len().min(MAX_TEXT_SCAN_BYTES)];
    let raw = String::from_utf8_lossy(slice);
    let mut text: String = raw.chars().take(MAX_TEXT_CHARS).collect();
    if raw.chars().count() > MAX_TEXT_CHARS {
        text.push('…');
    }
    ("success".to_owned(), Some(text))
}

fn sha256_hex(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut output, "{byte:02x}");
    }
    output
}

pub async fn upload(
    pool: &PgPool,
    user_id: Uuid,
    request: UploadAttachmentRequest,
) -> Result<Attachment, ServiceError> {
    let file_name = normalize_text(request.file_name.as_deref(), "fileName", "文件名", 255)?;
    let mime_type = normalize_text(request.mime_type.as_deref(), "mimeType", "文件类型", 120)?;
    if let Some(extension) = file_extension(&file_name)
        && REJECTED_EXTENSIONS.contains(&extension.as_str())
    {
        return Err(ServiceError::validation(
            "fileName",
            "出于安全考虑，不允许上传可执行文件或脚本",
        ));
    }
    let privacy_level = validate_privacy(request.privacy_level.as_deref())?;
    if let Some(project_id) = request.project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }

    let encoded = request
        .content_base64
        .as_deref()
        .ok_or_else(|| ServiceError::validation("contentBase64", "contentBase64 不能为空"))?;
    let cleaned: String = encoded
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    let data = STANDARD.decode(cleaned.as_bytes()).map_err(|_| {
        ServiceError::validation("contentBase64", "contentBase64 不是合法的 Base64")
    })?;
    if data.is_empty() {
        return Err(ServiceError::validation(
            "contentBase64",
            "文件内容不能为空",
        ));
    }
    if data.len() > MAX_FILE_BYTES {
        return Err(ServiceError::validation(
            "contentBase64",
            "单个文件不能超过 100 MB",
        ));
    }

    let sha256 = sha256_hex(&data);
    if let Some(existing) = repo::find_active_by_sha(pool, user_id, &sha256).await? {
        return Ok(existing);
    }

    let (extraction_status, extracted_text) = extract_text(&file_name, &mime_type, &data);
    let extractor = (extraction_status == "success").then_some("plain-text");
    let extractor_version = (extraction_status == "success").then_some("1");

    match repo::insert(
        pool,
        new_id(),
        user_id,
        request.project_id,
        &file_name,
        &mime_type,
        data.len() as i64,
        &sha256,
        &data,
        &privacy_level,
        request.generated.unwrap_or(false),
        &extraction_status,
        extracted_text.as_deref(),
        extractor,
        extractor_version,
    )
    .await
    {
        Ok(attachment) => Ok(attachment),
        Err(error) if is_unique_violation(&error) => {
            repo::find_active_by_sha(pool, user_id, &sha256)
                .await?
                .ok_or(ServiceError::NotFound)
        }
        Err(error) => Err(error.into()),
    }
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
    entity_type: Option<&str>,
    entity_id: Option<Uuid>,
) -> Result<AttachmentList, ServiceError> {
    let normalized_type = entity_type.map(str::trim).filter(|value| !value.is_empty());
    if entity_id.is_some() && normalized_type.is_none() {
        return Err(ServiceError::validation(
            "entityType",
            "按实体筛选附件时 entityType 不能为空",
        ));
    }
    if let Some(value) = normalized_type
        && !matches!(
            value,
            "project" | "task" | "record_entry" | "kb_document_version" | "chat_session"
        )
    {
        return Err(ServiceError::validation(
            "entityType",
            "entityType 不属于受支持的附件关联类型",
        ));
    }
    if let Some(project_id) = project_id {
        projects::fetch_project_ref(pool, user_id, project_id)
            .await?
            .ok_or(ServiceError::NotFound)?;
    }
    let items = repo::list(pool, user_id, project_id, normalized_type, entity_id).await?;
    Ok(AttachmentList { items })
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
) -> Result<Attachment, ServiceError> {
    repo::find_active(pool, user_id, attachment_id)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn download(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
) -> Result<super::model::AttachmentDownload, ServiceError> {
    repo::fetch_download(pool, user_id, attachment_id)
        .await?
        .ok_or(ServiceError::NotFound)
}

/// Extracted texts that the AI context builder may include for one project.
pub async fn list_ai_attachments(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<AiAttachmentRow>, sqlx::Error> {
    repo::list_ai_attachments(pool, user_id, project_id).await
}

pub async fn text(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
) -> Result<AttachmentTextResponse, ServiceError> {
    repo::find_text(pool, user_id, attachment_id)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn set_manual_text(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
    request: ManualTextRequest,
) -> Result<AttachmentTextResponse, ServiceError> {
    let text = normalize_text(request.text.as_deref(), "text", "提取文本", MAX_TEXT_CHARS)?;
    repo::set_manual_text(pool, user_id, attachment_id, &text)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn delete(pool: &PgPool, user_id: Uuid, attachment_id: Uuid) -> Result<(), ServiceError> {
    if repo::soft_delete(pool, user_id, attachment_id).await? {
        Ok(())
    } else {
        Err(ServiceError::NotFound)
    }
}

async fn resolve_link_project(
    pool: &PgPool,
    user_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
) -> Result<Option<Uuid>, ServiceError> {
    match entity_type {
        "project" => {
            projects::ensure_project_writable(pool, user_id, entity_id).await?;
            Ok(Some(entity_id))
        }
        "task" => {
            let row: Option<Option<Uuid>> =
                sqlx::query_scalar("SELECT project_id FROM tasks WHERE id = $1 AND user_id = $2")
                    .bind(entity_id)
                    .bind(user_id)
                    .fetch_optional(pool)
                    .await?;
            let project_id = row.ok_or(ServiceError::NotFound)?;
            if let Some(project_id) = project_id {
                projects::ensure_project_writable(pool, user_id, project_id).await?;
            }
            Ok(project_id)
        }
        "record_entry" => {
            let row: Option<Option<Uuid>> = sqlx::query_scalar(
                "SELECT e.project_id FROM record_entries e \
                 JOIN record_sessions s ON s.id = e.session_id \
                 WHERE e.id = $1 AND s.user_id = $2",
            )
            .bind(entity_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
            let project_id = row.ok_or(ServiceError::NotFound)?;
            if let Some(project_id) = project_id {
                projects::ensure_project_writable(pool, user_id, project_id).await?;
            }
            Ok(project_id)
        }
        "kb_document_version" => {
            let row: Option<Option<Uuid>> = sqlx::query_scalar(
                "SELECT d.project_id FROM kb_document_versions v \
                 JOIN kb_documents d ON d.id = v.document_id \
                 WHERE v.id = $1 AND d.user_id = $2 AND d.deleted_at IS NULL",
            )
            .bind(entity_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
            let project_id = row.ok_or(ServiceError::NotFound)?;
            if let Some(project_id) = project_id {
                projects::ensure_project_writable(pool, user_id, project_id).await?;
            }
            Ok(project_id)
        }
        "chat_session" => {
            let row: Option<Option<Uuid>> = sqlx::query_scalar(
                "SELECT project_id FROM ai_chat_sessions WHERE id = $1 AND user_id = $2",
            )
            .bind(entity_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
            Ok(row.ok_or(ServiceError::NotFound)?)
        }
        _ => Err(ServiceError::validation(
            "entityType",
            "entityType 不属于受支持的附件关联类型",
        )),
    }
}

pub async fn link(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
    request: LinkAttachmentRequest,
) -> Result<AttachmentLink, ServiceError> {
    repo::find_active(pool, user_id, attachment_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let entity_type = normalize_text(
        request.entity_type.as_deref(),
        "entityType",
        "关联实体类型",
        40,
    )?;
    let entity_id = request
        .entity_id
        .ok_or_else(|| ServiceError::validation("entityId", "entityId 不能为空"))?;
    let project_id = resolve_link_project(pool, user_id, &entity_type, entity_id).await?;
    Ok(repo::insert_link(
        pool,
        user_id,
        attachment_id,
        &entity_type,
        entity_id,
        project_id,
        new_id(),
    )
    .await?)
}

/// Used by other modules to validate an attachment that will be attached to a new object.
pub(crate) async fn ensure_active(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
) -> Result<Attachment, ServiceError> {
    get(pool, user_id, attachment_id).await
}
