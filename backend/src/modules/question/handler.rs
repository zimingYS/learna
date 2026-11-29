//! 题库域 HTTP handler。

use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::question::dto::{
    CreateQuestionRequest, CreateWrongQuestionRequest, QuestionDetailDto, QuestionListData,
    QuestionQuery, QuestionVersionListData, ReviewQuestionRequest, UpdateQuestionRequest,
    UpdateWrongQuestionRequest, WrongQuestionDto, WrongQuestionListData, WrongQuestionQuery,
};
use crate::modules::question::{service, wrong_question};
use crate::shared::types::UserId;
use crate::shared::{ApiReply, RequestId};

/// GET /questions
pub async fn list(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<QuestionQuery>,
) -> ApiReply<QuestionListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::list(&mut conn, user_id.0, &query).await, req_id)
}

/// POST /questions
pub async fn create(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Json(req): Json<CreateQuestionRequest>,
) -> ApiReply<QuestionDetailDto> {
    ApiReply(service::create(&state.db, user_id.0, &req).await, req_id)
}

/// GET /questions/{id}
pub async fn fetch(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<QuestionDetailDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::fetch(&mut conn, user_id.0, id).await, req_id)
}

/// PATCH /questions/{id}
pub async fn update(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateQuestionRequest>,
) -> ApiReply<QuestionDetailDto> {
    ApiReply(
        service::update(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}

/// DELETE /questions/{id}
pub async fn archive(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<QuestionDetailDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(service::archive(&mut conn, user_id.0, id).await, req_id)
}

/// GET /questions/{id}/versions
pub async fn list_versions(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<QuestionVersionListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        service::list_versions(&mut conn, user_id.0, id).await,
        req_id,
    )
}

/// POST /questions/{id}/review
pub async fn review(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    Json(req): Json<ReviewQuestionRequest>,
) -> ApiReply<QuestionDetailDto> {
    ApiReply(
        service::review(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}
/// GET /wrong-questions
pub async fn list_wrong_questions(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<WrongQuestionQuery>,
) -> ApiReply<WrongQuestionListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        wrong_question::list(&mut conn, user_id.0, &query).await,
        req_id,
    )
}

/// POST /wrong-questions
pub async fn create_wrong_question(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Json(req): Json<CreateWrongQuestionRequest>,
) -> ApiReply<WrongQuestionDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        wrong_question::create(&mut conn, user_id.0, &req).await,
        req_id,
    )
}

/// PATCH /wrong-questions/{id}
pub async fn update_wrong_question(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateWrongQuestionRequest>,
) -> ApiReply<WrongQuestionDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        wrong_question::update(&mut conn, user_id.0, id, &req).await,
        req_id,
    )
}
