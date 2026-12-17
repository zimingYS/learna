//! Template snapshots and HTTP contracts for user learning templates.
//!
//! A snapshot stores only the repeatable structure of a learning project:
//! stages, goals with their static criterion configuration, and tasks with
//! relative dates. It never contains records, archives, evidence, scores,
//! progress, focus sessions or knowledge-base content.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

fn default_schema_version() -> i32 {
    1
}

fn default_true() -> bool {
    true
}

fn default_weight() -> f64 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateSnapshot {
    #[serde(default = "default_schema_version")]
    pub schema_version: i32,
    #[serde(default)]
    pub stages: Vec<TemplateStage>,
    #[serde(default)]
    pub goals: Vec<TemplateGoal>,
    #[serde(default)]
    pub tasks: Vec<TemplateTask>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateStage {
    #[serde(rename = "ref")]
    pub reference: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub priority: Option<i16>,
    #[serde(default)]
    pub start_offset_days: Option<i32>,
    #[serde(default)]
    pub due_offset_days: Option<i32>,
    #[serde(default = "default_true")]
    pub is_required: bool,
    #[serde(default = "default_weight")]
    pub weight: f64,
    #[serde(default)]
    pub position: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateGoal {
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(default)]
    pub stage_ref: Option<String>,
    #[serde(default)]
    pub parent_ref: Option<String>,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub criterion_type: String,
    #[serde(default)]
    pub priority: Option<i16>,
    #[serde(default)]
    pub due_offset_days: Option<i32>,
    #[serde(default = "default_true")]
    pub is_required: bool,
    #[serde(default = "default_weight")]
    pub weight: f64,
    #[serde(default)]
    pub target_value: Option<f64>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub checklist_items: Vec<TemplateChecklistItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateChecklistItem {
    pub title: String,
    #[serde(default = "default_true")]
    pub is_required: bool,
    #[serde(default = "default_weight")]
    pub weight: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateTask {
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(default)]
    pub goal_ref: Option<String>,
    pub title: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub priority: Option<i16>,
    #[serde(default)]
    pub estimated_minutes: Option<i32>,
    #[serde(default)]
    pub buffer_minutes: i32,
    #[serde(default = "default_true")]
    pub is_required: bool,
    #[serde(default = "default_weight")]
    pub weight: f64,
    #[serde(default)]
    pub depends_on_refs: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateSummary {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub project_type: String,
    pub is_builtin: bool,
    pub current_version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateList {
    pub items: Vec<TemplateSummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateVersionSummary {
    pub version: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateDetail {
    #[serde(flatten)]
    pub summary: TemplateSummary,
    pub snapshot: TemplateSnapshot,
    pub versions: Vec<TemplateVersionSummary>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTemplateRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub project_type: Option<String>,
    /// Create from an existing project snapshot. Mutually exclusive with `snapshot`.
    pub source_project_id: Option<Uuid>,
    pub snapshot: Option<TemplateSnapshot>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTemplateRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub project_type: Option<String>,
    pub snapshot: Option<TemplateSnapshot>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectFromTemplateRequest {
    pub template_id: Option<Uuid>,
    pub template_version: Option<i32>,
    pub name: Option<String>,
    pub project_type: Option<String>,
    pub description: Option<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
}
