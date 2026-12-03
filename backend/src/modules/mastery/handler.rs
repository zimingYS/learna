//! M06 掌握度评价 HTTP 层。

use axum::Extension;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::mastery::dto::{
    AssessmentItem, AssessmentListData, AssessmentQuery, CreateAssessmentRequest, RejectRequest,
    SuggestRequest, SuggestionData,
};
use crate::modules::mastery::overall_dto::{
    OverallMasteryDetailData, OverallMasteryItem, OverallMasteryListData, OverallMasteryQuery,
};
use crate::modules::mastery::{overall, service};
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

pub async fn list_assessments(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<AssessmentQuery>,
) -> ApiReply<AssessmentListData> {
    ApiReply(service::list(&state.db, user_id.0, query).await, req_id)
}

pub async fn create_assessment(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<CreateAssessmentRequest>,
) -> ApiReply<AssessmentItem> {
    ApiReply(service::create(&state.db, user_id.0, payload).await, req_id)
}

pub async fn detail_assessment(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(assessment_id): Path<Uuid>,
) -> ApiReply<AssessmentItem> {
    ApiReply(
        service::detail(&state.db, user_id.0, assessment_id).await,
        req_id,
    )
}

pub async fn confirm_assessment(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(assessment_id): Path<Uuid>,
) -> ApiReply<AssessmentItem> {
    ApiReply(
        service::confirm(&state.db, user_id.0, assessment_id).await,
        req_id,
    )
}

pub async fn create_system_evaluation(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<SuggestRequest>,
) -> ApiReply<SuggestionData> {
    ApiReply(
        service::evaluate_system(&state.db, user_id.0, payload).await,
        req_id,
    )
}

pub async fn create_ai_suggestion(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<SuggestRequest>,
) -> ApiReply<SuggestionData> {
    ApiReply(
        service::evaluate_ai(&state, user_id.0, payload).await,
        req_id,
    )
}

pub async fn list_overall_mastery(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<OverallMasteryQuery>,
) -> ApiReply<OverallMasteryListData> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100);
    let offset = (page - 1) * page_size;

    ApiReply(
        overall::list(&state.db, user_id.0, &query, page_size, offset).await,
        req_id,
    )
}

pub async fn detail_overall_mastery(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(content_id): Path<Uuid>,
) -> ApiReply<OverallMasteryDetailData> {
    ApiReply(
        overall::detail(&state.db, user_id.0, content_id).await,
        req_id,
    )
}

pub async fn evaluate_overall_mastery(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(content_id): Path<Uuid>,
) -> ApiReply<OverallMasteryItem> {
    ApiReply(
        overall::evaluate(&state.db, user_id.0, content_id).await,
        req_id,
    )
}

/// 拒绝：理由可选——请求体可以整个省略（`Option<ApiJson<_>>`），空体等价于「无理由拒绝」
pub async fn reject_assessment(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(assessment_id): Path<Uuid>,
    payload: Option<ApiJson<RejectRequest>>,
) -> ApiReply<AssessmentItem> {
    let payload = payload
        .map(|ApiJson(p)| p)
        .unwrap_or(RejectRequest { reason: None });
    ApiReply(
        service::reject(&state.db, user_id.0, assessment_id, payload).await,
        req_id,
    )
}
