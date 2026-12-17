use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, patch, post};
use axum::{Extension, Json, Router};

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;

use super::super::model::{
    CreateChecklistItemRequest, CreateCheckpointRequest, CreateExamAttemptRequest,
    CreateGoalRequest, Goal, GoalCompletionResult, UpdateChecklistItemRequest,
    UpdateCheckpointRequest, UpdateGoalRequest,
};
use super::super::service;
use super::parse_path_id;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{project_id}/goals", post(create_goal))
        .route("/goals/{goal_id}", patch(update_goal))
        .route("/goals/{goal_id}/complete", post(complete_goal))
        .route("/goals/{goal_id}/reopen", post(reopen_goal))
        .route(
            "/goals/{goal_id}/checklist-items",
            post(create_checklist_item),
        )
        .route(
            "/checklist-items/{item_id}",
            patch(update_checklist_item).delete(delete_checklist_item),
        )
        .route("/goals/{goal_id}/exam-attempts", post(create_exam_attempt))
        .route("/exam-attempts/{attempt_id}", delete(delete_exam_attempt))
        .route("/goals/{goal_id}/checkpoints", post(create_checkpoint))
        .route(
            "/checkpoints/{checkpoint_id}",
            patch(update_checkpoint).delete(delete_checkpoint),
        )
}

async fn create_goal(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<CreateGoalRequest>,
) -> Result<(StatusCode, Json<Goal>), ApiError> {
    let project_id = parse_path_id(&project_id, "projectId", &request_id)?;
    let goal = service::create_goal(state.pool(), current_user.user.id, project_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(goal)))
}

async fn update_goal(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(goal_id): Path<String>,
    ApiJson(request): ApiJson<UpdateGoalRequest>,
) -> Result<Json<Goal>, ApiError> {
    let goal_id = parse_path_id(&goal_id, "goalId", &request_id)?;
    let goal = service::update_goal(state.pool(), current_user.user.id, goal_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(goal))
}

async fn complete_goal(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(goal_id): Path<String>,
) -> Result<Json<GoalCompletionResult>, ApiError> {
    let goal_id = parse_path_id(&goal_id, "goalId", &request_id)?;
    let result = service::complete_goal(state.pool(), current_user.user.id, goal_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn reopen_goal(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(goal_id): Path<String>,
) -> Result<Json<GoalCompletionResult>, ApiError> {
    let goal_id = parse_path_id(&goal_id, "goalId", &request_id)?;
    let result = service::reopen_goal(state.pool(), current_user.user.id, goal_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn create_checklist_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(goal_id): Path<String>,
    ApiJson(request): ApiJson<CreateChecklistItemRequest>,
) -> Result<(StatusCode, Json<Goal>), ApiError> {
    let goal_id = parse_path_id(&goal_id, "goalId", &request_id)?;
    let goal = service::create_checklist_item(state.pool(), current_user.user.id, goal_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(goal)))
}

async fn update_checklist_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(item_id): Path<String>,
    ApiJson(request): ApiJson<UpdateChecklistItemRequest>,
) -> Result<Json<Goal>, ApiError> {
    let item_id = parse_path_id(&item_id, "itemId", &request_id)?;
    let goal = service::update_checklist_item(state.pool(), current_user.user.id, item_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(goal))
}

async fn delete_checklist_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(item_id): Path<String>,
) -> Result<Json<Goal>, ApiError> {
    let item_id = parse_path_id(&item_id, "itemId", &request_id)?;
    let goal = service::delete_checklist_item(state.pool(), current_user.user.id, item_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(goal))
}

async fn create_exam_attempt(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(goal_id): Path<String>,
    ApiJson(request): ApiJson<CreateExamAttemptRequest>,
) -> Result<(StatusCode, Json<Goal>), ApiError> {
    let goal_id = parse_path_id(&goal_id, "goalId", &request_id)?;
    let goal = service::create_exam_attempt(state.pool(), current_user.user.id, goal_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(goal)))
}

async fn delete_exam_attempt(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(attempt_id): Path<String>,
) -> Result<Json<Goal>, ApiError> {
    let attempt_id = parse_path_id(&attempt_id, "attemptId", &request_id)?;
    let goal = service::delete_exam_attempt(state.pool(), current_user.user.id, attempt_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(goal))
}

async fn create_checkpoint(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(goal_id): Path<String>,
    ApiJson(request): ApiJson<CreateCheckpointRequest>,
) -> Result<(StatusCode, Json<Goal>), ApiError> {
    let goal_id = parse_path_id(&goal_id, "goalId", &request_id)?;
    let goal = service::create_checkpoint(state.pool(), current_user.user.id, goal_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(goal)))
}

async fn update_checkpoint(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(checkpoint_id): Path<String>,
    ApiJson(request): ApiJson<UpdateCheckpointRequest>,
) -> Result<Json<Goal>, ApiError> {
    let checkpoint_id = parse_path_id(&checkpoint_id, "checkpointId", &request_id)?;
    let goal =
        service::update_checkpoint(state.pool(), current_user.user.id, checkpoint_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(goal))
}

async fn delete_checkpoint(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(checkpoint_id): Path<String>,
) -> Result<Json<Goal>, ApiError> {
    let checkpoint_id = parse_path_id(&checkpoint_id, "checkpointId", &request_id)?;
    let goal = service::delete_checkpoint(state.pool(), current_user.user.id, checkpoint_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(goal))
}
