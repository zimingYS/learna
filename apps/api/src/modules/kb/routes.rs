use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    CreateDocumentRequest, CreateFolderRequest, KbDocument, KbFolder, KbSearchResponse,
    KbTreeResponse, UpdateDocumentRequest, UpdateFolderRequest,
};
use super::service;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct KbSearchQuery {
    q: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{project_id}/kb/tree", get(get_tree))
        .route("/projects/{project_id}/kb/search", get(search))
        .route("/projects/{project_id}/kb/folders", post(create_folder))
        .route("/projects/{project_id}/kb/documents", post(create_document))
        .route(
            "/kb/folders/{folder_id}",
            patch(update_folder).delete(delete_folder),
        )
        .route(
            "/kb/documents/{document_id}",
            get(get_document)
                .patch(update_document)
                .delete(delete_document),
        )
}

async fn get_tree(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<KbTreeResponse>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let response = service::get_tree(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn search(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    Query(query): Query<KbSearchQuery>,
) -> Result<Json<KbSearchResponse>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let response = service::search(
        state.pool(),
        current_user.user.id,
        project_id,
        query.q.as_deref(),
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn create_folder(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<CreateFolderRequest>,
) -> Result<(StatusCode, Json<KbFolder>), ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let folder = service::create_folder(state.pool(), current_user.user.id, project_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(folder)))
}

async fn update_folder(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(folder_id): Path<String>,
    ApiJson(request): ApiJson<UpdateFolderRequest>,
) -> Result<Json<KbFolder>, ApiError> {
    let folder_id = parse_uuid(&folder_id, "folderId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let folder = service::update_folder(state.pool(), current_user.user.id, folder_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(folder))
}

async fn delete_folder(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(folder_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let folder_id = parse_uuid(&folder_id, "folderId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_folder(state.pool(), current_user.user.id, folder_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
) -> Result<Json<KbDocument>, ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let document = service::get_document(state.pool(), current_user.user.id, document_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(document))
}

async fn create_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<CreateDocumentRequest>,
) -> Result<(StatusCode, Json<KbDocument>), ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let document =
        service::create_document(state.pool(), current_user.user.id, project_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(document)))
}

async fn update_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
    ApiJson(request): ApiJson<UpdateDocumentRequest>,
) -> Result<Json<KbDocument>, ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let document =
        service::update_document(state.pool(), current_user.user.id, document_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(document))
}

async fn delete_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_document(state.pool(), current_user.user.id, document_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}
