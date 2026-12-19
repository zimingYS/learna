use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::projects::ProjectRef;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordEntry {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub content: String,
    pub minutes: i32,
    pub ai_excluded: bool,
    pub copied_from_entry_id: Option<Uuid>,
    pub copied_from_project_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub id: Uuid,
    pub learned_on: NaiveDate,
    pub occurred_at: DateTime<Utc>,
    pub total_minutes: i32,
    pub created_via: String,
    pub entries: Vec<RecordEntry>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEntry {
    pub id: Uuid,
    pub record_id: Uuid,
    pub content: String,
    pub minutes: i32,
    pub ai_excluded: bool,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSection {
    pub project: ProjectRef,
    pub total_minutes: i64,
    pub entries: Vec<ArchiveEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Archive {
    pub date: NaiveDate,
    pub total_minutes: i64,
    pub sections: Vec<ArchiveSection>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordEntryInput {
    pub project_id: Option<Uuid>,
    pub content: Option<String>,
    pub minutes: Option<i32>,
    pub ai_excluded: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRecordRequest {
    pub total_minutes: Option<i32>,
    pub created_via: Option<String>,
    pub request_id: Option<String>,
    pub entries: Option<Vec<RecordEntryInput>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRecordRequest {
    pub total_minutes: Option<i32>,
    pub entries: Option<Vec<RecordEntryInput>>,
}
