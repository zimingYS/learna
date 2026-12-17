use axum::Json;
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use thiserror::Error;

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

    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", "资源不存在")
    }

    pub fn task_already_planned() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "task_already_planned",
            "任务已有进行中的计划项",
        )
    }

    pub fn task_completed() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "task_completed",
            "任务已完成，不能再加入计划",
        )
    }

    pub fn plan_item_not_editable() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "plan_item_not_editable",
            "计划项当前状态不可操作",
        )
    }

    pub fn folder_not_empty() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "folder_not_empty",
            "文件夹仍有子文件夹或文档",
        )
    }

    pub fn folder_name_taken() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "folder_name_taken",
            "同一父文件夹下已存在同名文件夹",
        )
    }

    pub fn ai_excluded() -> Self {
        Self::new(StatusCode::CONFLICT, "ai_excluded", "项目已开启“不参与 AI”")
    }

    pub fn ai_not_configured() -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "ai_not_configured",
            "未配置 AI provider",
        )
    }

    pub fn ai_provider_error() -> Self {
        Self::new(
            StatusCode::BAD_GATEWAY,
            "ai_provider_error",
            "AI 服务调用失败",
        )
    }

    pub fn ai_parse_failed() -> Self {
        Self::new(
            StatusCode::BAD_GATEWAY,
            "ai_parse_failed",
            "AI 解析结果校验失败",
        )
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, "forbidden", message)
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

/// Domain/service error shared by the V0.1 business modules.
///
/// HTTP handlers convert it to [`ApiError`] so the public error envelope and
/// request-ID behavior stay uniform across modules.
#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("validation failed")]
    Validation(Vec<FieldError>),
    #[error("resource not found")]
    NotFound,
    #[error("task already has an active plan item")]
    TaskAlreadyPlanned,
    #[error("task is already completed")]
    TaskCompleted,
    #[error("plan item is not editable")]
    PlanItemNotEditable,
    #[error("folder is not empty")]
    FolderNotEmpty,
    #[error("folder name already exists under the same parent")]
    FolderNameTaken,
    #[error("project AI is disabled")]
    AiExcluded,
    #[error("AI provider is not configured")]
    AiNotConfigured,
    #[error("AI provider error: {0}")]
    AiProviderError(String),
    #[error("AI parse failed: {0}")]
    AiParseFailed(String),
    #[error("forbidden: {0}")]
    Forbidden(String),
    #[error("conflict ({code}): {message}")]
    Conflict { code: &'static str, message: String },
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("internal error: {message}")]
    Internal { message: String },
}

impl ServiceError {
    pub fn validation(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Validation(vec![FieldError::new(field, message)])
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
        }
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::Forbidden(message.into())
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::Conflict {
            code,
            message: message.into(),
        }
    }

    /// Convert to the public HTTP error contract, attaching the request ID.
    pub fn into_api_error(self, request_id: &str) -> ApiError {
        match self {
            Self::Validation(details) => ApiError::validation(details).with_request_id(request_id),
            Self::NotFound => ApiError::not_found().with_request_id(request_id),
            Self::TaskAlreadyPlanned => {
                ApiError::task_already_planned().with_request_id(request_id)
            }
            Self::TaskCompleted => ApiError::task_completed().with_request_id(request_id),
            Self::PlanItemNotEditable => {
                ApiError::plan_item_not_editable().with_request_id(request_id)
            }
            Self::FolderNotEmpty => ApiError::folder_not_empty().with_request_id(request_id),
            Self::FolderNameTaken => ApiError::folder_name_taken().with_request_id(request_id),
            Self::AiExcluded => ApiError::ai_excluded().with_request_id(request_id),
            Self::AiNotConfigured => ApiError::ai_not_configured().with_request_id(request_id),
            Self::AiProviderError(message) => {
                tracing::error!(%message, "AI provider call failed");
                ApiError::ai_provider_error().with_request_id(request_id)
            }
            Self::AiParseFailed(message) => {
                tracing::error!(%message, "AI parse response was invalid");
                ApiError::ai_parse_failed().with_request_id(request_id)
            }
            Self::Forbidden(message) => ApiError::forbidden(message).with_request_id(request_id),
            Self::Conflict { code, message } => {
                ApiError::new(StatusCode::CONFLICT, code, message).with_request_id(request_id)
            }
            Self::Database(error) => {
                tracing::error!(%error, "database error in service");
                ApiError::internal().with_request_id(request_id)
            }
            Self::Internal { message } => {
                tracing::error!(%message, "internal service error");
                ApiError::internal().with_request_id(request_id)
            }
        }
    }
}

/// Whether a database error is a PostgreSQL unique-constraint violation.
pub fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|database_error| database_error.is_unique_violation())
}
