//! 复习域 DTO：队列项 / 复习记录 / 提交请求 / 列表查询。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::shared::enums::{
    ContentType, RescheduleOperationSource, ReviewItemStatus, ReviewPerformance,
    ReviewPolicyScopeType, ReviewScopeType, ReviewType,
};

// ==================== Row（DB 读取） ====================

/// `review_items` 行。
#[derive(Debug, Clone, FromRow)]
pub struct ReviewItemRow {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub project_content_id: Option<Uuid>,
    pub content_id: Uuid,
    pub scope_type: String,
    pub review_type: String,
    pub status: String,
    pub next_review_at: Option<DateTime<Utc>>,
    pub interval_seconds: i64,
    pub ease_factor: Option<f64>,
    pub algorithm_version: String,
    pub auto_review_enabled: bool,
    pub repetition_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// `review_records` 行。
#[derive(Debug, Clone, FromRow)]
pub struct ReviewRecordRow {
    pub id: Uuid,
    pub review_item_id: Uuid,
    pub learning_session_id: Option<Uuid>,
    pub reviewed_at: DateTime<Utc>,
    pub performance: String,
    pub user_feedback: Option<String>,
    pub error_count: Option<i32>,
    pub duration_minutes: Option<i32>,
    pub resulting_level: Option<i16>,
    pub scheduler_snapshot: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

// ==================== 对外响应 ====================

/// 队列项响应（含调度状态与内容信息）。
#[derive(Debug, Clone, Serialize)]
pub struct ReviewItemDto {
    pub id: Uuid,
    pub project_content_id: Option<Uuid>,
    pub content_id: Uuid,
    pub content_title: String,
    pub content_type: Option<ContentType>,
    pub scope_type: ReviewScopeType,
    pub review_type: ReviewType,
    pub status: ReviewItemStatus,
    pub next_review_at: Option<DateTime<Utc>>,
    pub interval_seconds: i64,
    pub ease_factor: Option<f64>,
    pub algorithm_version: String,
    pub auto_review_enabled: bool,
    pub repetition_count: i32,
    pub record_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 复习记录响应。
#[derive(Debug, Clone, Serialize)]
pub struct ReviewRecordDto {
    pub id: Uuid,
    pub review_item_id: Uuid,
    pub learning_session_id: Option<Uuid>,
    pub reviewed_at: DateTime<Utc>,
    pub performance: ReviewPerformance,
    pub user_feedback: Option<String>,
    pub error_count: Option<i32>,
    pub duration_minutes: Option<i32>,
    pub resulting_level: Option<i16>,
    pub scheduler_snapshot: serde_json::Value,
}

/// 列表响应。
#[derive(Debug, Clone, Serialize)]
pub struct ReviewItemListData {
    pub items: Vec<ReviewItemDto>,
    pub total: i64,
}

/// 记录列表响应。
#[derive(Debug, Clone, Serialize)]
pub struct ReviewRecordListData {
    pub items: Vec<ReviewRecordDto>,
    pub total: i64,
}

// ==================== 请求 ====================

/// 创建复习队列项请求。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateReviewItemRequest {
    /// 项目内容关联 ID（`scope_type = project_content` 时必填）。
    pub project_content_id: Option<Uuid>,
    /// 内容 ID（个人级复习必填；项目级可从 project_content 推导）。
    pub content_id: Option<Uuid>,
    pub review_type: Option<ReviewType>,
}

/// 提交一次复习请求。
#[derive(Debug, Clone, Deserialize)]
pub struct SubmitReviewRequest {
    pub performance: ReviewPerformance,
    pub user_feedback: Option<String>,
    /// 可选关联已有 LearningSession（M05），只引用不创建。
    pub learning_session_id: Option<Uuid>,
    pub error_count: Option<i32>,
    pub duration_minutes: Option<i32>,
}

/// 队列查询参数。
#[derive(Debug, Clone, Deserialize)]
pub struct ReviewItemQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    /// `today` / `overdue` / `upcoming` / `all`（默认 all）
    pub due: Option<String>,
    pub project_id: Option<Uuid>,
    pub content_type: Option<ContentType>,
    pub status: Option<ReviewItemStatus>,
}

// ==================== Phase 2: 策略与延期 ====================

/// 复习策略响应。
#[derive(Debug, Clone, Serialize)]
pub struct ReviewPolicyDto {
    pub id: Uuid,
    pub scope_type: ReviewPolicyScopeType,
    pub project_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
    pub content_type: Option<ContentType>,
    pub enabled: bool,
    pub algorithm_type: String,
    pub policy_config: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 创建/更新策略请求。
#[derive(Debug, Clone, Deserialize)]
pub struct UpsertPolicyRequest {
    pub scope_type: ReviewPolicyScopeType,
    pub project_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
    pub content_type: Option<ContentType>,
    pub enabled: Option<bool>,
    pub algorithm_type: Option<String>,
    pub policy_config: Option<serde_json::Value>,
}

/// 延期历史响应。
#[derive(Debug, Clone, Serialize)]
pub struct RescheduleHistoryDto {
    pub id: Uuid,
    pub review_item_id: Uuid,
    pub original_next_review_at: DateTime<Utc>,
    pub suggested_next_review_at: Option<DateTime<Utc>>,
    pub confirmed_next_review_at: Option<DateTime<Utc>>,
    pub postpone_reason: Option<String>,
    pub operation_source: RescheduleOperationSource,
    pub created_at: DateTime<Utc>,
}

/// 手动延期请求。
#[derive(Debug, Clone, Deserialize)]
pub struct RescheduleRequest {
    /// 新的下次复习日期。
    pub new_next_review_at: DateTime<Utc>,
    pub reason: Option<String>,
}

/// 接受重排建议请求。
#[derive(Debug, Clone, Deserialize)]
pub struct AcceptProposalRequest {
    /// 建议的新日期（由前端从 proposal 中取回）。
    pub suggested_next_review_at: DateTime<Utc>,
    pub reason: Option<String>,
}

// ==================== Phase 3: 共享 ====================

/// 共享请求。
#[derive(Debug, Clone, Deserialize)]
pub struct ShareReviewRequest {
    pub source_review_record_id: Uuid,
    pub target_project_content_id: Uuid,
    /// `evidence_only`（默认）/ `propose_schedule_update`
    pub share_type: Option<String>,
}

/// 共享响应。
#[derive(Debug, Clone, Serialize)]
pub struct ReviewShareDto {
    pub id: Uuid,
    pub source_review_record_id: Uuid,
    pub target_project_content_id: Uuid,
    pub share_type: String,
    pub created_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
}
