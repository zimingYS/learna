//! 阶段目标拆解为学习任务的草案 DTO。

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::modules::ai_task::dto::ProjectDigest;

#[derive(Debug, Deserialize)]
pub struct TaskBreakdownRequest {
    pub project_id: Uuid,
    pub goal_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct PythonTaskBreakdownRequest {
    pub project_name: String,
    pub goal_title: String,
    pub goal_description: Option<String>,
    pub completion_criteria: Vec<String>,
    pub existing_task_titles: Vec<String>,
    pub project_context: Option<ProjectDigest>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonTaskBreakdownResponse {
    pub tasks: Vec<PythonTaskDraft>,
    pub model: String,
    #[serde(default)]
    pub prompt_tokens: Option<i64>,
    #[serde(default)]
    pub completion_tokens: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonTaskDraft {
    pub title: String,
    pub description: Option<String>,
    pub estimated_minutes: Option<i32>,
    pub priority: Option<i32>,
    pub rationale: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TaskDraftItem {
    pub title: String,
    pub description: Option<String>,
    pub estimated_minutes: Option<i32>,
    pub priority: i32,
    pub rationale: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TaskBreakdownData {
    pub tasks: Vec<TaskDraftItem>,
    pub model: String,
    pub generated_at: chrono::DateTime<Utc>,
}

/// 目标与完成条件的上下文快照。
#[derive(Debug)]
pub struct GoalContextRow {
    pub title: String,
    pub description: Option<String>,
    pub target_definition: Option<Value>,
}
