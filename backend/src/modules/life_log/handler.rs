//! 生活记录 HTTP handler。

use axum::Extension;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::life_log::dto::{
    ConsentItemDto, ConsentListData, ImportResultDto, LifeRecordDto, LifeRecordInput,
    LifeRecordListData, LifeRecordQuery, RecordTypeQuery, UpsertConsentRequest,
};
use crate::modules::life_log::{consent_service, import, record_service, rules};
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

/// GET /life-records
pub async fn list_records(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<LifeRecordQuery>,
) -> ApiReply<LifeRecordListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        record_service::list(&mut conn, user_id.0, &query).await,
        req_id,
    )
}

/// POST /life-records
pub async fn create_record(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<RecordTypeQuery>,
    ApiJson(input): ApiJson<LifeRecordInput>,
) -> ApiReply<LifeRecordDto> {
    let result = async {
        let record_type = parse_query_type(query.r#type.as_deref())?;
        record_service::create(&state.db, user_id.0, record_type, &input).await
    }
    .await;
    ApiReply(result, req_id)
}

/// GET /life-records/{id}
pub async fn fetch_record(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    Query(query): Query<RecordTypeQuery>,
) -> ApiReply<LifeRecordDto> {
    let result = async {
        let record_type = parse_query_type(query.r#type.as_deref())?;
        let mut conn = state.db.acquire().await?;
        record_service::fetch(&mut conn, user_id.0, record_type, id).await
    }
    .await;
    ApiReply(result, req_id)
}

/// PATCH /life-records/{id}
pub async fn update_record(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    Query(query): Query<RecordTypeQuery>,
    ApiJson(input): ApiJson<LifeRecordInput>,
) -> ApiReply<LifeRecordDto> {
    let result = async {
        let record_type = parse_query_type(query.r#type.as_deref())?;
        record_service::update(&state.db, user_id.0, record_type, id, &input).await
    }
    .await;
    ApiReply(result, req_id)
}

/// DELETE /life-records/{id}
pub async fn delete_record(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    Query(query): Query<RecordTypeQuery>,
) -> ApiReply<()> {
    let result = async {
        let record_type = parse_query_type(query.r#type.as_deref())?;
        let mut conn = state.db.acquire().await?;
        record_service::delete(&mut conn, user_id.0, record_type, id).await
    }
    .await;
    ApiReply(result, req_id)
}

/// POST /life-records/import
pub async fn import_records(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<RecordTypeQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> ApiReply<ImportResultDto> {
    let result = async {
        let record_type = parse_query_type(query.r#type.as_deref())?;
        let content_type = headers
            .get(axum::http::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        import::import_bytes(&state.db, user_id.0, record_type, content_type, &body).await
    }
    .await;
    ApiReply(result, req_id)
}

/// GET /life-consents
pub async fn list_consents(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<ConsentListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(consent_service::list(&mut conn, user_id.0).await, req_id)
}

/// PUT /life-consents/{category}
pub async fn upsert_consent(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(category): Path<String>,
    ApiJson(req): ApiJson<UpsertConsentRequest>,
) -> ApiReply<ConsentItemDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        consent_service::upsert(&mut conn, user_id.0, &category, &req).await,
        req_id,
    )
}

fn parse_query_type(
    value: Option<&str>,
) -> crate::shared::AppResult<crate::shared::enums::LifeRecordType> {
    let raw = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| crate::shared::AppError::Validation("type 必填".to_string()))?;
    rules::parse_record_type(raw)
}
