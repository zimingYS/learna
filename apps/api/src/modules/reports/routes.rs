use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Extension, Json, Router};

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{CreateReportRequest, ReportList, ReportSettings, UpdateReportSettingsRequest};
use super::service;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{project_id}/reports",
            get(list_reports).post(generate_report),
        )
        .route(
            "/projects/{project_id}/reports/{report_id}",
            get(get_report),
        )
        .route(
            "/projects/{project_id}/report-settings",
            get(get_settings).put(update_settings),
        )
}

async fn list_reports(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<ReportList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let reports = service::list_reports(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(reports))
}

async fn get_report(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, report_id)): Path<(String, String)>,
) -> Result<Json<super::model::AnalysisReport>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let report_id = parse_uuid(&report_id, "reportId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let report = service::get_report(state.pool(), current_user.user.id, project_id, report_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(report))
}

async fn generate_report(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<CreateReportRequest>,
) -> Result<(StatusCode, Json<super::model::AnalysisReport>), ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let report = service::generate_report(
        state.pool(),
        &state.config().ai,
        current_user.user.id,
        &current_user.user.timezone,
        project_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(report)))
}

async fn get_settings(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<ReportSettings>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let settings = service::get_settings(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(settings))
}

async fn update_settings(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<UpdateReportSettingsRequest>,
) -> Result<Json<ReportSettings>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let settings =
        service::update_settings(state.pool(), current_user.user.id, project_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(settings))
}
