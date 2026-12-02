//! 用户自身资料与账号数据权利（M01）。

use axum::Router;
use axum::routing::{get, post};

use crate::app_state::AppState;
use crate::modules::user::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/me",
            get(handler::get_me)
                .patch(handler::update_me)
                .delete(handler::delete_me),
        )
        .route("/me/password", post(handler::change_password))
        .route("/me/export", get(handler::export))
}
