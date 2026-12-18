use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct KbFolder {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    pub name: String,
    pub scope: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct KbDocumentSummary {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub folder_id: Option<Uuid>,
    pub title: String,
    pub ai_excluded: bool,
    pub scope: String,
    pub current_version: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct KbDocument {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub folder_id: Option<Uuid>,
    pub title: String,
    pub content_md: String,
    pub ai_excluded: bool,
    pub scope: String,
    pub draft_revision: i32,
    pub current_version_id: Option<Uuid>,
    pub current_version: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct KbDocumentVersion {
    pub id: Uuid,
    pub document_id: Uuid,
    pub version: i32,
    pub content_md: String,
    pub attachment_id: Option<Uuid>,
    pub is_current: bool,
    pub change_note: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct KbDocumentRef {
    pub id: Uuid,
    pub project_id: Uuid,
    pub document_id: Uuid,
    pub title: String,
    pub current_version: Option<i32>,
    pub updated_at: DateTime<Utc>,
    pub source_available: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct KbAnnotation {
    pub id: Uuid,
    pub project_id: Uuid,
    pub document_id: Uuid,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbTreeResponse {
    pub folders: Vec<KbFolder>,
    pub documents: Vec<KbDocumentSummary>,
    pub references: Vec<KbDocumentRef>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbSearchItem {
    pub id: Uuid,
    pub folder_id: Option<Uuid>,
    pub title: String,
    pub snippet: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbSearchResponse {
    pub items: Vec<KbSearchItem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbVersionList {
    pub items: Vec<KbDocumentVersion>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbAnnotationList {
    pub items: Vec<KbAnnotation>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbDocumentList {
    pub items: Vec<KbDocumentSummary>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct KbDocumentReferencingProject {
    pub project_id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbDocumentReferenceList {
    pub items: Vec<KbDocumentReferencingProject>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFolderRequest {
    pub name: Option<String>,
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFolderRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub parent_id: Option<Option<Uuid>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDocumentRequest {
    pub title: Option<String>,
    pub folder_id: Option<Uuid>,
    pub content_md: Option<String>,
    pub ai_excluded: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDocumentRequest {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub folder_id: Option<Option<Uuid>>,
    pub content_md: Option<String>,
    pub ai_excluded: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishDocumentRequest {
    pub expected_version: Option<i32>,
    pub change_note: Option<String>,
    pub attachment_id: Option<Uuid>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreVersionRequest {
    pub version: Option<i32>,
    pub expected_version: Option<i32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReferenceRequest {
    pub document_id: Option<Uuid>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAnnotationRequest {
    pub body: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAnnotationRequest {
    pub body: Option<String>,
}
