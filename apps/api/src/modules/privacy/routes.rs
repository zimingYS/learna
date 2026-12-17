use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router};

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    AccountAiSettings, GrantRequest, PrivacyGrant, ProjectPrivacy, UpdateAccountAiSettingsRequest,
    UpdateProjectPrivacyRequest,
};
use super::service;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/account/ai-settings", get(get_account).put(update_account))
        .route(
            "/projects/{project_id}/privacy",
            get(get_project_privacy).put(update_project_privacy),
        )
        .route(
            "/projects/{project_id}/privacy/grants",
            post(grant_project_privacy),
        )
        .route(
            "/projects/{project_id}/privacy/grants/{grant_id}",
            delete(revoke_project_privacy),
        )
}

async fn get_account(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<AccountAiSettings>, ApiError> {
    let result = service::get_account_ai_settings(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn update_account(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<UpdateAccountAiSettingsRequest>,
) -> Result<Json<AccountAiSettings>, ApiError> {
    let result = service::update_account_ai_settings(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn get_project_privacy(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<ProjectPrivacy>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::get_project_privacy(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn update_project_privacy(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<UpdateProjectPrivacyRequest>,
) -> Result<Json<ProjectPrivacy>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::set_project_privacy(
        state.pool(),
        current_user.user.id,
        project_id,
        request.level.as_deref(),
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn grant_project_privacy(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<GrantRequest>,
) -> Result<(StatusCode, Json<PrivacyGrant>), ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::grant_project_privacy(
        state.pool(),
        current_user.user.id,
        project_id,
        request.purpose.as_deref(),
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn revoke_project_privacy(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, grant_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let grant_id = parse_uuid(&grant_id, "grantId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::revoke_project_privacy(state.pool(), current_user.user.id, project_id, grant_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}
