//! 题库域路由。

use axum::Router;
use axum::routing::{get, patch, post};

use crate::app_state::AppState;
use crate::modules::question::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route(
            "/{id}",
            get(handler::fetch)
                .patch(handler::update)
                .delete(handler::archive),
        )
        .route("/{id}/versions", get(handler::list_versions))
        .route("/{id}/review", post(handler::review))
}

/// 错题本路由（独立挂载在 /wrong-questions）。
pub fn wrong_question_router() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(handler::list_wrong_questions).post(handler::create_wrong_question),
        )
        .route("/{id}", patch(handler::update_wrong_question))
}
