use axum::extract::{Extension, State};
use axum::http::{StatusCode, header::SET_COOKIE};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::Utc;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::shared::clock::current_learning_date;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;

use super::cookies::{clear_session_cookie_header, session_cookie_header};
use super::model::{
    AccountResponse, CurrentUser, LoginRequest, RegisterRequest, SessionResponse,
    UpdateAccountRequest,
};
use super::service;

/// Routes that do not require an existing session or a CSRF token.
pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
}

/// Routes protected by the accounts auth/CSRF middleware.
pub fn protected_router() -> Router<AppState> {
    Router::new()
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
        .route("/account", patch(update_account))
}

async fn register(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<RegisterRequest>,
) -> Result<Response, ApiError> {
    let issued = service::register(state.pool(), payload)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let session_token = issued.session_token.clone();
    let body = SessionResponse::from(issued);

    let mut response = (StatusCode::CREATED, Json(body)).into_response();
    response.headers_mut().insert(
        SET_COOKIE,
        session_cookie_header(&session_token, state.config().cookie_secure),
    );
    Ok(response)
}

async fn login(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<LoginRequest>,
) -> Result<Response, ApiError> {
    let issued = service::login(state.pool(), payload)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let session_token = issued.session_token.clone();
    let body = SessionResponse::from(issued);

    let mut response = (StatusCode::OK, Json(body)).into_response();
    response.headers_mut().insert(
        SET_COOKIE,
        session_cookie_header(&session_token, state.config().cookie_secure),
    );
    Ok(response)
}

async fn logout(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Response, ApiError> {
    service::logout(state.pool(), current_user.session_id, current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;

    let mut response = StatusCode::NO_CONTENT.into_response();
    response.headers_mut().insert(
        SET_COOKIE,
        clear_session_cookie_header(state.config().cookie_secure),
    );
    Ok(response)
}

async fn me(
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<SessionResponse>, ApiError> {
    let current_learning_date = current_learning_date(&current_user.user.timezone, Utc::now())
        .map_err(|error| {
            tracing::error!(%error, "account has an invalid stored timezone");
            ApiError::internal().with_request_id(request_id.as_str())
        })?;

    Ok(Json(SessionResponse {
        user: current_user.user,
        csrf_token: current_user.csrf_token,
        current_learning_date,
    }))
}

async fn update_account(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(payload): ApiJson<UpdateAccountRequest>,
) -> Result<Json<AccountResponse>, ApiError> {
    let response = service::update_account(state.pool(), current_user.user.id, payload)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;

    Ok(Json(response))
}
