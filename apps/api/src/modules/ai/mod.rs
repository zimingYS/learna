//! AI module: project chat, context assembly, P0 filtering, SSE, and parsing.
//!
//! Tables: `ai_chat_sessions`, `ai_chat_messages`. Implemented in PoC stage P4.

mod actions;
pub use actions::run_due_preauthorizations;
mod context;
mod evaluation;
mod model;
mod p0;
mod parse;
mod provider;
mod repo;
pub mod routes;
mod service;
mod sse;
mod template_draft;

pub use model::{
    ChatMessage, ChatRequest, ChatSession, ChatSessionDetail, ChatSessionList, Citation,
    ParseCandidate, ParseEntry, ParseRecordRequest, ParseRecordResponse,
};
pub use service::{ReportAnalysis, generate_report_analysis};
