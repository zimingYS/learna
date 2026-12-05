//! 知识库域 HTTP 层：知识库 / 目录节点 / 资料 / 项目关联。
//!
//! 资料文件走 multipart 上传与独立下载端点，JSON 端点只接受链接或笔记。

use axum::Extension;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::knowledge::dto::{
    AttachContentRequest, CollectionItem, CollectionListData, CollectionProjectListData,
    CollectionQuery, CreateCollectionRequest, CreateNodeContentRequest, CreateNodeRequest,
    CreateResourceRequest, LinkProjectRequest, NodeContentCreateData, NodeItem, NodeTreeData,
    ProjectLinkItem, PurgeQuery, ResourceItem, ResourceListData, UpdateCollectionRequest,
    UpdateNodeRequest, UploadResourceInput,
};
use crate::modules::knowledge::service;
use crate::shared::{ApiJson, ApiReply, AppError, AppResult, RequestId, UserId};

// ---------------------------------------------------------------------------
// 知识库
// ---------------------------------------------------------------------------

pub async fn list_collections(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<CollectionQuery>,
) -> ApiReply<CollectionListData> {
    ApiReply(
        service::list_collections(&state.db, user_id.0, query).await,
        req_id,
    )
}

pub async fn create_collection(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<CreateCollectionRequest>,
) -> ApiReply<CollectionItem> {
    ApiReply(
        service::create_collection(&state.db, user_id.0, payload).await,
        req_id,
    )
}

pub async fn detail_collection(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(collection_id): Path<Uuid>,
) -> ApiReply<CollectionItem> {
    ApiReply(
        service::detail_collection(&state.db, user_id.0, collection_id).await,
        req_id,
    )
}

pub async fn update_collection(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(collection_id): Path<Uuid>,
    ApiJson(payload): ApiJson<UpdateCollectionRequest>,
) -> ApiReply<CollectionItem> {
    ApiReply(
        service::update_collection(&state.db, user_id.0, collection_id, payload).await,
        req_id,
    )
}

pub async fn delete_collection(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(collection_id): Path<Uuid>,
    Query(query): Query<PurgeQuery>,
) -> ApiReply<()> {
    ApiReply(
        service::delete_collection(
            &state.db,
            &state.storage,
            user_id.0,
            collection_id,
            query.purge,
        )
        .await,
        req_id,
    )
}

// ---------------------------------------------------------------------------
// 目录节点
// ---------------------------------------------------------------------------

pub async fn node_tree(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(collection_id): Path<Uuid>,
) -> ApiReply<NodeTreeData> {
    ApiReply(
        service::node_tree(&state.db, user_id.0, collection_id).await,
        req_id,
    )
}

pub async fn create_node(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(collection_id): Path<Uuid>,
    ApiJson(payload): ApiJson<CreateNodeRequest>,
) -> ApiReply<NodeItem> {
    ApiReply(
        service::create_node(&state.db, user_id.0, collection_id, payload).await,
        req_id,
    )
}

pub async fn update_node(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(node_id): Path<Uuid>,
    ApiJson(payload): ApiJson<UpdateNodeRequest>,
) -> ApiReply<NodeItem> {
    ApiReply(
        service::update_node(&state.db, user_id.0, node_id, payload).await,
        req_id,
    )
}

pub async fn delete_node(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(node_id): Path<Uuid>,
) -> ApiReply<()> {
    ApiReply(
        service::delete_node(&state.db, &state.storage, user_id.0, node_id).await,
        req_id,
    )
}

pub async fn attach_node_content(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(node_id): Path<Uuid>,
    ApiJson(payload): ApiJson<AttachContentRequest>,
) -> ApiReply<NodeItem> {
    ApiReply(
        service::attach_node_content(&state.db, user_id.0, node_id, payload).await,
        req_id,
    )
}

pub async fn detach_node_content(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(node_id): Path<Uuid>,
) -> ApiReply<NodeItem> {
    ApiReply(
        service::detach_node_content(&state.db, user_id.0, node_id).await,
        req_id,
    )
}

