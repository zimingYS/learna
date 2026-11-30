//! 实践成果域路由。

use axum::Router;
use axum::routing::get;

use crate::app_state::AppState;
use crate::modules::artifact::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route(
            "/{id}",
            get(handler::fetch)
                .patch(handler::update)
                .delete(handler::delete),
        )
        .route(
            "/{id}/contents",
            get(handler::list_contents).put(handler::replace_contents),
        )
}
