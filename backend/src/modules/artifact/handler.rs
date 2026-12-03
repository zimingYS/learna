//! 实践成果域 HTTP handler。

use axum::Extension;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::artifact::asset;
use crate::modules::artifact::asset_dto::{ArtifactAssetDto, ArtifactAssetListData};
use crate::modules::artifact::asset_rules;
use crate::modules::artifact::dto::{
    ArtifactContentListData, ArtifactDetailDto, ArtifactListData, ArtifactQuery,
    CreateArtifactRequest, ReplaceArtifactContentsRequest, UpdateArtifactRequest,
};
use crate::modules::artifact::service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, AppError, AppResult, RequestId};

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
    ApiJson(req): ApiJson<CreateArtifactRequest>,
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
    ApiJson(req): ApiJson<UpdateArtifactRequest>,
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
    ApiJson(req): ApiJson<ReplaceArtifactContentsRequest>,
) -> ApiReply<ArtifactContentListData> {
    ApiReply(
        service::replace_contents(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}

/// GET /artifacts/{id}/attachments
pub async fn list_attachments(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<ArtifactAssetListData> {
    let result = asset::list(&state.db, user_id.0, id)
        .await
        .map(|items| ArtifactAssetListData {
            total: items.len() as i64,
            items,
        });
    ApiReply(result, req_id)
}

/// POST /artifacts/{id}/attachments（multipart：file + 可选 asset_role）
pub async fn upload_attachment(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> ApiReply<ArtifactAssetDto> {
    ApiReply(
        parse_and_upload(&state, user_id.0, id, multipart).await,
        req_id,
    )
}

async fn parse_and_upload(
    state: &AppState,
    owner_id: Uuid,
    artifact_id: Uuid,
    mut multipart: Multipart,
) -> AppResult<ArtifactAssetDto> {
    let mut file_name = None;
    let mut mime_type = None;
    let mut data = None;
    let mut requested_role = None;

    loop {
        let mut field = match multipart.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break,
            Err(error) => {
                return Err(AppError::Validation(format!(
                    "读取 multipart 失败: {error}"
                )));
            }
        };

        let name = field.name().unwrap_or_default().to_string();
        if name == "asset_role" {
            requested_role = Some(
                field
                    .text()
                    .await
                    .map_err(|e| AppError::Validation(format!("读取 asset_role 失败: {e}")))?,
            );
            continue;
        }
        if name != "file" {
            continue;
        }

        file_name = field.file_name().map(str::to_string);
        mime_type = Some(
            field
                .content_type()
                .map(str::to_string)
                .unwrap_or_else(|| "application/octet-stream".to_string()),
        );

        let mut buffer = Vec::new();
        while let Some(chunk) = field
            .chunk()
            .await
            .map_err(|e| AppError::Validation(format!("读取附件失败: {e}")))?
        {
            if buffer.len() + chunk.len() > asset_rules::MAX_ASSET_BYTES {
                return Err(AppError::Validation(format!(
                    "附件不能超过 {} MB",
                    asset_rules::MAX_ASSET_BYTES / 1024 / 1024
                )));
            }
            buffer.extend_from_slice(&chunk);
        }
        data = Some(buffer);
    }

    let data = data.ok_or_else(|| AppError::Validation("缺少文件字段 file".to_string()))?;
    let mime_type = mime_type.ok_or_else(|| AppError::Validation("缺少文件类型".to_string()))?;

    asset::upload(
        &state.db,
        &state.storage,
        owner_id,
        artifact_id,
        file_name,
        mime_type,
        requested_role.as_deref(),
        data,
    )
    .await
}

/// DELETE /artifacts/{id}/attachments/{asset_id}
pub async fn delete_attachment(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((id, asset_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<()> {
    ApiReply(
        asset::delete(&state.db, &state.storage, user_id.0, id, asset_id).await,
        req_id,
    )
}

/// GET /artifacts/{id}/attachments/{asset_id}/download
pub async fn download_attachment(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((id, asset_id)): Path<(Uuid, Uuid)>,
) -> Response {
    match asset::download(&state.db, &state.storage, user_id.0, id, asset_id).await {
        Ok((data, mime_type, file_name)) => {
            let mut headers = HeaderMap::new();
            if let Ok(value) = HeaderValue::from_str(&mime_type) {
                headers.insert(header::CONTENT_TYPE, value);
            }
            if let Some(name) = file_name
                && let Ok(value) =
                    HeaderValue::from_str(&format!("attachment; filename=\"{name}\""))
            {
                headers.insert(header::CONTENT_DISPOSITION, value);
            }
            (StatusCode::OK, headers, data).into_response()
        }
        Err(error) => error.into_response_with_request_id(req_id.as_str()),
    }
}
