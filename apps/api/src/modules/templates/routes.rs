use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use uuid::Uuid;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::modules::projects::ProjectDetail;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    CreateProjectFromTemplateRequest, CreateTemplateRequest, TemplateDetail, TemplateList,
    UpdateTemplateRequest,
};
use super::service;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/templates", get(list_templates).post(create_template))
        .route(
            "/templates/{template_id}",
            get(get_template)
                .patch(update_template)
                .delete(delete_template),
        )
        .route(
            "/projects/from-template",
            post(create_project_from_template),
        )
}

async fn list_templates(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<TemplateList>, ApiError> {
    let templates = service::list_templates(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(templates))
}

async fn create_template(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateTemplateRequest>,
) -> Result<(StatusCode, Json<TemplateDetail>), ApiError> {
    let template = service::create_template(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(template)))
}

async fn get_template(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(template_id): Path<String>,
) -> Result<Json<TemplateDetail>, ApiError> {
    let template_id = parse_path_id(&template_id, &request_id)?;
    let template = service::get_template(state.pool(), current_user.user.id, template_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(template))
}

async fn update_template(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(template_id): Path<String>,
    ApiJson(request): ApiJson<UpdateTemplateRequest>,
) -> Result<Json<TemplateDetail>, ApiError> {
    let template_id = parse_path_id(&template_id, &request_id)?;
    let template =
        service::update_template(state.pool(), current_user.user.id, template_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(template))
}

async fn delete_template(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(template_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let template_id = parse_path_id(&template_id, &request_id)?;
    service::delete_template(state.pool(), current_user.user.id, template_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_project_from_template(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateProjectFromTemplateRequest>,
) -> Result<(StatusCode, Json<ProjectDetail>), ApiError> {
    let project = service::create_project_from_template(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(project)))
}

fn parse_path_id(raw: &str, request_id: &RequestId) -> Result<Uuid, ApiError> {
    parse_uuid(raw, "templateId").map_err(|error| error.into_api_error(request_id.as_str()))
}
