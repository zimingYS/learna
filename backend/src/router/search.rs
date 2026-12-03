//! 全局搜索路由。

use axum::Router;
use axum::routing::get;

use crate::app_state::AppState;
use crate::modules::search::handler;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(handler::search))
}
