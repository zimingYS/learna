//! 提案 HTTP handler。

use axum::Extension;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::plan_change::dto::{
    ProposalItem, ProposalListData, ProposalQuery, ProposeRequest, ProposeResult,
};
use crate::modules::plan_change::service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

/// POST /ai/plans/propose
pub async fn propose(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(req): ApiJson<ProposeRequest>,
) -> ApiReply<ProposeResult> {
    ApiReply(service::generate(&state, user_id.0, &req).await, req_id)
}

/// GET /proposals
pub async fn list(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<ProposalQuery>,
) -> ApiReply<ProposalListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::list(&mut conn, user_id.0, &query).await, req_id)
}

/// GET /proposals/{id}
pub async fn fetch(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<ProposalItem> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::fetch(&mut conn, user_id.0, id).await, req_id)
}

/// POST /proposals/{id}/accept
pub async fn accept(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<ProposalItem> {
    ApiReply(
        service::accept(&state.db, user_id.0, id, req_id.as_str()).await,
        req_id,
    )
}

/// POST /proposals/{id}/reject
pub async fn reject(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<ProposalItem> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::reject(&mut conn, user_id.0, id).await, req_id)
}
