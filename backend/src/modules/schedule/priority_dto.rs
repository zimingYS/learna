//! M04 动态优先级与超载建议 DTO。

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct PriorityItem {
    pub project_id: Uuid,
    pub project_name: String,
    pub status: String,
    pub importance_level: i16,
    pub priority_score: i32,
    pub priority_reasons: Vec<String>,
    pub deadline_risk: String,
    pub commitment_risk: String,
    pub confidence: String,
}

#[derive(Debug, Serialize)]
pub struct PriorityListData {
    pub items: Vec<PriorityItem>,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SuggestionQuery {
    pub date: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SuggestionItem {
    pub project_id: Uuid,
    pub project_name: String,
    pub priority_score: i32,
    pub suggested_minutes: i32,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct ScheduleSuggestionData {
    pub date: NaiveDate,
    pub target_minutes: i32,
    pub scheduled_minutes: i32,
    pub remaining_minutes: i32,
    pub over_budget: bool,
    pub items: Vec<SuggestionItem>,
    pub advice: Vec<String>,
    pub generated_at: DateTime<Utc>,
}
