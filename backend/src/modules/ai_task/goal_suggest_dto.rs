//! 阶段目标 AI 建议 DTO。

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::ai_task::dto::ProjectDigest;

#[derive(Debug, Deserialize)]
pub struct GoalSuggestionRequest {
    pub project_id: Uuid,
    pub stage_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct PythonGoalRequest {
    pub project_name: String,
    pub stage_name: String,
    pub stage_description: Option<String>,
    pub existing_goal_titles: Vec<String>,
    pub project_context: Option<ProjectDigest>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonGoalDraft {
    pub title: String,
    pub description: Option<String>,
    pub expected_result: Option<String>,
    #[serde(default)]
    pub completion_criteria: Vec<String>,
    pub rationale: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonGoalSuggestion {
    pub goals: Vec<PythonGoalDraft>,
    pub model: String,
    #[serde(default)]
    pub prompt_tokens: Option<i64>,
    #[serde(default)]
    pub completion_tokens: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct GoalDraftItem {
    pub title: String,
    pub description: Option<String>,
    pub expected_result: Option<String>,
    pub completion_criteria: Vec<String>,
    pub rationale: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GoalSuggestionData {
    pub goals: Vec<GoalDraftItem>,
    pub model: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}
