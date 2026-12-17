//! Project, goal and task domain.
//!
//! This module owns `projects`, `goals` and `tasks`. Other modules read and
//! update tasks through the public functions exported here instead of writing
//! these tables directly.

mod model;
mod repo;
pub mod routes;
mod service;

pub use model::{Goal, GoalProgress, Project, ProjectDetail, ProjectRef, Task};
pub use service::{
    complete_task_in_tx, fetch_project_ref, fetch_task, get_project_detail, list_projects,
};
