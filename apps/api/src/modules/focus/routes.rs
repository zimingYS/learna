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

use super::model::{
    CompleteFocusRequest, CompleteFocusResponse, CurrentFocusResponse, FocusSession,
    StartFocusRequest,
};
use super::service;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/focus-sessions/current", get(current_focus))
        .route("/focus-sessions", post(start_focus))
        .route(
            "/focus-sessions/{focus_session_id}/pause",
            post(pause_focus),
        )
        .route(
            "/focus-sessions/{focus_session_id}/resume",
            post(resume_focus),
        )
        .route(
            "/focus-sessions/{focus_session_id}/complete",
            post(complete_focus),
        )
        .route(
            "/focus-sessions/{focus_session_id}",
            axum::routing::delete(cancel_focus),
        )
}

async fn current_focus(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<CurrentFocusResponse>, ApiError> {
    let response = service::get_current(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn start_focus(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<StartFocusRequest>,
) -> Result<(StatusCode, Json<FocusSession>), ApiError> {
    let session = service::start_focus(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(session)))
}

async fn complete_focus(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(session_id): Path<String>,
    ApiJson(request): ApiJson<CompleteFocusRequest>,
) -> Result<Json<CompleteFocusResponse>, ApiError> {
    let session_id = parse_uuid(&session_id, "focusSessionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let response = service::complete_focus(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        session_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn pause_focus(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(session_id): Path<String>,
) -> Result<Json<FocusSession>, ApiError> {
    let session_id = parse_uuid(&session_id, "focusSessionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let session = service::pause_focus(state.pool(), current_user.user.id, session_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(session))
}

async fn resume_focus(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(session_id): Path<String>,
) -> Result<Json<FocusSession>, ApiError> {
    let session_id = parse_uuid(&session_id, "focusSessionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let session = service::resume_focus(state.pool(), current_user.user.id, session_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(session))
}

async fn cancel_focus(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(session_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let session_id = parse_uuid(&session_id, "focusSessionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::cancel_focus(state.pool(), current_user.user.id, session_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}
