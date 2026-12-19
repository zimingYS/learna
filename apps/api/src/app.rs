use std::sync::Arc;

use axum::{Json, Router, routing::get};
use serde::Serialize;
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

use crate::config::AppConfig;
use crate::infra::telemetry::attach_request_id;
use crate::modules::{
    accounts, ai, attachments, automation, availability, focus, kb, mastery, planning, practice,
    privacy, projects, qa, records, reports, search, sharing, stats, tags, templates,
};

/// Shared application state passed to route handlers.
#[derive(Clone)]
pub struct AppState {
    pool: PgPool,
    config: Arc<AppConfig>,
}

impl AppState {
    pub fn new(pool: PgPool, config: Arc<AppConfig>) -> Self {
        Self { pool, config }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }
}

/// Build the full V0.1 HTTP application.
///
/// Modules contribute public and protected routers. The protected router is
/// wrapped by the accounts auth/CSRF middleware before it is nested under
/// `/api/v1`.
pub fn build_app(state: AppState) -> Router {
    let public_api = accounts::routes::public_router();
    let protected_api = Router::new()
        .merge(accounts::routes::protected_router())
        .merge(privacy::routes::router())
        .merge(automation::routes::router())
        .merge(reports::routes::router())
        .merge(availability::routes::router())
        .merge(attachments::routes::router())
        .merge(projects::routes::router())
        .merge(mastery::routes::router())
        .merge(practice::routes::router())
        .merge(templates::routes::router())
        .merge(planning::routes::router())
        .merge(qa::routes::router())
        .merge(focus::routes::router())
        .merge(records::routes::router())
        .merge(stats::routes::router())
        .merge(tags::routes::router())
        .merge(search::routes::router())
        .merge(sharing::routes::router())
        .merge(kb::routes::router())
        .merge(ai::routes::router())
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            accounts::middleware::require_auth,
        ));
    let api = Router::new().merge(public_api).merge(protected_api);

    Router::new()
        .nest("/api/v1", api)
        .route("/healthz", get(healthz))
        .layer(axum::middleware::from_fn(attach_request_id))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

async fn healthz() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}
