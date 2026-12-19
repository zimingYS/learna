use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::records::Record;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusSession {
    pub id: Uuid,
    pub task_id: Uuid,
    pub task_title: String,
    pub task_notes: String,
    pub project_id: Uuid,
    pub project_name: String,
    pub mode: String,
    pub status: String,
    pub started_at: DateTime<Utc>,
    pub paused_at: Option<DateTime<Utc>>,
    pub paused_seconds: i32,
    pub elapsed_seconds: Option<i32>,
    pub outcome: Option<String>,
    pub ended_at: Option<DateTime<Utc>>,
    pub minutes: Option<i32>,
    pub record_id: Option<Uuid>,
    pub dependencies_met: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentFocusResponse {
    pub session: Option<FocusSession>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartFocusRequest {
    pub task_id: Option<Uuid>,
    pub mode: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompleteFocusRequest {
    pub minutes: Option<i32>,
    pub note: Option<String>,
    pub request_id: Option<String>,
    pub outcome: Option<String>,
    pub stop_point: Option<String>,
    pub question: Option<String>,
    pub project_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompleteFocusResponse {
    pub session: FocusSession,
    pub record: Record,
}
