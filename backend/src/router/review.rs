//! 复习域路由。

use axum::Router;
use axum::routing::{get, post};

use crate::app_state::AppState;
use crate::modules::review::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route("/{id}", get(handler::fetch))
        .route(
            "/{id}/records",
            get(handler::list_records).post(handler::submit),
        )
        .route("/{id}/pause", post(handler::pause))
        .route("/{id}/resume", post(handler::resume))
        .route("/{id}/archive", post(handler::archive))
        .route("/{id}/reschedule", post(handler::reschedule))
        .route("/{id}/accept-proposal", post(handler::accept_proposal))
        .route(
            "/{id}/reschedule-history",
            get(handler::list_reschedule_history),
        )
}

/// 策略路由（独立挂载在 /review-policies）。
pub fn policy_router() -> Router<AppState> {
    Router::new().route("/", get(handler::list_policies).put(handler::upsert_policy))
}

/// 共享路由（独立挂载在 /review-shares）。
pub fn share_router() -> Router<AppState> {
    Router::new().route("/", get(handler::list_shares).post(handler::share))
}
