//! 报表域 DTO：Dashboard / 项目分析 / 内容分析。

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::enums::{ContentType, ProjectContentStatus, ProjectStatus};

// ==================== 请求 ====================

/// 时间区间；`from` / `to` 用字符串接收，便于统一 422 信封。
#[derive(Debug, Clone, Deserialize)]
pub struct RangeQuery {
    pub from: Option<String>,
    pub to: Option<String>,
    /// 趋势粒度 day / week / month；生活统计固定按日，忽略该参数。
    pub granularity: Option<String>,
}

/// 内容分析查询；`project_id` 必填，字符串接收后统一校验。
#[derive(Debug, Clone, Deserialize)]
pub struct ContentAnalysisQuery {
    pub project_id: Option<String>,
}

// ==================== Row（DB 读取） ====================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DashboardSummaryRow {
    pub total_minutes: i64,
    pub session_count: i64,
    pub active_days: i64,
    pub active_project_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ProjectSummaryRow {
    pub total_minutes: i64,
    pub session_count: i64,
    pub active_days: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DailyPointRow {
    pub date: NaiveDate,
    pub minutes: i64,
    pub session_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ActiveProjectRow {
    pub project_id: Uuid,
    pub name: String,
    pub minutes: i64,
    pub session_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ProjectRow {
    pub id: Uuid,
    pub name: String,
    pub status: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StatusCountRow {
    pub status: String,
    pub count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ContentAnalysisRow {
    pub content_id: Uuid,
    pub title: String,
    pub content_type: String,
    pub current_status: String,
    pub target_mastery_level: Option<i16>,
    pub recognized_level: Option<i16>,
    pub self_level: Option<i16>,
    pub assessed_at: Option<DateTime<Utc>>,
}

// ==================== 对外响应 ====================

#[derive(Debug, Clone, Serialize)]
pub struct DateRangeDto {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub timezone: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DailyPointDto {
    pub date: NaiveDate,
    pub minutes: i64,
    pub session_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardSummaryDto {
    pub total_minutes: i64,
    pub session_count: i64,
    pub active_days: i64,
    pub active_project_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActiveProjectDto {
    pub project_id: Uuid,
    pub name: String,
    pub minutes: i64,
    pub session_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardDto {
    pub range: DateRangeDto,
    pub summary: DashboardSummaryDto,
    pub daily_series: Vec<DailyPointDto>,
    pub active_projects: Vec<ActiveProjectDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectRefDto {
    pub id: Uuid,
    pub name: String,
    pub status: ProjectStatus,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectSummaryDto {
    pub total_minutes: i64,
    pub session_count: i64,
    pub active_days: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskStatsDto {
    pub total: i64,
    pub todo: i64,
    pub in_progress: i64,
    pub blocked: i64,
    pub completed: i64,
    pub cancelled: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StageStatsDto {
    pub total: i64,
    pub pending: i64,
    pub active: i64,
    pub completed: i64,
    pub skipped: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectAnalysisDto {
    pub project: ProjectRefDto,
    pub range: DateRangeDto,
    pub summary: ProjectSummaryDto,
    pub daily_series: Vec<DailyPointDto>,
    pub task_stats: TaskStatsDto,
    pub stage_stats: StageStatsDto,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContentSummaryDto {
    pub content_count: i64,
    pub assessed_count: i64,
    pub unassessed_count: i64,
    pub weak_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LevelCountDto {
    pub level: i16,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TypeCountDto {
    pub content_type: ContentType,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContentAnalysisItemDto {
    pub content_id: Uuid,
    pub title: String,
    pub content_type: ContentType,
    pub current_status: ProjectContentStatus,
    pub target_mastery_level: Option<i16>,
    pub recognized_level: Option<i16>,
    pub self_level: Option<i16>,
    pub assessed_at: Option<DateTime<Utc>>,
    pub is_weak: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContentAnalysisDto {
    pub project_id: Uuid,
    pub summary: ContentSummaryDto,
    pub level_distribution: Vec<LevelCountDto>,
    pub type_distribution: Vec<TypeCountDto>,
    pub items: Vec<ContentAnalysisItemDto>,
    pub weak_items: Vec<ContentAnalysisItemDto>,
}
// ==================== 复习负荷 ====================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReviewLoadSummaryRow {
    pub overdue: i64,
    pub due_today: i64,
    pub next_7_days: i64,
    pub active_total: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReviewLoadDailyRow {
    #[sqlx(rename = "day")]
    pub date: NaiveDate,
    pub due_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReviewLoadItemRow {
    pub review_item_id: Uuid,
    pub content_id: Uuid,
    pub content_title: String,
    pub project_content_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub project_name: Option<String>,
    pub next_review_at: DateTime<Utc>,
    pub overdue: bool,
    pub days_until: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewLoadSummaryDto {
    pub overdue: i64,
    pub due_today: i64,
    pub next_7_days: i64,
    pub active_total: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewLoadDailyPointDto {
    pub date: NaiveDate,
    pub due_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewLoadItemDto {
    pub review_item_id: Uuid,
    pub content_id: Uuid,
    pub content_title: String,
    pub project_content_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub project_name: Option<String>,
    pub next_review_at: DateTime<Utc>,
    pub overdue: bool,
    pub days_until: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewLoadDto {
    pub timezone: String,
    pub summary: ReviewLoadSummaryDto,
    pub daily_series: Vec<ReviewLoadDailyPointDto>,
    pub items: Vec<ReviewLoadItemDto>,
}
// ==================== 计划分析 ====================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PlanSummaryRow {
    pub planned_minutes: i64,
    pub planned_count: i64,
    pub completed_count: i64,
    pub skipped_count: i64,
    pub cancelled_count: i64,
    pub scheduled_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PlanActualSummaryRow {
    pub actual_minutes: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PlanTaskSummaryRow {
    pub task_completed_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PlanDailyRow {
    pub date: NaiveDate,
    pub planned_minutes: i64,
    pub planned_count: i64,
    pub completed_count: i64,
    pub actual_minutes: i64,
    pub task_completed_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanAnalysisSummaryDto {
    pub planned_minutes: i64,
    pub actual_minutes: i64,
    pub variance_minutes: i64,
    pub planned_count: i64,
    pub completed_count: i64,
    pub skipped_count: i64,
    pub cancelled_count: i64,
    pub scheduled_count: i64,
    pub completion_rate: f64,
    pub task_completed_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanDailyPointDto {
    pub date: NaiveDate,
    pub planned_minutes: i64,
    pub planned_count: i64,
    pub completed_count: i64,
    pub actual_minutes: i64,
    pub task_completed_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanAnalysisDto {
    pub range: DateRangeDto,
    pub summary: PlanAnalysisSummaryDto,
    pub daily_series: Vec<PlanDailyPointDto>,
}
// ==================== 生活统计 ====================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LifeSleepRow {
    pub nights: i64,
    pub total_minutes: i64,
    pub avg_minutes: f64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LifeExerciseRow {
    pub sessions: i64,
    pub total_minutes: i64,
    pub total_distance_meters: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LifeMealRow {
    pub meal_type: String,
    pub count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LifeBodyRow {
    pub count: i64,
    pub latest_weight_kg: Option<f64>,
    pub latest_measured_at: Option<DateTime<Utc>>,
    pub first_weight_kg: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifeSleepSummaryDto {
    pub nights: i64,
    pub total_minutes: i64,
    pub avg_duration_minutes: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifeExerciseSummaryDto {
    pub sessions: i64,
    pub total_minutes: i64,
    pub total_distance_meters: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifeMealSummaryDto {
    pub total_count: i64,
    pub breakfast: i64,
    pub lunch: i64,
    pub dinner: i64,
    pub snack: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifeBodySummaryDto {
    pub latest_weight_kg: Option<f64>,
    pub latest_measured_at: Option<DateTime<Utc>>,
    pub weight_change_kg: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifeAnalysisDto {
    pub range: DateRangeDto,
    pub available: bool,
    pub sleep: LifeSleepSummaryDto,
    pub exercise: LifeExerciseSummaryDto,
    pub meal: LifeMealSummaryDto,
    pub body: LifeBodySummaryDto,
}
