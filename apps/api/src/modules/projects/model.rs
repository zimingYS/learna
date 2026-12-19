use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Public project representation.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub outcome: String,
    pub current_level: String,
    pub weekly_minutes: Option<i32>,
    pub status: String,
    pub ai_excluded: bool,
    pub project_type: String,
    pub parent_project_id: Option<Uuid>,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub priority: Option<i16>,
    pub is_required: bool,
    pub weight: f64,
    pub template_id: Option<Uuid>,
    pub template_version: Option<i32>,
    pub effective_priority: i16,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectList {
    pub items: Vec<Project>,
}

/// Goal progress flattened for cross-project statistics.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalOverview {
    pub project_id: Uuid,
    pub project_name: String,
    pub goal_id: Uuid,
    pub title: String,
    pub progress: GoalProgress,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRef {
    pub id: Uuid,
    pub name: String,
}

/// Progress value shared by goals, stages and project roll-ups.
///
/// `percent` is `None` when no required item can be computed. `computable_count`
/// and `total_count` expose how many required items contributed so the UI can
/// render "x / y 可计算" instead of showing unknown as zero.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalProgress {
    pub percent: Option<i32>,
    pub computable_count: i64,
    pub total_count: i64,
    pub done: Option<i64>,
    pub total: Option<i64>,
    pub achieved: bool,
    pub pending_confirmation: bool,
    pub ai_estimated: bool,
}

impl GoalProgress {
    pub fn unknown() -> Self {
        Self {
            percent: None,
            computable_count: 0,
            total_count: 1,
            done: None,
            total: None,
            achieved: false,
            pending_confirmation: false,
            ai_estimated: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalKnowledgePoint {
    pub knowledge_point_id: Uuid,
    pub name: String,
    pub target_level: i16,
    pub weight: f64,
    pub current_score: Option<f64>,
    pub current_level: String,
    pub needs_review: bool,
    pub achieved: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Goal {
    pub id: Uuid,
    pub project_id: Uuid,
    pub stage_id: Option<Uuid>,
    pub parent_goal_id: Option<Uuid>,
    pub title: String,
    pub description: String,
    pub criterion_type: String,
    pub priority: Option<i16>,
    pub is_required: bool,
    pub weight: f64,
    pub due_date: Option<NaiveDate>,
    pub target_value: Option<f64>,
    pub current_value: Option<f64>,
    pub unit: Option<String>,
    pub completed_at: Option<DateTime<Utc>>,
    pub completion_snapshot: Option<Value>,
    pub effective_priority: i16,
    pub progress: GoalProgress,
    pub checklist_items: Vec<GoalChecklistItem>,
    pub exam_attempts: Vec<GoalExamAttempt>,
    pub checkpoints: Vec<GoalCheckpoint>,
    pub knowledge_points: Vec<GoalKnowledgePoint>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stage {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: String,
    pub position: i32,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub priority: Option<i16>,
    pub is_required: bool,
    pub weight: f64,
    pub effective_priority: i16,
    pub progress: GoalProgress,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: Uuid,
    pub project_id: Uuid,
    pub goal_id: Option<Uuid>,
    pub title: String,
    pub notes: String,
    pub resume_point: String,
    pub completed_at: Option<DateTime<Utc>>,
    pub priority: Option<i16>,
    pub estimated_minutes: Option<i32>,
    pub buffer_minutes: i32,
    pub is_required: bool,
    pub weight: f64,
    pub split_at: Option<DateTime<Utc>>,
    pub split_from_task_id: Option<Uuid>,
    pub effective_priority: i16,
    pub actual_minutes: i64,
    pub depends_on_task_ids: Vec<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalChecklistItem {
    pub id: Uuid,
    pub goal_id: Uuid,
    pub title: String,
    pub is_required: bool,
    pub weight: f64,
    pub done: bool,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalCheckpoint {
    pub id: Uuid,
    pub goal_id: Uuid,
    pub title: String,
    pub due_date: Option<NaiveDate>,
    pub note: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalExamAttempt {
    pub id: Uuid,
    pub goal_id: Uuid,
    pub title: String,
    pub score_percent: Option<f64>,
    pub passed: bool,
    pub taken_on: NaiveDate,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDetail {
    pub project: Project,
    pub stages: Vec<Stage>,
    pub goals: Vec<Goal>,
    pub tasks: Vec<Task>,
    pub subprojects: Vec<Project>,
    pub project_progress: GoalProgress,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalCompletionResult {
    pub goal: Goal,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitTaskResponse {
    pub original: Task,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub outcome: Option<String>,
    pub current_level: Option<String>,
    pub weekly_minutes: Option<i32>,
    pub project_type: Option<String>,
    pub parent_project_id: Option<Uuid>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub priority: Option<i16>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub outcome: Option<String>,
    pub current_level: Option<String>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub weekly_minutes: Option<Option<i32>>,
    pub status: Option<String>,
    pub ai_excluded: Option<bool>,
    pub project_type: Option<String>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub parent_project_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub start_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub due_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub priority: Option<Option<i16>>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateStageRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub position: Option<i32>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub priority: Option<i16>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStageRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub position: Option<i32>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub start_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub due_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub priority: Option<Option<i16>>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecklistItemInput {
    pub title: Option<String>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateGoalRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub criterion_type: Option<String>,
    pub parent_goal_id: Option<Uuid>,
    pub stage_id: Option<Uuid>,
    pub priority: Option<i16>,
    pub due_date: Option<String>,
    pub target_value: Option<f64>,
    pub current_value: Option<f64>,
    pub unit: Option<String>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
    pub checklist_items: Option<Vec<ChecklistItemInput>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGoalRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub criterion_type: Option<String>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub parent_goal_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub stage_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub priority: Option<Option<i16>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub due_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub target_value: Option<Option<f64>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub current_value: Option<Option<f64>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub unit: Option<Option<String>>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateChecklistItemRequest {
    pub title: Option<String>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateChecklistItemRequest {
    pub title: Option<String>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
    pub done: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateExamAttemptRequest {
    pub title: Option<String>,
    pub score_percent: Option<f64>,
    pub passed: Option<bool>,
    pub taken_on: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCheckpointRequest {
    pub title: Option<String>,
    pub due_date: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckpointRequest {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub due_date: Option<Option<String>>,
    pub note: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskRequest {
    pub title: Option<String>,
    pub notes: Option<String>,
    pub goal_id: Option<Uuid>,
    pub priority: Option<i16>,
    pub estimated_minutes: Option<i32>,
    pub buffer_minutes: Option<i32>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
    pub depends_on_task_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub notes: Option<String>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub goal_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub priority: Option<Option<i16>>,
    #[serde(default, deserialize_with = "crate::shared::serde_util::double_option")]
    pub estimated_minutes: Option<Option<i32>>,
    pub buffer_minutes: Option<i32>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
    pub depends_on_task_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitTaskPart {
    pub title: Option<String>,
    pub notes: Option<String>,
    pub priority: Option<i16>,
    pub estimated_minutes: Option<i32>,
    pub buffer_minutes: Option<i32>,
    pub is_required: Option<bool>,
    pub weight: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitTaskRequest {
    pub tasks: Option<Vec<SplitTaskPart>>,
}

// Project template API models are defined in `templates.rs`.
