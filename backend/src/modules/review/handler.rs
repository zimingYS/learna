//! 复习域 HTTP handler。

use axum::Extension;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::review::dto::{
    AcceptProposalRequest, CreateReviewItemRequest, RescheduleRequest, ReviewItemQuery,
    ShareReviewRequest, SubmitReviewRequest, UpsertPolicyRequest,
};
use crate::modules::review::service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

/// GET /reviews
pub async fn list(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<ReviewItemQuery>,
) -> ApiReply<super::dto::ReviewItemListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::list(&mut conn, user_id.0, &query).await, req_id)
}

/// GET /reviews/{id}
pub async fn fetch(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<super::dto::ReviewItemDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::fetch(&mut conn, user_id.0, id).await, req_id)
}

/// POST /reviews
pub async fn create(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(req): ApiJson<CreateReviewItemRequest>,
) -> ApiReply<super::dto::ReviewItemDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::create(&mut conn, user_id.0, &req).await, req_id)
}

/// POST /reviews/{id}/records
pub async fn submit(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<SubmitReviewRequest>,
) -> ApiReply<super::dto::ReviewRecordDto> {
    ApiReply(
        service::submit(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}

/// GET /reviews/{id}/records
pub async fn list_records(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    Query(query): Query<ReviewItemQuery>,
) -> ApiReply<super::dto::ReviewRecordListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        service::list_records(
            &mut conn,
            user_id.0,
            id,
            query.page.unwrap_or(1),
            query.page_size.unwrap_or(20),
        )
        .await,
        req_id,
    )
}

/// POST /reviews/{id}/pause
pub async fn pause(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<super::dto::ReviewItemDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::pause(&mut conn, user_id.0, id).await, req_id)
}

/// POST /reviews/{id}/resume
pub async fn resume(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<super::dto::ReviewItemDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::resume(&mut conn, user_id.0, id).await, req_id)
}

/// POST /reviews/{id}/archive
pub async fn archive(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<super::dto::ReviewItemDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::archive(&mut conn, user_id.0, id).await, req_id)
}

// ==================== Phase 2: 策略与延期 ====================

/// GET /review-policies
pub async fn list_policies(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<Vec<super::dto::ReviewPolicyDto>> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::list_policies(&mut conn, user_id.0).await, req_id)
}

/// PUT /review-policies
pub async fn upsert_policy(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(req): ApiJson<UpsertPolicyRequest>,
) -> ApiReply<super::dto::ReviewPolicyDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        service::upsert_policy(&mut conn, user_id.0, &req).await,
        req_id,
    )
}

/// POST /reviews/{id}/reschedule — 手动延期
pub async fn reschedule(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<RescheduleRequest>,
) -> ApiReply<super::dto::ReviewItemDto> {
    ApiReply(
        service::reschedule(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}

/// POST /reviews/{id}/accept-proposal — 接受重排建议
pub async fn accept_proposal(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<AcceptProposalRequest>,
) -> ApiReply<super::dto::ReviewItemDto> {
    ApiReply(
        service::accept_proposal(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}

/// GET /reviews/{id}/reschedule-history — 延期历史
pub async fn list_reschedule_history(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<Vec<super::dto::RescheduleHistoryDto>> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        service::list_reschedule_history(&mut conn, user_id.0, id).await,
        req_id,
    )
}

// ==================== Phase 3: 共享 ====================

/// POST /review-shares — 共享复习证据
pub async fn share(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(req): ApiJson<ShareReviewRequest>,
) -> ApiReply<super::dto::ReviewShareDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::share(&mut conn, user_id.0, &req).await, req_id)
}

/// GET /review-shares?target_project_content_id=xxx — 查共享记录
pub async fn list_shares(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> ApiReply<Vec<super::dto::ReviewShareDto>> {
    let target_id = query
        .get("target_project_content_id")
        .and_then(|s| Uuid::parse_str(s).ok())
        .unwrap_or_default();
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        service::list_shares(&mut conn, user_id.0, target_id).await,
        req_id,
    )
}
