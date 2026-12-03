//! 统一 JSON 请求体提取器。
//!
//! axum 自带的 `Json` 在解析失败时返回纯文本，body 不是 `{code, message, data, request_id}`。
//! 这里把拒绝结果转换成统一信封，并复用 `request_id_middleware` 注入的追踪 ID。
//! 业务字段校验失败仍返回 422；缺少 `Content-Type: application/json` 保留 415。

use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, OptionalFromRequest, Request};
use axum::http::StatusCode;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::de::DeserializeOwned;

use super::response::ApiResponse;
use super::types::RequestId;

/// 统一信封的 JSON 提取器；用法与 `axum::Json` 相同。
pub struct ApiJson<T>(pub T);

impl<T, S> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let request_id = request_id_of(&req);

        match <axum::Json<T> as FromRequest<S>>::from_request(req, state).await {
            Ok(axum::Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(into_envelope(rejection, request_id)),
        }
    }
}

/// `Option<ApiJson<T>>` 的语义与 `Option<Json<T>>` 对齐：没有 `Content-Type` 时视为无请求体。
impl<T, S> OptionalFromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Option<Self>, Self::Rejection> {
        let request_id = request_id_of(&req);
        if req.headers().get(header::CONTENT_TYPE).is_none() {
            return Ok(None);
        }

        match <axum::Json<T> as FromRequest<S>>::from_request(req, state).await {
            Ok(axum::Json(value)) => Ok(Some(Self(value))),
            Err(rejection) => Err(into_envelope(rejection, request_id)),
        }
    }
}

fn request_id_of(req: &Request) -> RequestId {
    req.extensions()
        .get::<RequestId>()
        .cloned()
        .unwrap_or_default()
}

fn into_envelope(rejection: JsonRejection, request_id: RequestId) -> Response {
    let (status, message) = match &rejection {
        JsonRejection::JsonSyntaxError(_) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "请求体不是合法 JSON".to_string(),
        ),
        JsonRejection::JsonDataError(err) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("请求体字段校验失败: {err}"),
        ),
        JsonRejection::MissingJsonContentType(_) => (
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "请求头必须包含 Content-Type: application/json".to_string(),
        ),
        _ => (StatusCode::BAD_REQUEST, "无法解析请求体".to_string()),
    };

    let body = ApiResponse::<()>::error("VALIDATION_ERROR", message).with_request_id(request_id.0);
    (status, axum::Json(body)).into_response()
}
