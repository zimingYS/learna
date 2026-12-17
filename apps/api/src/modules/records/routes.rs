use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{Archive, CreateRecordRequest, Record, UpdateRecordRequest};
use super::service;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/records", post(create_record))
        .route("/records/{record_id}", get(get_record).put(update_record))
        .route("/archives/{date}", get(get_archive))
}

async fn create_record(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateRecordRequest>,
) -> Result<(StatusCode, Json<Record>), ApiError> {
    let record = service::create_record(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;

    Ok((StatusCode::CREATED, Json(record)))
}

async fn get_record(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(record_id): Path<String>,
) -> Result<Json<Record>, ApiError> {
    let record_id = parse_uuid(&record_id, "recordId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let record = service::get_record(state.pool(), current_user.user.id, record_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(record))
}

async fn update_record(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(record_id): Path<String>,
    ApiJson(request): ApiJson<UpdateRecordRequest>,
) -> Result<Json<Record>, ApiError> {
    let record_id = parse_uuid(&record_id, "recordId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let record = service::update_record(state.pool(), current_user.user.id, record_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(record))
}

async fn get_archive(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(date): Path<String>,
) -> Result<Json<Archive>, ApiError> {
    let archive = service::get_archive(state.pool(), current_user.user.id, &date)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(archive))
}
