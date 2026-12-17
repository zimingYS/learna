use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;

use super::model::{AvailabilityResponse, UpdateAvailabilityRequest};
use super::service;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/account/availability",
        get(get_availability)
            .put(update_availability)
            .delete(delete_availability),
    )
}

async fn get_availability(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<AvailabilityResponse>, ApiError> {
    let response = service::get_availability(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn update_availability(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<UpdateAvailabilityRequest>,
) -> Result<Json<AvailabilityResponse>, ApiError> {
    let response = service::update_availability(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn delete_availability(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<StatusCode, ApiError> {
    service::delete_availability(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}
