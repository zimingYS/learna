//! 提案 DTO：对外契约、对内（Python）报文与取数行结构。

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use uuid::Uuid;

use crate::shared::enums::{ProposalStatus, ProposalType};

// ==================== 对外：浏览器 → Rust ====================

/// 生成提案请求。
#[derive(Debug, Deserialize)]
pub struct ProposeRequest {
    /// 1–30，缺省 7（提案窗口短期才有意义）。
    pub period_days: Option<i32>,
    pub project_id: Option<Uuid>,
}

/// 提案列表查询。
#[derive(Debug, Deserialize)]
pub struct ProposalQuery {
    pub status: Option<String>,
    pub project_id: Option<Uuid>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

// ==================== 对外：Rust → 浏览器 ====================

#[derive(Debug, Clone, Serialize)]
pub struct ProposalItem {
    pub id: Uuid,
    pub proposal_type: ProposalType,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub payload: serde_json::Value,
    pub reason: String,
    pub status: ProposalStatus,
    pub is_expired: bool,
    pub created_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub applied_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProposalListData {
    pub items: Vec<ProposalItem>,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct ProposalContextDto {
    pub period_days: i32,
    pub project_id: Option<Uuid>,
    pub planned_count: i64,
    pub task_count: i64,
    pub session_count: i64,
    pub truncated: bool,
}

#[derive(Debug, Serialize)]
pub struct ProposeResult {
    pub items: Vec<ProposalItem>,
    pub model: String,
    pub generated_at: DateTime<Utc>,
    pub context: ProposalContextDto,
}

// ==================== 对内：Rust → Python ====================

#[derive(Debug, Serialize)]
pub struct PythonProposeRequest {
    pub period_days: i32,
    pub project_id: Option<Uuid>,
    pub context: ProposalContext,
}

#[derive(Debug, Serialize)]
pub struct ProposalContext {
    pub period_days: i32,
    pub project_id: Option<Uuid>,
    pub planned_activities: Vec<PlannedActivityDigest>,
    pub tasks: Vec<ProposalTaskDigest>,
    pub recent_sessions: Vec<RecentSessionDigest>,
}

#[derive(Debug, Serialize)]
pub struct PlannedActivityDigest {
    pub id: Uuid,
    pub scheduled_date: NaiveDate,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub planned_minutes: i32,
    pub activity_type: String,
    pub title: Option<String>,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct ProposalTaskDigest {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub stage_id: Option<Uuid>,
    pub title: String,
    pub status: String,
    pub priority: i16,
    pub estimated_minutes: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct RecentSessionDigest {
    pub title: Option<String>,
    pub activity_type: String,
    pub started_at: String,
    pub duration_minutes: i32,
    pub project_name: Option<String>,
    pub problems: Option<String>,
}

// ==================== 对内：Python → Rust ====================

#[derive(Debug, Deserialize)]
pub struct PythonProposalEnvelope {
    pub data: Option<PythonProposalData>,
}

#[derive(Debug, Deserialize)]
pub struct PythonProposalData {
    pub proposals: Vec<PythonProposalDraft>,
    pub model: String,
}

/// Python 只保证外层字段；payload 为 JSONB，由 `payload.rs` 做严格白名单校验。
#[derive(Debug, Deserialize)]
pub struct PythonProposalDraft {
    pub proposal_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub reason: String,
    pub payload: serde_json::Value,
}

// ==================== 取数行结构 ====================

#[derive(Debug, sqlx::FromRow)]
pub struct ProposalRow {
    pub id: Uuid,
    pub proposal_type: String,
    pub target_type: String,
    pub target_id: Option<Uuid>,
    pub payload: Json<serde_json::Value>,
    pub reason: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub applied_at: Option<DateTime<Utc>>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct PlannedActivityRow {
    pub id: Uuid,
    pub scheduled_date: NaiveDate,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub planned_minutes: i32,
    pub activity_type: String,
    pub title: Option<String>,
    pub status: String,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ProposalTaskRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub stage_id: Option<Uuid>,
    pub title: String,
    pub status: String,
    pub priority: i16,
    pub estimated_minutes: Option<i32>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct RecentSessionRow {
    pub title: Option<String>,
    pub activity_type: String,
    pub started_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub project_name: Option<String>,
    pub problems: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct CountRow {
    pub planned_count: i64,
    pub task_count: i64,
    pub session_count: i64,
}
