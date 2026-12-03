//! M13 待办路由。

use axum::Router;
use axum::routing::{get, patch};

use crate::app_state::AppState;
use crate::modules::todo::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route("/{todo_id}", patch(handler::update).delete(handler::delete))
}
