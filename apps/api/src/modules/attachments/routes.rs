use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    Attachment, AttachmentDownload, AttachmentLink, AttachmentList, AttachmentTextResponse,
    LinkAttachmentRequest, ManualTextRequest, UploadAttachmentRequest,
};
use super::service;

const MAX_BODY_BYTES: usize = 140 * 1024 * 1024;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AttachmentListQuery {
    project_id: Option<String>,
    entity_type: Option<String>,
    entity_id: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/attachments", post(upload).get(list))
        .route(
            "/attachments/{attachment_id}",
            get(get_attachment).delete(delete),
        )
        .route("/attachments/{attachment_id}/download", get(download))
        .route(
            "/attachments/{attachment_id}/text",
            get(get_text).put(set_manual_text),
        )
        .route("/attachments/{attachment_id}/links", post(link))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
}

fn parse_optional_uuid(
    raw: Option<&str>,
    field: &str,
    request_id: &str,
) -> Result<Option<uuid::Uuid>, ApiError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(None),
        Some(value) => parse_uuid(value, field)
            .map(Some)
            .map_err(|error| error.into_api_error(request_id)),
    }
}

async fn upload(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<UploadAttachmentRequest>,
) -> Result<(StatusCode, Json<Attachment>), ApiError> {
    let attachment = service::upload(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(attachment)))
}

async fn list(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<AttachmentListQuery>,
) -> Result<Json<AttachmentList>, ApiError> {
    let project_id = parse_optional_uuid(
        query.project_id.as_deref(),
        "projectId",
        request_id.as_str(),
    )?;
    let entity_id =
        parse_optional_uuid(query.entity_id.as_deref(), "entityId", request_id.as_str())?;
    let response = service::list(
        state.pool(),
        current_user.user.id,
        project_id,
        query.entity_type.as_deref(),
        entity_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn get_attachment(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(attachment_id): Path<String>,
) -> Result<Json<Attachment>, ApiError> {
    let attachment_id = parse_uuid(&attachment_id, "attachmentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let attachment = service::get(state.pool(), current_user.user.id, attachment_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(attachment))
}

fn content_disposition(file_name: &str) -> String {
    let mut encoded = String::new();
    for byte in file_name.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_') {
            encoded.push(*byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    format!("attachment; filename*=UTF-8''{encoded}")
}

async fn download(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(attachment_id): Path<String>,
) -> Result<Response, ApiError> {
    let attachment_id = parse_uuid(&attachment_id, "attachmentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let download = service::download(state.pool(), current_user.user.id, attachment_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let AttachmentDownload { attachment, data } = download;

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&attachment.mime_type)
            .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&content_disposition(&attachment.file_name))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    headers.insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&data.len().to_string())
            .unwrap_or_else(|_| HeaderValue::from_static("0")),
    );
    Ok((headers, data).into_response())
}

async fn get_text(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(attachment_id): Path<String>,
) -> Result<Json<AttachmentTextResponse>, ApiError> {
    let attachment_id = parse_uuid(&attachment_id, "attachmentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let response = service::text(state.pool(), current_user.user.id, attachment_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn set_manual_text(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(attachment_id): Path<String>,
    ApiJson(request): ApiJson<ManualTextRequest>,
) -> Result<Json<AttachmentTextResponse>, ApiError> {
    let attachment_id = parse_uuid(&attachment_id, "attachmentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let response =
        service::set_manual_text(state.pool(), current_user.user.id, attachment_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn link(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(attachment_id): Path<String>,
    ApiJson(request): ApiJson<LinkAttachmentRequest>,
) -> Result<(StatusCode, Json<AttachmentLink>), ApiError> {
    let attachment_id = parse_uuid(&attachment_id, "attachmentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let link = service::link(state.pool(), current_user.user.id, attachment_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(link)))
}

async fn delete(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(attachment_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let attachment_id = parse_uuid(&attachment_id, "attachmentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete(state.pool(), current_user.user.id, attachment_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}
