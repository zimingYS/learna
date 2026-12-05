//! 项目优先级 AI 建议 DTO。

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::ai_task::dto::ProjectDigest;

#[derive(Debug, Deserialize)]
pub struct PrioritySuggestionRequest {
    pub project_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct PythonPriorityRequest {
    pub project_name: String,
    pub project_description: Option<String>,
    pub deadline_type: String,
    pub deadline_at: Option<String>,
    pub project_context: Option<ProjectDigest>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonPrioritySuggestion {
    pub suggested_level: i32,
    pub rationale: String,
    pub confidence: String,
    pub model: String,
    #[serde(default)]
    pub prompt_tokens: Option<i64>,
    #[serde(default)]
    pub completion_tokens: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct PrioritySuggestionData {
    pub suggested_level: i32,
    pub rationale: String,
    pub confidence: String,
    pub model: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}
