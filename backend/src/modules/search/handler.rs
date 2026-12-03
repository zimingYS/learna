//! 全局搜索 HTTP 层。

use axum::Extension;
use axum::extract::{Query, State};

use crate::app_state::AppState;
use crate::modules::search::dto::{SearchQuery, SearchResultData};
use crate::modules::search::service;
use crate::shared::types::UserId;
use crate::shared::{ApiReply, RequestId};

pub async fn search(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<SearchQuery>,
) -> ApiReply<SearchResultData> {
    let limit = query.limit_per_kind();
    ApiReply(
        service::search(&state.db, user_id.0, &query.q, limit).await,
        req_id,
    )
}
