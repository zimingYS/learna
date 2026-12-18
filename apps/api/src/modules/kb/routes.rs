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
    CreateAnnotationRequest, CreateDocumentRequest, CreateFolderRequest, CreateReferenceRequest,
    KbAnnotation, KbAnnotationList, KbDocument, KbDocumentList, KbDocumentReferenceList,
    KbDocumentVersion, KbFolder, KbSearchResponse, KbTreeResponse, KbVersionList,
    PublishDocumentRequest, RestoreVersionRequest, UpdateAnnotationRequest, UpdateDocumentRequest,
    UpdateFolderRequest,
};
use super::service;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct KbSearchQuery {
    q: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeleteDocumentQuery {
    confirm: Option<bool>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{project_id}/kb/tree", get(get_tree))
        .route("/projects/{project_id}/kb/search", get(search))
        .route("/projects/{project_id}/kb/folders", post(create_folder))
        .route("/projects/{project_id}/kb/documents", post(create_document))
        .route("/projects/{project_id}/kb/references", post(add_reference))
        .route(
            "/projects/{project_id}/kb/references/{document_id}",
            axum::routing::delete(delete_reference),
        )
        .route(
            "/projects/{project_id}/kb/documents/{document_id}/annotations",
            get(list_annotations).post(create_annotation),
        )
        .route(
            "/kb/annotations/{annotation_id}",
            patch(update_annotation).delete(delete_annotation),
        )
        .route("/kb/public/tree", get(get_public_tree))
        .route("/kb/public/folders", post(create_public_folder))
        .route("/kb/public/documents", post(create_public_document))
        .route("/kb/recycle", get(list_recycle))
        .route("/kb/recycle/{document_id}/restore", post(undelete_document))
        .route(
            "/kb/recycle/{document_id}",
            axum::routing::delete(purge_document),
        )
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
        .route(
            "/kb/documents/{document_id}/references",
            get(list_document_references),
        )
        .route("/kb/documents/{document_id}/versions", get(list_versions))
        .route(
            "/kb/documents/{document_id}/publish",
            post(publish_document),
        )
        .route(
            "/kb/documents/{document_id}/versions/restore",
            post(restore_version),
        )
        .route("/kb/documents/{document_id}/make-public", post(make_public))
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

async fn get_public_tree(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<KbTreeResponse>, ApiError> {
    let response = service::get_public_tree(state.pool(), current_user.user.id)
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

async fn create_public_folder(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateFolderRequest>,
) -> Result<(StatusCode, Json<KbFolder>), ApiError> {
    let folder = service::create_public_folder(state.pool(), current_user.user.id, request)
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

async fn create_public_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateDocumentRequest>,
) -> Result<(StatusCode, Json<KbDocument>), ApiError> {
    let document = service::create_public_document(state.pool(), current_user.user.id, request)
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
    Query(query): Query<DeleteDocumentQuery>,
) -> Result<StatusCode, ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_document(
        state.pool(),
        current_user.user.id,
        document_id,
        query.confirm.unwrap_or(false),
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_document_references(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
) -> Result<Json<KbDocumentReferenceList>, ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let references =
        service::list_document_references(state.pool(), current_user.user.id, document_id)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(references))
}

async fn publish_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
    ApiJson(request): ApiJson<PublishDocumentRequest>,
) -> Result<(StatusCode, Json<KbDocumentVersion>), ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let version =
        service::publish_document(state.pool(), current_user.user.id, document_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(version)))
}

async fn restore_version(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
    ApiJson(request): ApiJson<RestoreVersionRequest>,
) -> Result<(StatusCode, Json<KbDocumentVersion>), ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let version =
        service::restore_version(state.pool(), current_user.user.id, document_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(version)))
}

async fn list_versions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
) -> Result<Json<KbVersionList>, ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let versions = service::list_versions(state.pool(), current_user.user.id, document_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(versions))
}

async fn list_recycle(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<KbDocumentList>, ApiError> {
    let documents = service::list_recycle(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(documents))
}

async fn undelete_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
) -> Result<Json<KbDocument>, ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let document = service::undelete_document(state.pool(), current_user.user.id, document_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(document))
}

async fn purge_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::purge_document(state.pool(), current_user.user.id, document_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn make_public(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(document_id): Path<String>,
) -> Result<Json<KbDocument>, ApiError> {
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let document = service::make_public(state.pool(), current_user.user.id, document_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(document))
}

async fn add_reference(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<CreateReferenceRequest>,
) -> Result<Json<KbTreeResponse>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let tree = service::add_reference(state.pool(), current_user.user.id, project_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(tree))
}

async fn delete_reference(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, document_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_reference(state.pool(), current_user.user.id, project_id, document_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_annotations(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, document_id)): Path<(String, String)>,
) -> Result<Json<KbAnnotationList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let annotations =
        service::list_annotations(state.pool(), current_user.user.id, project_id, document_id)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(annotations))
}

async fn create_annotation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, document_id)): Path<(String, String)>,
    ApiJson(request): ApiJson<CreateAnnotationRequest>,
) -> Result<(StatusCode, Json<KbAnnotation>), ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let document_id = parse_uuid(&document_id, "documentId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let annotation = service::create_annotation(
        state.pool(),
        current_user.user.id,
        project_id,
        document_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(annotation)))
}

async fn update_annotation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(annotation_id): Path<String>,
    ApiJson(request): ApiJson<UpdateAnnotationRequest>,
) -> Result<Json<KbAnnotation>, ApiError> {
    let annotation_id = parse_uuid(&annotation_id, "annotationId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let annotation =
        service::update_annotation(state.pool(), current_user.user.id, annotation_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(annotation))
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
