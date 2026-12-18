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

/// Share of the period's original plan items that were rescheduled or cancelled.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanAdjustment {
    pub adjusted: i64,
    pub planned: i64,
    pub percent: Option<f64>,
}

/// Median actual/estimated ratio for completed tasks with focus time.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EstimateVariance {
    pub sample_count: i64,
    pub median_ratio: Option<f64>,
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
    pub plan_adjustment: PlanAdjustment,
    pub estimate_variance: EstimateVariance,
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
pub struct MasteryOverview {
    pub knowledge_points: i64,
    pub average_score: Option<f64>,
    pub fully_mastered: i64,
    pub needs_review: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewOverview {
    pub due_today: i64,
    pub overdue: i64,
    pub new_available: i64,
    pub total_available: i64,
    pub reviews_today: i64,
    pub on_time_rate: Option<f64>,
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
    pub mastery: MasteryOverview,
    pub review: ReviewOverview,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPeriodStats {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub total_minutes: i64,
    pub plan_completion: PlanCompletion,
    pub plan_adjustment: PlanAdjustment,
    pub estimate_variance: EstimateVariance,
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
    pub mastery: MasteryOverview,
    pub review: ReviewOverview,
}
