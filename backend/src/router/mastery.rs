//! M06 掌握度评价路由。
//!
//! 只有四个操作：看历史、记一次自评、看单条、确认系统评价。
//! 不提供 `PATCH` / `DELETE`——评价是历史事实，改了就不叫历史（ERD §5.4「只追加」）。

use axum::Router;
use axum::routing::{get, post};

use crate::app_state::AppState;
use crate::modules::mastery::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(handler::list_assessments).post(handler::create_assessment),
        )
        .route("/{assessment_id}", get(handler::detail_assessment))
        .route(
            "/{assessment_id}/confirm",
            post(handler::confirm_assessment),
        )
}
