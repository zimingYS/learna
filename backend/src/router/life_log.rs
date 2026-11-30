//! 生活记录路由：记录与授权分开挂载，核心路由不依赖本模块。

use axum::Router;
use axum::routing::{get, post, put};

use crate::app_state::AppState;
use crate::modules::life_log::handler;

pub fn records_router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list_records).post(handler::create_record))
        .route("/import", post(handler::import_records))
        .route(
            "/{id}",
            get(handler::fetch_record)
                .patch(handler::update_record)
                .delete(handler::delete_record),
        )
}

pub fn consents_router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list_consents))
        .route("/{category}", put(handler::upsert_consent))
}
