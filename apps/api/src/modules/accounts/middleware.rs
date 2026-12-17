use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::app::AppState;
use crate::shared::error::{ApiError, request_id_from_extensions};

use super::cookies::session_token_from_headers;
use super::service;

/// Authenticate the session cookie and enforce CSRF on unsafe methods.
///
/// This middleware is applied to the protected API router only, so register and
/// login remain accessible without a session or CSRF token.
pub async fn require_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let request_id = request_id_from_extensions(request.extensions());

    let Some(session_token) = session_token_from_headers(request.headers()) else {
        return ApiError::unauthorized()
            .with_request_id(request_id)
            .into_response();
    };

    let current_user = match service::authenticate(state.pool(), &session_token).await {
        Ok(current_user) => current_user,
        Err(error) => return error.into_api_error(&request_id).into_response(),
    };

    if !is_safe_method(request.method()) {
        let supplied_token = request
            .headers()
            .get("x-csrf-token")
            .and_then(|value| value.to_str().ok());

        if supplied_token != Some(current_user.csrf_token.as_str()) {
            return ApiError::csrf_failed()
                .with_request_id(request_id)
                .into_response();
        }
    }

    request.extensions_mut().insert(current_user);
    next.run(request).await
}

fn is_safe_method(method: &Method) -> bool {
    *method == Method::GET || *method == Method::HEAD || *method == Method::OPTIONS
}
