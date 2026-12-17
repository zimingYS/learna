use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Extension, Json, Router};

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::parse::parse_uuid;

use super::model::{OverviewStats, ProjectStats};
use super::service;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/stats/overview", get(get_overview))
        .route("/projects/{project_id}/stats", get(get_project_stats))
}

async fn get_overview(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<OverviewStats>, ApiError> {
    let stats = service::overview(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(stats))
}

async fn get_project_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<ProjectStats>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let stats = service::project_stats(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        project_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(stats))
}
