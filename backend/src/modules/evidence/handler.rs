//! M05 学习证据 HTTP 层。

use axum::Extension;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::artifact::asset_rules;
use crate::modules::evidence::dto::{
    CreateEvidenceRequest, EvidenceItem, EvidenceListData, EvidenceQuery,
};
use crate::modules::evidence::service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};
use crate::shared::{AppError, AppResult};

pub async fn list_evidence(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<EvidenceQuery>,
) -> ApiReply<EvidenceListData> {
    ApiReply(service::list(&state.db, user_id.0, query).await, req_id)
}

pub async fn create_evidence(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<CreateEvidenceRequest>,
) -> ApiReply<EvidenceItem> {
    ApiReply(service::create(&state.db, user_id.0, payload).await, req_id)
}

pub async fn detail_evidence(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(evidence_id): Path<Uuid>,
) -> ApiReply<EvidenceItem> {
    ApiReply(
        service::detail(&state.db, user_id.0, evidence_id).await,
        req_id,
    )
}

pub async fn delete_evidence(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(evidence_id): Path<Uuid>,
) -> ApiReply<()> {
    ApiReply(
        service::delete(&state.db, user_id.0, evidence_id).await,
        req_id,
    )
}

/// POST /evidence/upload（multipart：file，可选 session_id/title/description）
pub async fn upload_evidence(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    multipart: Multipart,
) -> ApiReply<EvidenceItem> {
    ApiReply(parse_upload(&state, user_id.0, multipart).await, req_id)
}

async fn parse_upload(
    state: &AppState,
    owner_id: Uuid,
    mut multipart: Multipart,
) -> AppResult<EvidenceItem> {
    let mut session_id = None;
    let mut title = None;
    let mut description = None;
    let mut file_name = None;
    let mut mime_type = None;
    let mut data = None;

    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("读取 multipart 失败: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "session_id" => {
                let value = field.text().await.unwrap_or_default();
                session_id = Uuid::parse_str(value.trim()).ok();
            }
            "title" => title = Some(field.text().await.unwrap_or_default()),
            "description" => description = Some(field.text().await.unwrap_or_default()),
            "file" => {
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
                    .map_err(|e| AppError::Validation(format!("读取证据文件失败: {e}")))?
                {
                    if buffer.len() + chunk.len() > asset_rules::MAX_ASSET_BYTES {
                        return Err(AppError::Validation("证据文件过大".to_string()));
                    }
                    buffer.extend_from_slice(&chunk);
                }
                data = Some(buffer);
            }
            _ => {}
        }
    }

    let data = data.ok_or_else(|| AppError::Validation("缺少文件字段 file".to_string()))?;
    service::upload_file(
        &state.db,
        &state.storage,
        owner_id,
        crate::modules::evidence::dto::EvidenceUploadInput {
            session_id,
            title,
            description,
            file_name,
            mime_type: mime_type.unwrap_or_else(|| "application/octet-stream".to_string()),
            data,
        },
    )
    .await
}

pub async fn download_evidence(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(evidence_id): Path<Uuid>,
) -> Response {
    match service::download_file(&state.db, &state.storage, user_id.0, evidence_id).await {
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
