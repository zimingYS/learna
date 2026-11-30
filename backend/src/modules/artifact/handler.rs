//! 实践成果域 HTTP handler。

use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::artifact::dto::{
    ArtifactContentListData, ArtifactDetailDto, ArtifactListData, ArtifactQuery,
    CreateArtifactRequest, ReplaceArtifactContentsRequest, UpdateArtifactRequest,
};
use crate::modules::artifact::service;
use crate::shared::types::UserId;
use crate::shared::{ApiReply, RequestId};

/// GET /artifacts
pub async fn list(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<ArtifactQuery>,
) -> ApiReply<ArtifactListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::list(&mut conn, user_id.0, &query).await, req_id)
}

/// POST /artifacts
pub async fn create(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Json(req): Json<CreateArtifactRequest>,
) -> ApiReply<ArtifactDetailDto> {
    ApiReply(service::create(&state.db, user_id.0, &req).await, req_id)
}

/// GET /artifacts/{id}
pub async fn fetch(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<ArtifactDetailDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::fetch(&mut conn, user_id.0, id).await, req_id)
}

/// PATCH /artifacts/{id}
pub async fn update(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateArtifactRequest>,
) -> ApiReply<ArtifactDetailDto> {
    ApiReply(
        service::update(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}

/// DELETE /artifacts/{id}
pub async fn delete(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<()> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::delete(&mut conn, user_id.0, id).await, req_id)
}

/// GET /artifacts/{id}/contents
pub async fn list_contents(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<ArtifactContentListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        service::list_contents(&mut conn, user_id.0, id).await,
        req_id,
    )
}

/// PUT /artifacts/{id}/contents
pub async fn replace_contents(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    Json(req): Json<ReplaceArtifactContentsRequest>,
) -> ApiReply<ArtifactContentListData> {
    ApiReply(
        service::replace_contents(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}
