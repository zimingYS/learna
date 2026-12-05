//! 报表域路由：只读 GET，无写路径。

use axum::Router;
use axum::routing::get;

use crate::app_state::AppState;
use crate::modules::report::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dashboard", get(handler::dashboard))
        .route("/projects/{project_id}", get(handler::project_analysis))
        .route(
            "/projects/{project_id}/plans",
            get(handler::project_plan_analysis),
        )
        .route("/contents", get(handler::content_analysis))
        .route("/reviews", get(handler::review_load))
        .route("/plans", get(handler::plan_analysis))
        .route("/life", get(handler::life_analysis))
}
