//! M02 Phase 2：项目调度配置与业务事件 DTO。
//!
//! 契约来源：`openapi.yaml` 的 `/projects/{project_id}/priority-overrides`、
//! `/commitment-rules`、`/commitment-status`、`/events`。

use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::shared::{
    AppError, AppResult, CommitmentMetricType, CommitmentPeriodType, PriorityMarkerType,
    PriorityOverrideStatus, ProjectEventActor, ProjectEventType, double_option,
};

/// 临时标记行（`project_priority_overrides` 的物理形状）
#[derive(Debug, sqlx::FromRow)]
pub struct PriorityOverrideRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub marker_type: String,
    pub effective_from: DateTime<Utc>,
    pub effective_until: Option<DateTime<Utc>>,
    pub status: String,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 临时标记响应
#[derive(Debug, Serialize)]
pub struct PriorityOverrideItem {
    pub id: Uuid,
    pub project_id: Uuid,
    pub marker_type: PriorityMarkerType,
    pub effective_from: DateTime<Utc>,
    pub effective_until: Option<DateTime<Utc>>,
    pub status: PriorityOverrideStatus,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<PriorityOverrideRow> for PriorityOverrideItem {
    type Error = AppError;

    fn try_from(row: PriorityOverrideRow) -> AppResult<Self> {
        Ok(Self {
            id: row.id,
            project_id: row.project_id,
            marker_type: PriorityMarkerType::parse(&row.marker_type)?,
            effective_from: row.effective_from,
            effective_until: row.effective_until,
            status: PriorityOverrideStatus::parse(&row.status)?,
            note: row.note,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

/// 创建临时标记请求
#[derive(Debug, Deserialize)]
pub struct CreatePriorityOverrideRequest {
    pub marker_type: String,
    pub effective_from: DateTime<Utc>,
    pub effective_until: Option<DateTime<Utc>>,
    pub note: Option<String>,
}

/// 修改临时标记请求（三态；仅备注与生效截止时间可改）
#[derive(Debug, Deserialize)]
pub struct UpdatePriorityOverrideRequest {
    #[serde(default, deserialize_with = "double_option")]
    pub effective_until: Option<Option<DateTime<Utc>>>,
    #[serde(default, deserialize_with = "double_option")]
    pub note: Option<Option<String>>,
}

/// 临时标记列表查询
#[derive(Debug, Deserialize)]
pub struct PriorityOverrideQuery {
    pub status: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

/// 调度配置冲突（软警告，不阻断保存）
#[derive(Debug, Clone, Serialize)]
pub struct SchedulingConflict {
    pub kind: String,
    pub message: String,
    pub related_type: String,
    pub related_id: Uuid,
}

/// 临时标记列表响应
#[derive(Debug, Serialize)]
pub struct PriorityOverrideListData {
    pub items: Vec<PriorityOverrideItem>,
    pub total: i64,
    pub conflicts: Vec<SchedulingConflict>,
}

/// 创建 / 修改临时标记的结果
#[derive(Debug, Serialize)]
pub struct PriorityOverrideResult {
    pub item: PriorityOverrideItem,
    pub conflicts: Vec<SchedulingConflict>,
}

/// 投入保障规则行
#[derive(Debug, sqlx::FromRow)]
pub struct CommitmentRuleRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub period_type: String,
    pub metric_type: String,
    pub target_value: i32,
    pub effective_from: NaiveDate,
    pub effective_until: Option<NaiveDate>,
    pub enabled: bool,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 投入保障规则响应
#[derive(Debug, Serialize)]
pub struct CommitmentRuleItem {
    pub id: Uuid,
    pub project_id: Uuid,
    pub period_type: CommitmentPeriodType,
    pub metric_type: CommitmentMetricType,
    pub target_value: i32,
    pub effective_from: NaiveDate,
    pub effective_until: Option<NaiveDate>,
    pub enabled: bool,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<CommitmentRuleRow> for CommitmentRuleItem {
    type Error = AppError;

    fn try_from(row: CommitmentRuleRow) -> AppResult<Self> {
        Ok(Self {
            id: row.id,
            project_id: row.project_id,
            period_type: CommitmentPeriodType::parse(&row.period_type)?,
            metric_type: CommitmentMetricType::parse(&row.metric_type)?,
            target_value: row.target_value,
            effective_from: row.effective_from,
            effective_until: row.effective_until,
            enabled: row.enabled,
            note: row.note,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

/// 创建投入保障规则请求
#[derive(Debug, Deserialize)]
pub struct CreateCommitmentRuleRequest {
    pub period_type: String,
    pub metric_type: String,
    pub target_value: i32,
    pub effective_from: NaiveDate,
    pub effective_until: Option<NaiveDate>,
    pub note: Option<String>,
}

/// 修改投入保障规则请求
#[derive(Debug, Deserialize)]
pub struct UpdateCommitmentRuleRequest {
    pub target_value: Option<i32>,
    #[serde(default, deserialize_with = "double_option")]
    pub effective_until: Option<Option<NaiveDate>>,
    pub enabled: Option<bool>,
    #[serde(default, deserialize_with = "double_option")]
    pub note: Option<Option<String>>,
}

/// 投入保障规则列表查询
#[derive(Debug, Deserialize)]
pub struct CommitmentRuleQuery {
    pub enabled: Option<bool>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

/// 投入保障规则列表响应
#[derive(Debug, Serialize)]
pub struct CommitmentRuleListData {
    pub items: Vec<CommitmentRuleItem>,
    pub total: i64,
}

/// 单条投入保障规则的周期进度（派生值，不落表）
#[derive(Debug, Serialize)]
pub struct CommitmentProgressItem {
    pub rule_id: Uuid,
    pub period_type: CommitmentPeriodType,
    pub metric_type: CommitmentMetricType,
    pub target_value: i32,
    pub achieved_value: i64,
    pub remaining_value: i64,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub elapsed_days: i64,
    pub total_days: i64,
    pub metric_basis: &'static str,
    pub risk: &'static str,
}

/// 投入保障进度响应
#[derive(Debug, Serialize)]
pub struct CommitmentStatusData {
    pub items: Vec<CommitmentProgressItem>,
    pub conflicts: Vec<SchedulingConflict>,
    pub computed_at: DateTime<Utc>,
}

/// 项目事件行
#[derive(Debug, sqlx::FromRow)]
pub struct ProjectEventRow {
    pub id: Uuid,
    pub event_type: String,
    pub from_value: Option<sqlx::types::Json<serde_json::Value>>,
    pub to_value: Option<sqlx::types::Json<serde_json::Value>>,
    pub reason: Option<String>,
    pub actor: String,
    pub occurred_at: DateTime<Utc>,
}

/// 项目事件响应
#[derive(Debug, Serialize)]
pub struct ProjectEventItem {
    pub id: Uuid,
    pub event_type: ProjectEventType,
    pub from_value: Option<serde_json::Value>,
    pub to_value: Option<serde_json::Value>,
    pub reason: Option<String>,
    pub actor: ProjectEventActor,
    pub occurred_at: DateTime<Utc>,
}

impl TryFrom<ProjectEventRow> for ProjectEventItem {
    type Error = AppError;

    fn try_from(row: ProjectEventRow) -> AppResult<Self> {
        Ok(Self {
            id: row.id,
            event_type: ProjectEventType::parse(&row.event_type)?,
            from_value: row.from_value.map(|value| value.0),
            to_value: row.to_value.map(|value| value.0),
            reason: row.reason,
            actor: ProjectEventActor::parse(&row.actor)?,
            occurred_at: row.occurred_at,
        })
    }
}

/// 项目事件查询
#[derive(Debug, Deserialize)]
pub struct ProjectEventQuery {
    pub event_type: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

/// 项目事件列表响应
#[derive(Debug, Serialize)]
pub struct ProjectEventListData {
    pub items: Vec<ProjectEventItem>,
    pub total: i64,
}
