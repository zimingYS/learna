//! Daily plan (Todo) domain.
//!
//! Planning owns `plan_items`, calls the project module for task/project
//! summaries, and completes tasks through the project module's transaction
//! helper.

mod model;
mod repo;
pub mod routes;
mod service;

pub use model::{CreatePlanItemRequest, PlanCapacity, PlanItem, PlanResponse, SetQaModeRequest};
pub use service::{
    cancel_plan_item, complete_planned_for_task_tx, create_plan_item, date_in_vacation, get_plan,
    set_qa_mode, task_dependencies_met,
};
