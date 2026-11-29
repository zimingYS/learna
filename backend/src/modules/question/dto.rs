//! 题库域 DTO：题目 / 版本 / 选项 / 知识点 / 审核。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::enums::{QuestionActor, QuestionReviewStatus, QuestionSource, QuestionType};
use crate::shared::patch::double_option;

// ==================== Row（DB 读取） ====================

/// `questions` 行（列表与详情共用标量部分）。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QuestionRow {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub question_type: String,
    pub source: String,
    pub review_status: String,
    pub difficulty: Option<i16>,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 列表行：题目标量 + 当前版本摘要 + 练习统计。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QuestionListRow {
    pub id: Uuid,
    pub question_type: String,
    pub source: String,
    pub review_status: String,
    pub difficulty: Option<i16>,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version_no: i32,
    pub stem: String,
    pub attempt_count: i64,
    pub correct_count: i64,
}

/// `question_versions` 行。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QuestionVersionRow {
    pub id: Uuid,
    pub question_id: Uuid,
    pub version_no: i32,
    pub stem: String,
    pub answer_payload: serde_json::Value,
    pub answer_schema_version: String,
    pub analysis: Option<String>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}

/// `question_options` 行。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QuestionOptionRow {
    pub id: Uuid,
    pub question_version_id: Uuid,
    pub option_key: String,
    pub content: String,
    pub is_correct: bool,
    pub sequence_no: i16,
}

/// 题目关联的知识点（join `learning_contents`）。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct KnowledgePointRow {
    pub question_id: Uuid,
    pub content_id: Uuid,
    pub title: String,
    pub is_primary: bool,
}

// ==================== 对外响应 ====================

/// 选项响应。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionOptionDto {
    pub option_key: String,
    pub content: String,
    pub is_correct: bool,
    pub sequence_no: i16,
}

/// 知识点引用。
#[derive(Debug, Clone, Serialize)]
pub struct KnowledgePointRefDto {
    pub content_id: Uuid,
    pub title: String,
    pub is_primary: bool,
}

/// 题库列表项（不含答案、解析与选项正确性）。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionSummaryDto {
    pub id: Uuid,
    pub question_type: QuestionType,
    pub source: QuestionSource,
    pub review_status: QuestionReviewStatus,
    pub difficulty: Option<i16>,
    pub stem: String,
    pub version_no: i32,
    pub knowledge_points: Vec<KnowledgePointRefDto>,
    pub attempt_count: i64,
    pub correct_count: i64,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 题目详情（仅所有者可读，含答案与解析）。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionDetailDto {
    pub id: Uuid,
    pub question_type: QuestionType,
    pub source: QuestionSource,
    pub review_status: QuestionReviewStatus,
    pub difficulty: Option<i16>,
    pub stem: String,
    pub version_no: i32,
    pub answer_payload: serde_json::Value,
    pub answer_schema_version: String,
    pub analysis: Option<String>,
    pub options: Vec<QuestionOptionDto>,
    pub knowledge_points: Vec<KnowledgePointRefDto>,
    pub attempt_count: i64,
    pub correct_count: i64,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 版本响应。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionVersionDto {
    pub id: Uuid,
    pub version_no: i32,
    pub stem: String,
    pub answer_payload: serde_json::Value,
    pub answer_schema_version: String,
    pub analysis: Option<String>,
    pub created_by: QuestionActor,
    pub options: Vec<QuestionOptionDto>,
    pub created_at: DateTime<Utc>,
}

/// 列表数据。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionListData {
    pub items: Vec<QuestionSummaryDto>,
    pub total: i64,
}

/// 版本列表数据。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionVersionListData {
    pub items: Vec<QuestionVersionDto>,
    pub total: i64,
}

// ==================== 请求 ====================

/// 题库列表查询。
#[derive(Debug, Clone, Deserialize)]
pub struct QuestionQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub question_type: Option<String>,
    pub review_status: Option<String>,
    pub source: Option<String>,
    pub content_id: Option<Uuid>,
    pub keyword: Option<String>,
    pub include_archived: Option<bool>,
}

/// 选项输入。
#[derive(Debug, Clone, Deserialize)]
pub struct QuestionOptionInput {
    pub option_key: String,
    pub content: String,
    pub is_correct: bool,
}

/// 创建题目请求。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateQuestionRequest {
    pub question_type: String,
    pub stem: String,
    pub answer_payload: serde_json::Value,
    pub options: Option<Vec<QuestionOptionInput>>,
    pub analysis: Option<String>,
    pub difficulty: Option<i16>,
    pub knowledge_point_ids: Option<Vec<Uuid>>,
    pub review_status: Option<String>,
    /// 只读字段；出现即 422（与 M03/M05 的不可写字段口径一致）
    pub source: Option<String>,
}

/// 修订题目请求。
///
/// `analysis` / `difficulty` 用三态（缺失＝不变、null＝置空、值＝更新）；
/// `question_type` / `source` / `review_status` 不可修改，出现即 422。
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateQuestionRequest {
    pub stem: Option<String>,
    pub answer_payload: Option<serde_json::Value>,
    pub options: Option<Vec<QuestionOptionInput>>,
    #[serde(default, deserialize_with = "double_option")]
    pub analysis: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub difficulty: Option<Option<i16>>,
    pub knowledge_point_ids: Option<Vec<Uuid>>,
    pub question_type: Option<String>,
    pub source: Option<String>,
    pub review_status: Option<String>,
}

/// 审核请求。
#[derive(Debug, Clone, Deserialize)]
pub struct ReviewQuestionRequest {
    pub action: String,
    pub reason: Option<String>,
}
// ==================== 错题本 ====================

/// `wrong_question_states` 行（join 当前版本摘要）。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct WrongQuestionRow {
    pub id: Uuid,
    pub question_id: Uuid,
    pub question_type: String,
    pub stem: String,
    pub project_id: Option<Uuid>,
    pub wrong_count: i32,
    pub consecutive_correct: i32,
    pub status: String,
    pub last_wrong_at: Option<DateTime<Utc>>,
    pub mastered_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 错题响应。
#[derive(Debug, Clone, Serialize)]
pub struct WrongQuestionDto {
    pub id: Uuid,
    pub question_id: Uuid,
    pub question_type: QuestionType,
    pub stem: String,
    pub project_id: Option<Uuid>,
    pub wrong_count: i32,
    pub consecutive_correct: i32,
    pub status: crate::shared::enums::WrongQuestionStatus,
    pub last_wrong_at: Option<DateTime<Utc>>,
    pub mastered_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub knowledge_points: Vec<KnowledgePointRefDto>,
}

/// 错题列表数据。
#[derive(Debug, Clone, Serialize)]
pub struct WrongQuestionListData {
    pub items: Vec<WrongQuestionDto>,
    pub total: i64,
}

/// 错题列表查询。
#[derive(Debug, Clone, Deserialize)]
pub struct WrongQuestionQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    /// 默认 `active`；传 `all` 表示全部状态
    pub status: Option<String>,
    pub project_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
}

/// 手动加入错题本请求。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateWrongQuestionRequest {
    pub question_id: Uuid,
    pub project_id: Option<Uuid>,
}

/// 标记错题状态请求。
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateWrongQuestionRequest {
    pub status: String,
}
