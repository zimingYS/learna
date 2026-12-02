//! M12 AI 分析路由。

use axum::Router;
use axum::routing::{get, post};

use crate::app_state::AppState;
use crate::modules::ai_task::handler;
use crate::modules::plan_change::handler as proposal_handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/status", get(handler::status))
        .route("/analysis", post(handler::analyze))
        .route("/roadmaps/generate", post(handler::generate_roadmap))
        .route("/questions/generate", post(handler::generate_questions))
        .route("/plans/propose", post(proposal_handler::propose))
}
