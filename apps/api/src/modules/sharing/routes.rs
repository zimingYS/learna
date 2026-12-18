use axum::extract::{Path, Query, State};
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
    ArchiveAnnotation, ArchiveAnnotationList, ArchiveShare, ArchiveShareList,
    CopySharedEntryRequest, CopySharedEntryResult, CreateAnnotationRequest,
    CreateArchiveShareRequest, CreateExportRequest, ExportJob, ExportJobList, SharedEntryList,
};
use super::service;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShareListQuery {
    include_revoked: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnnotationListQuery {
    entry_id: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/archive-shares", post(create_share))
        .route("/projects/{project_id}/archive-shares", get(list_shares))
        .route(
            "/archive-shares/{share_id}",
            axum::routing::delete(revoke_share),
        )
        .route(
            "/archive-shares/{share_id}/annotations",
            post(create_annotation),
        )
        .route(
            "/projects/{project_id}/shared-entries",
            get(list_shared_entries),
        )
        .route(
            "/projects/{project_id}/archive-annotations",
            get(list_annotations),
        )
        .route(
            "/archive-annotations/{annotation_id}",
            axum::routing::delete(delete_annotation),
        )
        .route(
            "/projects/{project_id}/archive-copies",
            post(copy_shared_entry),
        )
        .route("/exports", get(list_exports).post(create_export))
        .route("/exports/{export_id}", axum::routing::delete(delete_export))
        .route("/exports/{export_id}/download", get(download_export))
}

async fn create_share(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateArchiveShareRequest>,
) -> Result<(StatusCode, Json<ArchiveShare>), ApiError> {
    let share = service::create_share(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(share)))
}

async fn list_shares(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    Query(query): Query<ShareListQuery>,
) -> Result<Json<ArchiveShareList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::list_shares(
        state.pool(),
        current_user.user.id,
        project_id,
        query.include_revoked.unwrap_or(false),
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn revoke_share(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(share_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let share_id = parse_uuid(&share_id, "shareId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::revoke_share(state.pool(), current_user.user.id, share_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_annotation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(share_id): Path<String>,
    ApiJson(request): ApiJson<CreateAnnotationRequest>,
) -> Result<(StatusCode, Json<ArchiveAnnotation>), ApiError> {
    let share_id = parse_uuid(&share_id, "shareId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let annotation =
        service::create_annotation(state.pool(), current_user.user.id, share_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(annotation)))
}

async fn list_shared_entries(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<SharedEntryList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::list_shared_entries(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn list_annotations(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    Query(query): Query<AnnotationListQuery>,
) -> Result<Json<ArchiveAnnotationList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let entry_id = match query
        .entry_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => Some(
            parse_uuid(value, "entryId")
                .map_err(|error| error.into_api_error(request_id.as_str()))?,
        ),
        None => None,
    };
    let result =
        service::list_annotations(state.pool(), current_user.user.id, project_id, entry_id)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn delete_annotation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(annotation_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let annotation_id = parse_uuid(&annotation_id, "annotationId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_annotation(state.pool(), current_user.user.id, annotation_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn copy_shared_entry(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<CopySharedEntryRequest>,
) -> Result<(StatusCode, Json<CopySharedEntryResult>), ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result =
        service::copy_shared_entry(state.pool(), current_user.user.id, project_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn create_export(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateExportRequest>,
) -> Result<(StatusCode, Json<ExportJob>), ApiError> {
    let result = service::create_export(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn list_exports(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<ExportJobList>, ApiError> {
    let result = service::list_exports(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn download_export(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(export_id): Path<String>,
) -> Result<Response, ApiError> {
    let export_id = parse_uuid(&export_id, "exportId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let (file_name, data) = service::download_export(state.pool(), current_user.user.id, export_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/zip"),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{file_name}\""))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    headers.insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&data.len().to_string())
            .unwrap_or_else(|_| HeaderValue::from_static("0")),
    );
    Ok((headers, data).into_response())
}

async fn delete_export(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(export_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let export_id = parse_uuid(&export_id, "exportId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_export(state.pool(), current_user.user.id, export_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}
