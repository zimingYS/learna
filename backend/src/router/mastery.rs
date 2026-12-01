//! M06 掌握度评价路由。
//!
//! 七个操作：看历史、记一次自评、看单条、生成系统评价、AI 建议、确认、拒绝。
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
        .route(
            "/system-evaluations",
            post(handler::create_system_evaluation),
        )
        .route("/ai-suggestions", post(handler::create_ai_suggestion))
        .route("/{assessment_id}", get(handler::detail_assessment))
        .route(
            "/{assessment_id}/confirm",
            post(handler::confirm_assessment),
        )
        .route("/{assessment_id}/reject", post(handler::reject_assessment))
}
/// 个人总体掌握（M06 Phase 3）：列表 / 详情 / 手动重算。
pub fn overall_router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list_overall_mastery))
        .route("/{content_id}", get(handler::detail_overall_mastery))
        .route(
            "/{content_id}/evaluate",
            post(handler::evaluate_overall_mastery),
        )
}
