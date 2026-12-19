use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use serde::Deserialize;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    AddQuestionAttemptRequest, CreateQuestionRequest, QaOverview, Question, ResolveQuestionRequest,
    UpdateQuestionMaterialsRequest,
};
use super::service;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuestionQuery {
    status: Option<String>,
    project_id: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/learning-questions",
            get(list_questions).post(create_question),
        )
        .route(
            "/learning-questions/{question_id}/attempts",
            post(add_attempt),
        )
        .route(
            "/learning-questions/{question_id}/materials",
            put(update_materials),
        )
        .route(
            "/learning-questions/{question_id}/resolve",
            post(resolve_question),
        )
        .route(
            "/learning-questions/{question_id}/reopen",
            post(reopen_question),
        )
}

async fn list_questions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<QuestionQuery>,
) -> Result<Json<QaOverview>, ApiError> {
    let project_id = match query.project_id.as_deref() {
        Some(raw) => Some(
            parse_uuid(raw, "projectId")
                .map_err(|error| error.into_api_error(request_id.as_str()))?,
        ),
        None => None,
    };
    let response = service::get_overview(
        state.pool(),
        current_user.user.id,
        query.status.as_deref(),
        project_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn create_question(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateQuestionRequest>,
) -> Result<(StatusCode, Json<Question>), ApiError> {
    let question = service::create_question(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(question)))
}

async fn add_attempt(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(question_id): Path<String>,
    ApiJson(request): ApiJson<AddQuestionAttemptRequest>,
) -> Result<Json<Question>, ApiError> {
    let question_id = parse_uuid(&question_id, "questionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let question =
        service::add_question_attempt(state.pool(), current_user.user.id, question_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(question))
}

async fn update_materials(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(question_id): Path<String>,
    ApiJson(request): ApiJson<UpdateQuestionMaterialsRequest>,
) -> Result<Json<Question>, ApiError> {
    let question_id = parse_uuid(&question_id, "questionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let question = service::update_question_materials(
        state.pool(),
        current_user.user.id,
        question_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(question))
}

async fn resolve_question(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(question_id): Path<String>,
    ApiJson(request): ApiJson<ResolveQuestionRequest>,
) -> Result<Json<Question>, ApiError> {
    let question_id = parse_uuid(&question_id, "questionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let question =
        service::resolve_question(state.pool(), current_user.user.id, question_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(question))
}

async fn reopen_question(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(question_id): Path<String>,
) -> Result<Json<Question>, ApiError> {
    let question_id = parse_uuid(&question_id, "questionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let question = service::reopen_question(state.pool(), current_user.user.id, question_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(question))
}
