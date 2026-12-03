//! 练习域路由。

use axum::Router;
use axum::routing::{get, post};

use crate::app_state::AppState;
use crate::modules::practice::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list).post(handler::start))
        .route("/{id}", get(handler::fetch))
        .route("/{id}/answers", post(handler::submit_answer))
        .route(
            "/{id}/answers/{question_id}/grade",
            post(handler::grade_answer),
        )
        .route("/{id}/submit", post(handler::submit))
        .route("/{id}/abandon", post(handler::abandon))
}
