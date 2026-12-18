use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use uuid::Uuid;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::{ApiError, ServiceError};
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    AttemptRequest, AttemptResponse, Card, CreateCardRequest, CreateQuestionRequest,
    ExportResponse, ImportPreview, ImportQuestionsRequest, ProjectReviewSettings, QuestionDetail,
    QuestionList, ReviewCatchupResponse, ReviewQueueResponse, ReviewSettings,
    UpdateProjectReviewSettingsRequest, UpdateQuestionRequest, UpdateReviewSettingsRequest,
    UpdateWrongQuestionRequest, WrongQuestion, WrongQuestionList,
};
use super::service;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuestionQuery {
    project_id: Option<String>,
    knowledge_point_id: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProjectQuery {
    project_id: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WrongQuery {
    status: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExportQuery {
    format: Option<String>,
    project_id: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/questions", get(list_questions).post(create_question))
        .route(
            "/questions/{question_id}",
            get(get_question)
                .patch(update_question)
                .delete(delete_question),
        )
        .route("/questions/{question_id}/attempts", post(attempt_question))
        .route("/questions/export", get(export_questions))
        .route("/questions/import", post(import_questions))
        .route("/cards", get(list_cards).post(create_card))
        .route("/cards/{card_id}", axum::routing::delete(delete_card))
        .route("/reviews/queue", get(review_queue))
        .route("/reviews/catchup", get(review_catchup))
        .route(
            "/reviews/settings",
            get(get_review_settings).put(update_review_settings),
        )
        .route(
            "/projects/{project_id}/review-settings",
            get(get_project_review_settings).put(update_project_review_settings),
        )
        .route("/wrong-questions", get(list_wrong_questions))
        .route(
            "/wrong-questions/{question_id}",
            patch(update_wrong_question),
        )
}

fn optional_uuid(
    raw: Option<&str>,
    field: &str,
    request_id: &RequestId,
) -> Result<Option<Uuid>, ApiError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => parse_uuid(value, field)
            .map(Some)
            .map_err(|error| error.into_api_error(request_id.as_str())),
        None => Ok(None),
    }
}

async fn list_questions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<QuestionQuery>,
) -> Result<Json<QuestionList>, ApiError> {
    let project_id = optional_uuid(query.project_id.as_deref(), "projectId", &request_id)?;
    let kp_id = optional_uuid(
        query.knowledge_point_id.as_deref(),
        "knowledgePointId",
        &request_id,
    )?;
    let result = service::list_questions(state.pool(), current_user.user.id, project_id, kp_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn get_question(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(question_id): Path<String>,
) -> Result<Json<QuestionDetail>, ApiError> {
    let question_id = parse_uuid(&question_id, "questionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::get_question(state.pool(), current_user.user.id, question_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn create_question(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateQuestionRequest>,
) -> Result<(StatusCode, Json<QuestionDetail>), ApiError> {
    let result = service::create_question(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn update_question(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(question_id): Path<String>,
    ApiJson(request): ApiJson<UpdateQuestionRequest>,
) -> Result<Json<QuestionDetail>, ApiError> {
    let question_id = parse_uuid(&question_id, "questionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::update_question(state.pool(), current_user.user.id, question_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn delete_question(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(question_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let question_id = parse_uuid(&question_id, "questionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_question(state.pool(), current_user.user.id, question_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn attempt_question(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(question_id): Path<String>,
    ApiJson(request): ApiJson<AttemptRequest>,
) -> Result<(StatusCode, Json<AttemptResponse>), ApiError> {
    let question_id = parse_uuid(&question_id, "questionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::attempt_question(
        state.pool(),
        current_user.user.id,
        question_id,
        request,
        &current_user.user.timezone,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn export_questions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<ExportQuery>,
) -> Result<Json<ExportResponse>, ApiError> {
    let project_id = optional_uuid(query.project_id.as_deref(), "projectId", &request_id)?;
    let format = query.format.unwrap_or_else(|| "json".to_owned());
    if !matches!(format.as_str(), "json" | "csv") {
        return Err(
            ServiceError::validation("format", "导出格式只支持 json 或 csv")
                .into_api_error(request_id.as_str()),
        );
    }
    let result = service::export_questions(state.pool(), current_user.user.id, &format, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn import_questions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<ImportQuestionsRequest>,
) -> Result<Json<ImportPreview>, ApiError> {
    let result = service::import_questions(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn list_cards(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<ProjectQuery>,
) -> Result<Json<Vec<Card>>, ApiError> {
    let project_id = optional_uuid(query.project_id.as_deref(), "projectId", &request_id)?;
    let result = service::list_cards(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn create_card(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateCardRequest>,
) -> Result<(StatusCode, Json<Card>), ApiError> {
    let result = service::create_card(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn delete_card(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(card_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let card_id = parse_uuid(&card_id, "cardId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_card(state.pool(), current_user.user.id, card_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn review_queue(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<ProjectQuery>,
) -> Result<Json<ReviewQueueResponse>, ApiError> {
    let project_id = optional_uuid(query.project_id.as_deref(), "projectId", &request_id)?;
    let result = service::review_queue(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        project_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn review_catchup(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<ReviewCatchupResponse>, ApiError> {
    let result = service::review_catchup(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn get_review_settings(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<ReviewSettings>, ApiError> {
    let result = service::get_review_settings(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn update_review_settings(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<UpdateReviewSettingsRequest>,
) -> Result<Json<ReviewSettings>, ApiError> {
    let result = service::update_review_settings(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn get_project_review_settings(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<ProjectReviewSettings>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result =
        service::get_project_review_settings(state.pool(), current_user.user.id, project_id)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn update_project_review_settings(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<UpdateProjectReviewSettingsRequest>,
) -> Result<Json<ProjectReviewSettings>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::update_project_review_settings(
        state.pool(),
        current_user.user.id,
        project_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn list_wrong_questions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<WrongQuery>,
) -> Result<Json<WrongQuestionList>, ApiError> {
    let result =
        service::list_wrong_questions(state.pool(), current_user.user.id, query.status.as_deref())
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn update_wrong_question(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(question_id): Path<String>,
    ApiJson(request): ApiJson<UpdateWrongQuestionRequest>,
) -> Result<Json<WrongQuestion>, ApiError> {
    let question_id = parse_uuid(&question_id, "questionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result =
        service::update_wrong_question(state.pool(), current_user.user.id, question_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}
