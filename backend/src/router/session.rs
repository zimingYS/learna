//! M05 学习活动与证据路由。
//!
//! 学习活动是顶层资源（一次活动可关联多个项目），证据同样独立：`session_id` 可空，
//! 可空的父资源不该出现在路径里（ADR-010 §4）。

use axum::Router;
use axum::routing::{get, post, put};

use crate::app_state::AppState;
use crate::modules::evidence::handler as evidence_handler;
use crate::modules::learning_session::{handler, timer_handler};

/// `/learning-sessions`：主资源 + 三个整体替换子资源（不提供关联的 `GET`，详情已内联）
pub fn sessions_router() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(handler::list_sessions).post(handler::create_session),
        )
        .route("/stats", get(handler::stats_sessions))
        .route(
            "/{session_id}",
            get(handler::detail_session)
                .patch(handler::update_session)
                .delete(handler::delete_session),
        )
        .route("/{session_id}/contents", put(handler::set_session_contents))
        .route("/{session_id}/projects", put(handler::set_session_projects))
        .route("/{session_id}/tasks", put(handler::set_session_tasks))
}

/// `/learning-session-timer`：当前用户的唯一活动计时会话。
pub fn timer_router() -> Router<AppState> {
    Router::new()
        .route("/", get(timer_handler::current_timer))
        .route("/start", post(timer_handler::start_timer))
        .route("/{timer_id}/pause", post(timer_handler::pause_timer))
        .route("/{timer_id}/resume", post(timer_handler::resume_timer))
        .route("/{timer_id}/finish", post(timer_handler::finish_timer))
        .route(
            "/{timer_id}",
            axum::routing::delete(timer_handler::cancel_timer),
        )
}

/// `/evidence`：学习证据（无 `PATCH`：证据是快照）
pub fn evidence_router() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(evidence_handler::list_evidence).post(evidence_handler::create_evidence),
        )
        .route("/upload", post(evidence_handler::upload_evidence))
        .route(
            "/{evidence_id}",
            get(evidence_handler::detail_evidence).delete(evidence_handler::delete_evidence),
        )
        .route(
            "/{evidence_id}/download",
            get(evidence_handler::download_evidence),
        )
}
