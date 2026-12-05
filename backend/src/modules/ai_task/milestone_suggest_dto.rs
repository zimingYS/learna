//! 阶段里程碑 AI 建议 DTO。

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::ai_task::dto::ProjectDigest;

#[derive(Debug, Deserialize)]
pub struct MilestoneSuggestionRequest {
    pub project_id: Uuid,
    pub stage_id: Uuid,
    pub goal_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct PythonMilestoneRequest {
    pub project_name: String,
    pub stage_name: String,
    pub stage_description: Option<String>,
    pub goal_title: Option<String>,
    pub goal_description: Option<String>,
    pub existing_milestone_titles: Vec<String>,
    pub project_context: Option<ProjectDigest>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonMilestoneDraft {
    pub title: String,
    pub description: Option<String>,
    pub rationale: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonMilestoneSuggestion {
    pub milestones: Vec<PythonMilestoneDraft>,
    pub model: String,
    #[serde(default)]
    pub prompt_tokens: Option<i64>,
    #[serde(default)]
    pub completion_tokens: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct MilestoneDraftItem {
    pub title: String,
    pub description: Option<String>,
    pub rationale: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MilestoneSuggestionData {
    pub milestones: Vec<MilestoneDraftItem>,
    pub model: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}