pub async fn create_node_content(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(node_id): Path<Uuid>,
    ApiJson(payload): ApiJson<CreateNodeContentRequest>,
) -> ApiReply<NodeContentCreateData> {
    ApiReply(
        service::create_node_content(&state.db, user_id.0, node_id, payload).await,
        req_id,
    )
}

// ---------------------------------------------------------------------------
// 学习资料
// ---------------------------------------------------------------------------

pub async fn list_node_resources(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(node_id): Path<Uuid>,
) -> ApiReply<ResourceListData> {
    ApiReply(
        service::list_node_resources(&state.db, user_id.0, node_id).await,
        req_id,
    )
}

pub async fn create_resource(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(node_id): Path<Uuid>,
    ApiJson(payload): ApiJson<CreateResourceRequest>,
) -> ApiReply<ResourceItem> {
    ApiReply(
        service::create_resource(&state.db, user_id.0, node_id, payload).await,
        req_id,
    )
}

/// POST /knowledge-nodes/{id}/resources/upload（multipart：file + 可选 title）
pub async fn upload_resource(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(node_id): Path<Uuid>,
    multipart: Multipart,
) -> ApiReply<ResourceItem> {
    ApiReply(
        parse_and_upload(&state, user_id.0, node_id, multipart).await,
        req_id,
    )
}

async fn parse_and_upload(
    state: &AppState,
    owner_id: Uuid,
    node_id: Uuid,
    mut multipart: Multipart,
) -> AppResult<ResourceItem> {
    let mut title = None;
    let mut file_name = None;
    let mut mime_type = None;
    let mut data = None;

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

        if name == "title" {
            title = Some(
                field
                    .text()
                    .await
                    .map_err(|e| AppError::Validation(format!("读取 title 失败: {e}")))?,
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
            .map_err(|e| AppError::Validation(format!("读取资料失败: {e}")))?
        {
            if buffer.len() + chunk.len() > crate::modules::artifact::asset_rules::MAX_ASSET_BYTES {
                return Err(AppError::Validation(format!(
                    "资料不能超过 {} MB",
                    crate::modules::artifact::asset_rules::MAX_ASSET_BYTES / 1024 / 1024
                )));
            }
            buffer.extend_from_slice(&chunk);
        }
        data = Some(buffer);
    }

    let data = data.ok_or_else(|| AppError::Validation("缺少文件字段 file".to_string()))?;
    let mime_type = mime_type.ok_or_else(|| AppError::Validation("缺少文件类型".to_string()))?;

    service::upload_resource(
        &state.db,
        &state.storage,
        owner_id,
        UploadResourceInput {
            node_id,
            title,
            file_name,
            mime_type,
            data,
        },
    )
    .await
}

pub async fn delete_resource(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(resource_id): Path<Uuid>,
) -> ApiReply<()> {
    ApiReply(
        service::delete_resource(&state.db, &state.storage, user_id.0, resource_id).await,
        req_id,
    )
}

pub async fn download_resource(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(resource_id): Path<Uuid>,
) -> Response {
    match service::download_resource(&state.db, &state.storage, user_id.0, resource_id).await {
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

// ---------------------------------------------------------------------------
// 项目关联
// ---------------------------------------------------------------------------

pub async fn list_collection_projects(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(collection_id): Path<Uuid>,
) -> ApiReply<CollectionProjectListData> {
    ApiReply(
        service::list_collection_projects(&state.db, user_id.0, collection_id).await,
        req_id,
    )
}

pub async fn link_collection_project(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(collection_id): Path<Uuid>,
    ApiJson(payload): ApiJson<LinkProjectRequest>,
) -> ApiReply<ProjectLinkItem> {
    ApiReply(
        service::link_collection_project(&state.db, user_id.0, collection_id, payload).await,
        req_id,
    )
}

pub async fn unlink_collection_project(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((collection_id, project_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<()> {
    ApiReply(
        service::unlink_collection_project(&state.db, user_id.0, collection_id, project_id).await,
        req_id,
    )
}
