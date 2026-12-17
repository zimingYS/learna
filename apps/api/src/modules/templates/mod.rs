//! Reusable learning-project templates.
//!
//! Built-in templates and user templates share the same snapshot schema.
//! Materializing a template creates a new project; existing projects are never
//! rewritten when a template changes.

mod model;
mod repo;
pub mod routes;
mod service;
mod validation;

pub use model::{
    TemplateChecklistItem, TemplateDetail, TemplateGoal, TemplateList, TemplateSnapshot,
    TemplateStage, TemplateSummary, TemplateTask,
};
pub(crate) use validation::validate_snapshot;
