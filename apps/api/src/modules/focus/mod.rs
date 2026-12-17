//! Focus sessions (timer / pomodoro) linked to tasks and learning records.
//!
//! Tables: `focus_sessions`.

mod model;
mod repo;
pub mod routes;
mod service;

pub use model::{CompleteFocusResponse, CurrentFocusResponse, FocusSession};
