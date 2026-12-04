use axum::Router;
use axum::routing::{get, patch, post};

use crate::app_state::AppState;
use crate::modules::{project as pj, task as tk};

/// 项目本体与生命周期端点（挂载于 `/api/v1/projects`）
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(pj::list).post(pj::create))
        .route("/task-summaries", post(tk::summaries))
        .route(
            "/{project_id}",
            get(pj::detail).patch(pj::update).delete(pj::delete),
        )
        .route(
            "/{project_id}/outcomes",
            get(pj::list_outcomes).post(pj::create_outcome),
        )
        .route(
            "/{project_id}/outcomes/{outcome_id}",
            patch(pj::update_outcome).delete(pj::delete_outcome),
        )
        .route(
            "/{project_id}/setup-progress",
            get(pj::get_setup_progress).put(pj::upsert_setup_progress),
        )
        .route("/{project_id}/activate", post(pj::activate))
        .route("/{project_id}/pause", post(pj::pause))
        .route("/{project_id}/resume", post(pj::resume))
        .route("/{project_id}/complete", post(pj::complete))
        .route("/{project_id}/reopen", post(pj::reopen))
        .route("/{project_id}/archive", post(pj::archive))
        .route("/{project_id}/extend-deadline", post(pj::extend_deadline))
        .route("/{project_id}/purge", post(pj::purge))
        .route(
            "/{project_id}/priority-overrides",
            get(pj::list_priority_overrides).post(pj::create_priority_override),
        )
        .route(
            "/{project_id}/priority-overrides/{override_id}",
            patch(pj::update_priority_override),
        )
        .route(
            "/{project_id}/priority-overrides/{override_id}/cancel",
            post(pj::cancel_priority_override),
        )
        .route(
            "/{project_id}/commitment-rules",
            get(pj::list_commitment_rules).post(pj::create_commitment_rule),
        )
        .route(
            "/{project_id}/commitment-rules/{rule_id}",
            patch(pj::update_commitment_rule).delete(pj::delete_commitment_rule),
        )
        .route(
            "/{project_id}/commitment-status",
            get(pj::commitment_status),
        )
        .route("/{project_id}/events", get(pj::list_project_events))
}
