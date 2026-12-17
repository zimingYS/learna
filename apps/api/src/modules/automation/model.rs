use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderSettings {
    pub daily_brief_enabled: bool,
    pub daily_brief_time: String,
    pub task_reminders_enabled: bool,
    pub task_reminder_lead_minutes: i32,
    pub deadline_t24: bool,
    pub deadline_t2: bool,
    pub quiet_start: String,
    pub quiet_end: String,
    pub hard_deadline_during_quiet: bool,
    pub hard_deadline_during_vacation: bool,
}

impl Default for ReminderSettings {
    fn default() -> Self {
        Self {
            daily_brief_enabled: true,
            daily_brief_time: "08:00".to_owned(),
            task_reminders_enabled: false,
            task_reminder_lead_minutes: 10,
            deadline_t24: true,
            deadline_t2: true,
            quiet_start: "22:00".to_owned(),
            quiet_end: "08:00".to_owned(),
            hard_deadline_during_quiet: false,
            hard_deadline_during_vacation: false,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateReminderSettingsRequest {
    pub daily_brief_enabled: Option<bool>,
    pub daily_brief_time: Option<String>,
    pub task_reminders_enabled: Option<bool>,
    pub task_reminder_lead_minutes: Option<i32>,
    pub deadline_t24: Option<bool>,
    pub deadline_t2: Option<bool>,
    pub quiet_start: Option<String>,
    pub quiet_end: Option<String>,
    pub hard_deadline_during_quiet: Option<bool>,
    pub hard_deadline_during_vacation: Option<bool>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Vacation {
    pub id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VacationList {
    pub items: Vec<Vacation>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVacationRequest {
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub note: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateVacationRequest {
    pub end_date: Option<Option<NaiveDate>>,
    pub note: Option<Option<String>>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub related_type: Option<String>,
    pub related_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub read_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationList {
    pub items: Vec<Notification>,
    pub unread_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkAllResult {
    pub updated: u64,
}
