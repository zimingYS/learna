//! 练习域 HTTP handler。

use axum::Extension;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::practice::dto::{
    GradeAnswerRequest, GradeAnswerResultDto, PracticeResultData, PracticeSessionDto,
    PracticeSessionListData, PracticeSessionQuery, PracticeStartData, StartPracticeRequest,
    SubmitAnswerRequest, SubmitAnswerResultDto,
};
use crate::modules::practice::service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

/// GET /practice-sessions
pub async fn list(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<PracticeSessionQuery>,
) -> ApiReply<PracticeSessionListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::list(&mut conn, user_id.0, &query).await, req_id)
}

/// POST /practice-sessions
pub async fn start(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(req): ApiJson<StartPracticeRequest>,
) -> ApiReply<PracticeStartData> {
    ApiReply(service::start(&state.db, user_id.0, &req).await, req_id)
}

/// GET /practice-sessions/{id}
pub async fn fetch(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<PracticeResultData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        service::fetch_result(&mut conn, user_id.0, id).await,
        req_id,
    )
}

/// POST /practice-sessions/{id}/answers
pub async fn submit_answer(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<SubmitAnswerRequest>,
) -> ApiReply<SubmitAnswerResultDto> {
    ApiReply(
        service::submit_answer(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}

/// POST /practice-sessions/{id}/submit
pub async fn submit(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<PracticeSessionDto> {
    ApiReply(service::submit(&state.db, user_id.0, id).await, req_id)
}
/// POST /practice-sessions/{id}/abandon
pub async fn abandon(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<PracticeSessionDto> {
    ApiReply(service::abandon(&state.db, user_id.0, id).await, req_id)
}

/// POST /practice-sessions/{id}/answers/{question_id}/grade
pub async fn grade_answer(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((id, question_id)): Path<(Uuid, Uuid)>,
    ApiJson(req): ApiJson<GradeAnswerRequest>,
) -> ApiReply<GradeAnswerResultDto> {
    ApiReply(
        service::grade_answer(&state.db, user_id.0, id, question_id, &req).await,
        req_id,
    )
}
