//! 提案路由：列表 / 详情 / 接受 / 拒绝。
//!
//! 生成端点在 `/ai/plans/propose`（见 `router/ai.rs`），本路由只处理提案本身。

use axum::Router;
use axum::routing::{get, post};

use crate::app_state::AppState;
use crate::modules::plan_change::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list))
        .route("/{id}", get(handler::fetch))
        .route("/{id}/accept", post(handler::accept))
        .route("/{id}/reject", post(handler::reject))
}
