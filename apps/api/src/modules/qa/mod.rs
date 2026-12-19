//! Pending questions, recoverable Q&A days and ability evidence.
//!
//! Tables: `learning_questions`, `learning_question_attempts`,
//! `learning_day_modes`, `ability_evidence`.

mod model;
mod repo;
pub mod routes;
mod service;

pub use model::{
    AddQuestionAttemptRequest, CreateQuestionRequest, QaOverview, Question, ResolveQuestionRequest,
    UpdateQuestionMaterialsRequest,
};
pub use service::{
    add_question_attempt, create_question, get_overview, open_question_count, qa_mode_for_date,
    reopen_question, resolve_question, set_qa_mode, update_question_materials,
};
