use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use uuid::Uuid;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    AttachTagRequest, CreateTagCategoryRequest, CreateTagRequest, EntityTagsResponse, Tag,
    TagCategory, TagCategoryList, TagList, UpdateTagCategoryRequest, UpdateTagRequest,
};
use super::service;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListTagsQuery {
    scope: Option<String>,
    project_id: Option<String>,
    category_id: Option<String>,
    q: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/tag-categories",
            get(list_tag_categories).post(create_tag_category),
        )
        .route(
            "/tag-categories/{category_id}",
            patch(update_tag_category).delete(delete_tag_category),
        )
        .route("/tags", get(list_tags).post(create_tag))
        .route("/tags/{tag_id}", patch(update_tag).delete(delete_tag))
        .route(
            "/entities/{entity_type}/{entity_id}/tags",
            get(list_entity_tags).post(attach_tag),
        )
        .route(
            "/entities/{entity_type}/{entity_id}/tags/{tag_id}",
            axum::routing::delete(detach_tag),
        )
}

async fn list_tag_categories(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<TagCategoryList>, ApiError> {
    let response = service::list_categories(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn create_tag_category(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateTagCategoryRequest>,
) -> Result<(StatusCode, Json<TagCategory>), ApiError> {
    let category = service::create_category(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(category)))
}

async fn update_tag_category(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(category_id): Path<String>,
    ApiJson(request): ApiJson<UpdateTagCategoryRequest>,
) -> Result<Json<TagCategory>, ApiError> {
    let category_id = parse_path_id(&category_id, "categoryId", &request_id)?;
    let category =
        service::update_category(state.pool(), current_user.user.id, category_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(category))
}

async fn delete_tag_category(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(category_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let category_id = parse_path_id(&category_id, "categoryId", &request_id)?;
    service::delete_category(state.pool(), current_user.user.id, category_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_tags(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<ListTagsQuery>,
) -> Result<Json<TagList>, ApiError> {
    let project_id = parse_optional_id(query.project_id.as_deref(), "projectId", &request_id)?;
    let category_id = parse_optional_id(query.category_id.as_deref(), "categoryId", &request_id)?;
    let response = service::list_tags(
        state.pool(),
        current_user.user.id,
        query.scope.as_deref(),
        project_id,
        category_id,
        query.q.as_deref(),
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn create_tag(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateTagRequest>,
) -> Result<(StatusCode, Json<Tag>), ApiError> {
    let tag = service::create_tag(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(tag)))
}

async fn update_tag(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(tag_id): Path<String>,
    ApiJson(request): ApiJson<UpdateTagRequest>,
) -> Result<Json<Tag>, ApiError> {
    let tag_id = parse_path_id(&tag_id, "tagId", &request_id)?;
    let tag = service::update_tag(state.pool(), current_user.user.id, tag_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(tag))
}

async fn delete_tag(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(tag_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let tag_id = parse_path_id(&tag_id, "tagId", &request_id)?;
    service::delete_tag(state.pool(), current_user.user.id, tag_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_entity_tags(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((entity_type, entity_id)): Path<(String, String)>,
) -> Result<Json<EntityTagsResponse>, ApiError> {
    let entity_id = parse_path_id(&entity_id, "entityId", &request_id)?;
    let response =
        service::list_entity_tags(state.pool(), current_user.user.id, &entity_type, entity_id)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn attach_tag(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((entity_type, entity_id)): Path<(String, String)>,
    ApiJson(request): ApiJson<AttachTagRequest>,
) -> Result<(StatusCode, Json<EntityTagsResponse>), ApiError> {
    let entity_id = parse_path_id(&entity_id, "entityId", &request_id)?;
    let response = service::attach_tag(
        state.pool(),
        current_user.user.id,
        &entity_type,
        entity_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(response)))
}

async fn detach_tag(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((entity_type, entity_id, tag_id)): Path<(String, String, String)>,
) -> Result<StatusCode, ApiError> {
    let entity_id = parse_path_id(&entity_id, "entityId", &request_id)?;
    let tag_id = parse_path_id(&tag_id, "tagId", &request_id)?;
    service::detach_tag(
        state.pool(),
        current_user.user.id,
        &entity_type,
        entity_id,
        tag_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

fn parse_path_id(raw: &str, field: &str, request_id: &RequestId) -> Result<Uuid, ApiError> {
    parse_uuid(raw, field).map_err(|error| error.into_api_error(request_id.as_str()))
}

fn parse_optional_id(
    raw: Option<&str>,
    field: &str,
    request_id: &RequestId,
) -> Result<Option<Uuid>, ApiError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => parse_path_id(value, field, request_id).map(Some),
        None => Ok(None),
    }
}
