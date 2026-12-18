use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveShare {
    pub id: Uuid,
    pub source_project_id: Uuid,
    pub target_project_id: Uuid,
    pub source_project_name: String,
    pub target_project_name: String,
    pub view_allowed: bool,
    pub ai_read: bool,
    pub entry_ids: Vec<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveShareList {
    pub items: Vec<ArchiveShare>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateArchiveShareRequest {
    pub source_project_id: Option<Uuid>,
    pub target_project_id: Option<Uuid>,
    pub entry_ids: Option<Vec<Uuid>>,
    pub ai_read: Option<bool>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveAnnotation {
    pub id: Uuid,
    pub project_id: Uuid,
    pub share_id: Option<Uuid>,
    pub entry_id: Uuid,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveAnnotationList {
    pub items: Vec<ArchiveAnnotationView>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveAnnotationView {
    pub id: Uuid,
    pub project_id: Uuid,
    pub share_id: Option<Uuid>,
    pub entry_id: Uuid,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub source_available: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAnnotationRequest {
    pub entry_id: Option<Uuid>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SharedEntryRow {
    pub share_id: Uuid,
    pub source_project_id: Uuid,
    pub source_project_name: String,
    pub ai_read: bool,
    pub record_id: Uuid,
    pub entry_id: Uuid,
    pub content: String,
    pub minutes: i32,
    pub learned_on: NaiveDate,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedEntryView {
    pub share_id: Uuid,
    pub source_project_id: Uuid,
    pub source_project_name: String,
    pub ai_read: bool,
    pub record_id: Uuid,
    pub entry_id: Uuid,
    pub content: String,
    pub minutes: i32,
    pub learned_on: NaiveDate,
    pub occurred_at: DateTime<Utc>,
    pub annotations: Vec<ArchiveAnnotation>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnavailableSharedEntry {
    pub share_id: Option<Uuid>,
    pub source_project_id: Option<Uuid>,
    pub source_project_name: Option<String>,
    pub entry_id: Uuid,
    pub annotations: Vec<ArchiveAnnotation>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedEntryList {
    pub items: Vec<SharedEntryView>,
    pub unavailable: Vec<UnavailableSharedEntry>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopySharedEntryRequest {
    pub entry_id: Option<Uuid>,
    pub learned_on: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopySharedEntryResult {
    pub record_id: Uuid,
    pub entry_id: Uuid,
    pub learned_on: NaiveDate,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateExportRequest {
    pub project_id: Option<Uuid>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub include_p0: Option<bool>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ExportJob {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub file_name: String,
    pub status: String,
    pub filters: serde_json::Value,
    pub size_bytes: i64,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportJobList {
    pub items: Vec<ExportJob>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ExportEntryRow {
    pub learned_on: NaiveDate,
    pub occurred_at: DateTime<Utc>,
    pub record_id: Uuid,
    pub created_via: String,
    pub entry_id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub content: String,
    pub minutes: i32,
    pub ai_excluded: bool,
    pub copied_from_entry_id: Option<Uuid>,
    pub copied_from_project_id: Option<Uuid>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ExportAttachmentRow {
    pub id: Uuid,
    pub file_name: String,
    pub mime_type: String,
    pub privacy_level: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub data: Vec<u8>,
    pub entry_id: Uuid,
}
