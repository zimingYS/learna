//! Project, goal and task domain.
//!
//! This module owns `projects`, `goals` and `tasks`. Other modules read and
//! update tasks through the public functions exported here instead of writing
//! these tables directly.

mod model;
mod progress;
mod repo;
pub mod routes;
mod service;
mod validation;

pub use model::{
    Goal, GoalChecklistItem, GoalCheckpoint, GoalCompletionResult, GoalExamAttempt,
    GoalKnowledgePoint, GoalOverview, GoalProgress, Project, ProjectDetail, ProjectList,
    ProjectRef, SplitTaskResponse, Stage, Task,
};
pub use service::{
    complete_goal, complete_task_in_tx, ensure_project_writable, fetch_project_ref, fetch_task,
    get_project_detail, list_goal_overviews, list_projects, reopen_goal, set_task_resume_point_tx,
};

// Narrow transaction helpers for modules that must materialize a project
// structure atomically (for example, templates).
pub(crate) use repo::{
    insert_checklist_item_tx, insert_dependency_tx, insert_goal_tx, insert_project_tx,
    insert_stage_tx, insert_task_tx,
};
