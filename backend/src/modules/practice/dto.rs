//! 练习域 DTO：会话 / 题目（不含答案）/ 判分结果 / 逐题结果。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::enums::{PracticeGradedBy, PracticeMode, PracticeSessionStatus, QuestionType};

// ==================== Row（DB 读取） ====================

/// `practice_sessions` 行。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PracticeSessionRow {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub project_id: Option<Uuid>,
    pub mode: String,
    pub content_id: Option<Uuid>,
    pub question_set_id: Option<Uuid>,
    pub time_limit_seconds: Option<i32>,
    pub status: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub total_questions: i32,
    pub answered_count: i32,
    pub correct_count: i32,
    pub learning_session_id: Option<Uuid>,
}

/// 抽题行的公共部分（题目 + 当前版本）。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QuestionPickRow {
    pub question_id: Uuid,
    pub version_id: Uuid,
    pub question_type: String,
    pub stem: String,
}

/// 自定义模式需要额外区分「不存在 / 已归档」。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct CustomPickRow {
    pub question_id: Uuid,
    pub version_id: Uuid,
    pub question_type: String,
    pub stem: String,
    pub archived_at: Option<DateTime<Utc>>,
}

/// 选项行（练习侧不读取 `is_correct`）。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PracticeOptionRow {
    pub question_version_id: Uuid,
    pub option_key: String,
    pub content: String,
    pub sequence_no: i16,
    pub is_correct: bool,
}

/// 知识点行。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PracticeKnowledgePointRow {
    pub question_id: Uuid,
    pub content_id: Uuid,
}

/// 提交作答时读取的作答行 + 题目版本。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AnswerLockRow {
    pub answer_id: Uuid,
    pub question_version_id: Uuid,
    pub question_type: String,
    pub answered_at: Option<DateTime<Utc>>,
    pub archived_at: Option<DateTime<Utc>>,
    pub answer_payload: serde_json::Value,
    pub analysis: Option<String>,
}

/// 结果查询行。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AnswerDetailRow {
    pub question_id: Uuid,
    pub question_version_id: Uuid,
    pub sequence_no: i16,
    pub user_answer: Option<serde_json::Value>,
    pub score: Option<f64>,
    pub max_score: Option<f64>,
    pub is_correct: Option<bool>,
    pub graded_by: Option<String>,
    pub answered_at: Option<DateTime<Utc>>,
    pub duration_seconds: Option<i32>,
    pub question_type: String,
    pub stem: String,
    pub answer_payload: serde_json::Value,
    pub analysis: Option<String>,
}

// ==================== 对外响应 ====================

/// 练习会话响应。
#[derive(Debug, Clone, Serialize)]
pub struct PracticeSessionDto {
    pub id: Uuid,
    pub mode: PracticeMode,
    pub project_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
    pub question_set_id: Option<Uuid>,
    pub time_limit_seconds: Option<i32>,
    pub status: PracticeSessionStatus,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub total_questions: i32,
    pub answered_count: i32,
    pub correct_count: i32,
    pub learning_session_id: Option<Uuid>,
}

/// 练习中的选项（练习中不含 `is_correct`，结果页才回填）。
#[derive(Debug, Clone, Serialize)]
pub struct PracticeOptionDto {
    pub option_key: String,
    pub content: String,
    pub sequence_no: i16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_correct: Option<bool>,
}

/// 练习中的题目（不含答案与解析）。
#[derive(Debug, Clone, Serialize)]
pub struct PracticeQuestionDto {
    pub question_id: Uuid,
    pub version_id: Uuid,
    pub sequence_no: i16,
    pub question_type: QuestionType,
    pub stem: String,
    pub options: Vec<PracticeOptionDto>,
    pub knowledge_point_ids: Vec<Uuid>,
}

/// 开始练习响应。
#[derive(Debug, Clone, Serialize)]
pub struct PracticeStartData {
    pub session: PracticeSessionDto,
    pub questions: Vec<PracticeQuestionDto>,
}

/// 提交作答响应。
#[derive(Debug, Clone, Serialize)]
pub struct SubmitAnswerResultDto {
    pub question_id: Uuid,
    pub is_correct: Option<bool>,
    pub score: Option<f64>,
    pub max_score: Option<f64>,
    pub graded_by: Option<PracticeGradedBy>,
    pub requires_self_grading: bool,
    pub correct_answer: serde_json::Value,
    pub analysis: Option<String>,
    pub answered_count: i32,
    pub correct_count: i32,
    pub session_status: PracticeSessionStatus,
}

/// 主观题自评评分请求（0–1）。
#[derive(Debug, Clone, Deserialize)]
pub struct GradeAnswerRequest {
    pub score: f64,
}

/// 自评结果。
#[derive(Debug, Clone, Serialize)]
pub struct GradeAnswerResultDto {
    pub question_id: Uuid,
    pub score: f64,
    pub max_score: f64,
    pub graded_by: PracticeGradedBy,
}

/// 逐题结果。
#[derive(Debug, Clone, Serialize)]
pub struct PracticeAnswerDetailDto {
    pub question_id: Uuid,
    pub version_id: Uuid,
    pub sequence_no: i16,
    pub question_type: QuestionType,
    pub stem: String,
    pub options: Vec<PracticeOptionDto>,
    pub knowledge_point_ids: Vec<Uuid>,
    pub user_answer: serde_json::Value,
    /// 只有已作答的题才下发正确答案，避免练习中提前看到答案
    pub correct_answer: serde_json::Value,
    pub is_correct: Option<bool>,
    pub score: Option<f64>,
    pub max_score: Option<f64>,
    pub graded_by: Option<PracticeGradedBy>,
    pub analysis: Option<String>,
    pub answered_at: Option<DateTime<Utc>>,
    pub duration_seconds: Option<i32>,
}

/// 结果响应。
#[derive(Debug, Clone, Serialize)]
pub struct PracticeResultData {
    pub session: PracticeSessionDto,
    pub answers: Vec<PracticeAnswerDetailDto>,
}

/// 练习历史列表。
#[derive(Debug, Clone, Serialize)]
pub struct PracticeSessionListData {
    pub items: Vec<PracticeSessionDto>,
    pub total: i64,
}

// ==================== 请求 ====================

/// 开始练习请求。
#[derive(Debug, Clone, Deserialize)]
pub struct StartPracticeRequest {
    pub mode: String,
    pub content_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub question_ids: Option<Vec<Uuid>>,
    pub question_count: Option<i64>,
    pub question_set_id: Option<Uuid>,
    pub time_limit_seconds: Option<i32>,
    pub learning_session_id: Option<Uuid>,
}

/// 提交作答请求。
#[derive(Debug, Clone, Deserialize)]
pub struct SubmitAnswerRequest {
    pub question_id: Uuid,
    pub answer: serde_json::Value,
    pub duration_seconds: Option<i32>,
}

/// 练习历史查询。
#[derive(Debug, Clone, Deserialize)]
pub struct PracticeSessionQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub status: Option<String>,
    pub mode: Option<String>,
    pub project_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
}
