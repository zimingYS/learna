//! 调度域 DTO：每日目标 / 计划活动。

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::enums::{ScheduleActivityStatus, ScheduleActivityType};
use crate::shared::patch::double_option;

// ==================== 请求 ====================

/// 日期区间；字符串接收后统一校验（兼容统一 422 信封）。
#[derive(Debug, Clone, Deserialize)]
pub struct RangeQuery {
    pub from: Option<String>,
    pub to: Option<String>,
}

/// 计划活动查询。
#[derive(Debug, Clone, Deserialize)]
pub struct ActivityQuery {
    pub from: Option<String>,
    pub to: Option<String>,
    pub status: Option<String>,
    pub project_id: Option<Uuid>,
}

/// 每日目标 upsert 请求。
#[derive(Debug, Clone, Deserialize)]
pub struct UpsertDailyGoalRequest {
    pub target_minutes: i32,
    pub note: Option<String>,
}

/// 创建计划活动请求。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateScheduledActivityRequest {
    pub scheduled_date: String,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub planned_minutes: i32,
    pub activity_type: String,
    pub task_id: Option<Uuid>,
    pub review_item_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub allow_conflict: Option<bool>,
}

/// 更新计划活动请求。
///
/// `starts_at` / `ends_at` 三态（缺失不变、null 清空、值更新）；
/// `activity_type` 与引用不可修改，出现即 422。
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateScheduledActivityRequest {
    pub scheduled_date: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub starts_at: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub ends_at: Option<Option<String>>,
    pub planned_minutes: Option<i32>,
    pub status: Option<String>,
    pub allow_conflict: Option<bool>,
    pub activity_type: Option<String>,
    pub task_id: Option<Uuid>,
    pub review_item_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
    #[serde(default, deserialize_with = "double_option")]
    pub project_id: Option<Option<Uuid>>,
}

// ==================== Row（DB 读取） ====================

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DailyGoalRow {
    pub goal_date: NaiveDate,
    pub target_minutes: i32,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ScheduledActivityRow {
    pub id: Uuid,
    pub scheduled_date: NaiveDate,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub planned_minutes: i32,
    pub activity_type: String,
    pub task_id: Option<Uuid>,
    pub review_item_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub title: Option<String>,
    pub status: String,
    pub source: String,
}

// ==================== 对外响应 ====================

#[derive(Debug, Clone, Serialize)]
pub struct DailyGoalDto {
    pub goal_date: NaiveDate,
    pub target_minutes: i32,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DailyGoalListData {
    pub items: Vec<DailyGoalDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduledActivityDto {
    pub id: Uuid,
    pub scheduled_date: NaiveDate,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub planned_minutes: i32,
    pub activity_type: ScheduleActivityType,
    pub task_id: Option<Uuid>,
    pub review_item_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub title: Option<String>,
    pub status: ScheduleActivityStatus,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduledActivityListData {
    pub items: Vec<ScheduledActivityDto>,
}
// ==================== 计划-学习链接 ====================

/// 建立关联请求：一次关联一条学习记录。
#[derive(Debug, Clone, Deserialize)]
pub struct LinkSessionRequest {
    pub learning_session_id: Uuid,
}

/// 已关联学习记录摘要（Session 起止 / 时长 / 主要项目）。
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ScheduledActivitySessionItem {
    pub learning_session_id: Uuid,
    pub linked_at: DateTime<Utc>,
    pub title: Option<String>,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub primary_project_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduledActivitySessionListData {
    pub items: Vec<ScheduledActivitySessionItem>,
}
