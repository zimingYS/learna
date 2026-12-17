use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Extension, Json, Router};
use serde::Deserialize;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;

use super::super::model::{
    CreateProjectRequest, Project, ProjectDetail, ProjectList, UpdateProjectRequest,
};
use super::super::service;
use super::parse_path_id;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListProjectsQuery {
    status: Option<String>,
}

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/projects", get(list_projects).post(create_project))
        .route(
            "/projects/{project_id}",
            get(get_project).patch(update_project),
        )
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
