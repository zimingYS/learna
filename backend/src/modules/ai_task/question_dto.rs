//! M12 Phase 3：AI 生成题的对外与对内报文。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::question::dto::QuestionDetailDto;

/// 浏览器请求：按题型生成一批候选题目。
#[derive(Debug, Deserialize)]
pub struct GenerateQuestionsRequest {
    pub question_type: String,
    /// 缺省 3，范围 1–10。
    #[serde(default)]
    pub count: Option<i32>,
    #[serde(default)]
    pub difficulty: Option<i16>,
    /// 可选知识点；同时作为生成上下文，并关联到每道生成的题目。
    #[serde(default)]
    pub content_id: Option<Uuid>,
    /// 可选项目；仅用于提供上下文，不写 `practice_sessions`。
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// 用户想练的主题。
    #[serde(default)]
    pub topic: Option<String>,
    /// 用户提供的材料摘录。
    #[serde(default)]
    pub reference_text: Option<String>,
}

/// Rust → Python 请求。
#[derive(Debug, Serialize)]
pub struct PythonQuestionsRequest {
    pub question_type: String,
    pub count: i32,
    pub difficulty: Option<i16>,
    pub project_name: Option<String>,
    pub content_title: Option<String>,
    pub topic: Option<String>,
    pub reference_text: Option<String>,
}

/// Python → Rust 响应（`data` 部分）。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonQuestionBatch {
    pub questions: Vec<PythonQuestionDraft>,
    pub model: String,
    #[serde(default)]
    pub prompt_tokens: Option<i64>,
    #[serde(default)]
    pub completion_tokens: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonQuestionDraft {
    pub question_type: String,
    pub stem: String,
    pub answer_payload: serde_json::Value,
    #[serde(default)]
    pub options: Option<Vec<PythonQuestionOption>>,
    #[serde(default)]
    pub analysis: Option<String>,
    #[serde(default)]
    pub difficulty: Option<i16>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonQuestionOption {
    pub option_key: String,
    pub content: String,
    pub is_correct: bool,
}

/// 对外响应：已落库的候选题目 + 模型来源。
#[derive(Debug, Serialize)]
pub struct QuestionGenerationData {
    pub items: Vec<QuestionDetailDto>,
    pub model: String,
    pub generated_at: DateTime<Utc>,
}
