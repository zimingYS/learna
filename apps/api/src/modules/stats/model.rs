use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::modules::projects::GoalProgress;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanCompletion {
    pub done: i64,
    pub planned: i64,
    pub percent: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMinutes {
    pub project_id: Uuid,
    pub project_name: String,
    pub minutes: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodStats {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub total_minutes: i64,
    pub by_project: Vec<ProjectMinutes>,
    pub plan_completion: PlanCompletion,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalSummary {
    pub project_id: Uuid,
    pub project_name: String,
    pub goal_id: Uuid,
    pub title: String,
    pub progress: GoalProgress,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewStats {
    pub timezone: String,
    pub generated_at: DateTime<Utc>,
    pub week: PeriodStats,
    pub last30_days: PeriodStats,
    pub active_days7: i64,
    pub goals: Vec<GoalSummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPeriodStats {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub total_minutes: i64,
    pub plan_completion: PlanCompletion,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectStats {
    pub project_id: Uuid,
    pub timezone: String,
    pub generated_at: DateTime<Utc>,
    pub week: ProjectPeriodStats,
    pub last30_days: ProjectPeriodStats,
    pub active_days7: i64,
}
