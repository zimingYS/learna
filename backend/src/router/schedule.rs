//! 调度域路由：每日目标与计划活动分别挂载在顶层资源下。

use axum::Router;
use axum::routing::{get, put};

use crate::app_state::AppState;
use crate::modules::schedule::handler;

pub fn goals_router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list_goals))
        .route("/{date}", put(handler::upsert_goal))
}

pub fn activities_router() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(handler::list_activities).post(handler::create_activity),
        )
        .route(
            "/{id}",
            get(handler::fetch_activity)
                .patch(handler::update_activity)
                .delete(handler::delete_activity),
        )
}
