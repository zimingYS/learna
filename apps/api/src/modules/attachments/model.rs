use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Attachment metadata. Raw bytes are never embedded in list responses.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub file_name: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub privacy_level: String,
    pub generated: bool,
    pub extraction_status: String,
    pub extractor: Option<String>,
    pub extractor_version: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentLink {
    pub id: Uuid,
    pub attachment_id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub project_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentList {
    pub items: Vec<Attachment>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentTextResponse {
    pub id: Uuid,
    pub extraction_status: String,
    pub extracted_text: Option<String>,
    pub extractor: Option<String>,
    pub extractor_version: Option<String>,
}

/// Attachment metadata plus raw bytes, used only by the authenticated download
/// endpoint.
#[derive(Debug, Clone, FromRow)]
pub struct AttachmentDownload {
    #[sqlx(flatten)]
    pub attachment: Attachment,
    pub data: Vec<u8>,
}

/// Minimal attachment text view used when building AI context.
#[derive(Debug, Clone, FromRow)]
pub struct AiAttachmentRow {
    pub id: Uuid,
    pub file_name: String,
    pub extracted_text: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadAttachmentRequest {
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub content_base64: Option<String>,
    pub project_id: Option<Uuid>,
    pub privacy_level: Option<String>,
    pub generated: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkAttachmentRequest {
    pub entity_type: Option<String>,
    pub entity_id: Option<Uuid>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualTextRequest {
    pub text: Option<String>,
}
