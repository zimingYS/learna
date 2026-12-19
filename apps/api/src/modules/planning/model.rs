use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::projects::{ProjectRef, Task};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanItem {
    pub id: Uuid,
    pub planned_for: NaiveDate,
    pub status: String,
    pub completed_at: Option<DateTime<Utc>>,
    /// Set while the user has chosen this item as the main task of its day.
    pub pinned_at: Option<DateTime<Utc>>,
    /// True when the item is still planned for a date before the current learning date.
    pub overdue: bool,
    /// Whether all task dependencies are completed; completion of the item is blocked otherwise.
    pub dependencies_met: bool,
    pub task: Task,
    pub project: ProjectRef,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanCapacity {
    /// False until the account has configured weekly availability.
    pub configured: bool,
    pub available_minutes: i32,
    /// Estimated minutes plus buffers of non-cancelled items planned for the date.
    pub planned_minutes: i64,
    pub remaining_minutes: i64,
    pub overloaded: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewLoad {
    pub due: i64,
    pub overdue: i64,
    pub new_available: i64,
    pub total: i64,
    pub estimated_minutes: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanResponse {
    pub date: NaiveDate,
    pub items: Vec<PlanItem>,
    pub capacity: PlanCapacity,
    pub overdue_items: Vec<PlanItem>,
    pub review_load: ReviewLoad,
    pub qa_mode: bool,
    pub open_question_count: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetQaModeRequest {
    pub date: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePlanItemRequest {
    pub task_id: Option<Uuid>,
    pub planned_for: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePlanItemRequest {
    pub planned_for: Option<String>,
}
