use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Extension, Json, Router};

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;

use super::super::model::{
    CreateTaskRequest, SplitTaskRequest, SplitTaskResponse, Task, UpdateTaskRequest,
};
use super::super::service;
use super::parse_path_id;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{project_id}/tasks", post(create_task))
        .route("/tasks/{task_id}", axum::routing::patch(update_task))
        .route("/tasks/{task_id}/split", post(split_task))
}

async fn create_task(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<CreateTaskRequest>,
) -> Result<(StatusCode, Json<Task>), ApiError> {
    let project_id = parse_path_id(&project_id, "projectId", &request_id)?;
    let task = service::create_task(state.pool(), current_user.user.id, project_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(task)))
}

async fn update_task(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(task_id): Path<String>,
    ApiJson(request): ApiJson<UpdateTaskRequest>,
) -> Result<Json<Task>, ApiError> {
    let task_id = parse_path_id(&task_id, "taskId", &request_id)?;
    let task = service::update_task(state.pool(), current_user.user.id, task_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(task))
}

async fn split_task(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(task_id): Path<String>,
    ApiJson(request): ApiJson<SplitTaskRequest>,
) -> Result<Json<SplitTaskResponse>, ApiError> {
    let task_id = parse_path_id(&task_id, "taskId", &request_id)?;
    let response = service::split_task(state.pool(), current_user.user.id, task_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}
