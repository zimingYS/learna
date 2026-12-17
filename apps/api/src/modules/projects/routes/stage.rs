use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Extension, Json, Router};

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;

use super::super::model::{CreateStageRequest, Stage, UpdateStageRequest};
use super::super::service;
use super::parse_path_id;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{project_id}/stages", post(create_stage))
        .route("/stages/{stage_id}", axum::routing::patch(update_stage))
}

async fn create_stage(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<CreateStageRequest>,
) -> Result<(StatusCode, Json<Stage>), ApiError> {
    let project_id = parse_path_id(&project_id, "projectId", &request_id)?;
    let stage = service::create_stage(state.pool(), current_user.user.id, project_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(stage)))
}

async fn update_stage(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(stage_id): Path<String>,
    ApiJson(request): ApiJson<UpdateStageRequest>,
) -> Result<Json<Stage>, ApiError> {
    let stage_id = parse_path_id(&stage_id, "stageId", &request_id)?;
    let stage = service::update_stage(state.pool(), current_user.user.id, stage_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(stage))
}
