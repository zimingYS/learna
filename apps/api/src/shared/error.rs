use axum::Json;
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::infra::telemetry::RequestId;
use crate::shared::id::new_id;

/// One field-level validation problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

impl FieldError {
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

/// HTTP error carrying the public error contract from `api.md`.
#[derive(Debug, Clone)]
pub struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: String,
    details: Option<Vec<FieldError>>,
    request_id: Option<String>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            details: None,
            request_id: None,
        }
    }

    pub fn validation(details: Vec<FieldError>) -> Self {
        Self::new(
            StatusCode::BAD_REQUEST,
            "validation_error",
            "请求参数不合法",
        )
        .with_details(details)
    }

    pub fn validation_message(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "validation_error", message)
    }

    pub fn unauthorized() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "未登录或会话已过期",
        )
    }

    pub fn invalid_credentials() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "邮箱或密码错误",
        )
    }

    pub fn csrf_failed() -> Self {
        Self::new(StatusCode::FORBIDDEN, "csrf_failed", "CSRF 校验失败")
    }

    pub fn email_taken() -> Self {
        Self::new(StatusCode::CONFLICT, "email_taken", "邮箱已被注册")
            .with_details(vec![FieldError::new("email", "该邮箱已被注册")])
    }

    pub fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal_error",
            "服务器内部错误",
        )
    }

    pub fn with_details(mut self, details: Vec<FieldError>) -> Self {
        self.details = Some(details);
        self
    }

    pub fn with_request_id(mut self, request_id: impl Into<String>) -> Self {
        self.request_id = Some(request_id.into());
        self
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let request_id = self.request_id.unwrap_or_else(|| new_id().to_string());

        #[derive(Serialize)]
        struct ErrorEnvelope<'a> {
            error: ErrorPayload<'a>,
        }

        #[derive(Serialize)]
        struct ErrorPayload<'a> {
            code: &'a str,
            message: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            details: Option<&'a [FieldError]>,
            #[serde(rename = "requestId")]
            request_id: &'a str,
        }

        let body = ErrorEnvelope {
            error: ErrorPayload {
                code: self.code,
                message: &self.message,
                details: self.details.as_deref(),
                request_id: &request_id,
            },
        };

        (self.status, Json(body)).into_response()
    }
}

/// Read the middleware-generated request ID from request extensions.
///
/// Every error response should carry the same ID as the `x-request-id` header.
pub fn request_id_from_extensions(extensions: &Extensions) -> String {
    extensions
        .get::<RequestId>()
        .map(|request_id| request_id.as_str().to_owned())
        .unwrap_or_else(|| new_id().to_string())
}
