use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use uuid::Uuid;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    CreateGoalRequest, CreateProjectRequest, CreateTaskRequest, Goal, Project, ProjectDetail,
    ProjectList, Task, UpdateGoalRequest, UpdateProjectRequest, UpdateTaskRequest,
};
use super::service;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListProjectsQuery {
    status: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects", get(list_projects).post(create_project))
        .route(
            "/projects/{project_id}",
            get(get_project).patch(update_project),
        )
        .route("/projects/{project_id}/goals", post(create_goal))
        .route("/goals/{goal_id}", patch(update_goal))
        .route("/projects/{project_id}/tasks", post(create_task))
        .route("/tasks/{task_id}", patch(update_task))
}

fn parse_path_id(raw: &str, field: &str, request_id: &RequestId) -> Result<Uuid, ApiError> {
    parse_uuid(raw, field).map_err(|error| error.into_api_error(request_id.as_str()))
}

async fn list_projects(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<ListProjectsQuery>,
) -> Result<Json<ProjectList>, ApiError> {
    let items = service::list_projects(state.pool(), current_user.user.id, query.status.as_deref())
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(ProjectList { items }))
}

async fn create_project(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateProjectRequest>,
) -> Result<(StatusCode, Json<Project>), ApiError> {
    let project = service::create_project(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(project)))
}

async fn get_project(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<ProjectDetail>, ApiError> {
    let project_id = parse_path_id(&project_id, "projectId", &request_id)?;
    let detail = service::get_project_detail(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(detail))
}

async fn update_project(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<UpdateProjectRequest>,
) -> Result<Json<Project>, ApiError> {
    let project_id = parse_path_id(&project_id, "projectId", &request_id)?;
    let project = service::update_project(state.pool(), current_user.user.id, project_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(project))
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
