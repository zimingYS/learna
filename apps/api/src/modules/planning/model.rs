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
    pub task: Task,
    pub project: ProjectRef,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanResponse {
    pub date: NaiveDate,
    pub items: Vec<PlanItem>,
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
