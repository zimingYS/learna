use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::modules::projects::GoalKnowledgePoint;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    AddEvidenceRequest, CreateKnowledgePointRequest, EvidenceResponse, InvalidateEvidenceRequest,
    KnowledgePoint, KnowledgePointList, LinkKnowledgePointRequest, MasteryView, ProjectMasteryView,
    SetGoalKnowledgePointsRequest, UpdateKnowledgePointRequest,
};
use super::service;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/knowledge-points",
            get(list_knowledge_points).post(create_knowledge_point),
        )
        .route(
            "/knowledge-points/{knowledge_point_id}",
            axum::routing::patch(update_knowledge_point).delete(delete_knowledge_point),
        )
        .route("/mastery", get(list_mastery))
        .route(
            "/knowledge-points/{knowledge_point_id}/evidence",
            post(add_evidence),
        )
        .route(
            "/mastery/evidence/{evidence_id}/confirm",
            post(confirm_evidence),
        )
        .route(
            "/mastery/evidence/{evidence_id}/invalidate",
            post(invalidate_evidence),
        )
        .route("/projects/{project_id}/mastery", get(project_mastery))
        .route(
            "/projects/{project_id}/knowledge-points",
            post(link_project_knowledge_point),
        )
        .route(
            "/projects/{project_id}/knowledge-points/{knowledge_point_id}",
            axum::routing::delete(unlink_project_knowledge_point),
        )
        .route(
            "/goals/{goal_id}/knowledge-points",
            put(set_goal_knowledge_points),
        )
}

async fn list_knowledge_points(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<KnowledgePointList>, ApiError> {
    let result = service::list_knowledge_points(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn create_knowledge_point(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateKnowledgePointRequest>,
) -> Result<(StatusCode, Json<KnowledgePoint>), ApiError> {
    let result = service::create_knowledge_point(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn update_knowledge_point(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(knowledge_point_id): Path<String>,
    ApiJson(request): ApiJson<UpdateKnowledgePointRequest>,
) -> Result<Json<KnowledgePoint>, ApiError> {
    let knowledge_point_id = parse_uuid(&knowledge_point_id, "knowledgePointId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::update_knowledge_point(
        state.pool(),
        current_user.user.id,
        knowledge_point_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn delete_knowledge_point(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(knowledge_point_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let knowledge_point_id = parse_uuid(&knowledge_point_id, "knowledgePointId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_knowledge_point(state.pool(), current_user.user.id, knowledge_point_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_mastery(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<Vec<MasteryView>>, ApiError> {
    let result = service::list_mastery(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn add_evidence(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(knowledge_point_id): Path<String>,
    ApiJson(request): ApiJson<AddEvidenceRequest>,
) -> Result<(StatusCode, Json<EvidenceResponse>), ApiError> {
    let knowledge_point_id = parse_uuid(&knowledge_point_id, "knowledgePointId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::add_evidence(
        state.pool(),
        current_user.user.id,
        knowledge_point_id,
        request,
        &current_user.user.timezone,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn confirm_evidence(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(evidence_id): Path<String>,
) -> Result<Json<EvidenceResponse>, ApiError> {
    let evidence_id = parse_uuid(&evidence_id, "evidenceId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::confirm_evidence(
        state.pool(),
        current_user.user.id,
        evidence_id,
        &current_user.user.timezone,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn invalidate_evidence(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(evidence_id): Path<String>,
    ApiJson(request): ApiJson<InvalidateEvidenceRequest>,
) -> Result<Json<EvidenceResponse>, ApiError> {
    let evidence_id = parse_uuid(&evidence_id, "evidenceId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::invalidate_evidence(
        state.pool(),
        current_user.user.id,
        evidence_id,
        request,
        &current_user.user.timezone,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn project_mastery(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<ProjectMasteryView>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::project_mastery(
        state.pool(),
        current_user.user.id,
        project_id,
        &current_user.user.timezone,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}

async fn link_project_knowledge_point(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<LinkKnowledgePointRequest>,
) -> Result<StatusCode, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::link_project_knowledge_point(state.pool(), current_user.user.id, project_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn unlink_project_knowledge_point(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, knowledge_point_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let knowledge_point_id = parse_uuid(&knowledge_point_id, "knowledgePointId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::unlink_project_knowledge_point(
        state.pool(),
        current_user.user.id,
        project_id,
        knowledge_point_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn set_goal_knowledge_points(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(goal_id): Path<String>,
    ApiJson(request): ApiJson<SetGoalKnowledgePointsRequest>,
) -> Result<Json<Vec<GoalKnowledgePoint>>, ApiError> {
    let goal_id = parse_uuid(&goal_id, "goalId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let result = service::set_goal_knowledge_points(
        state.pool(),
        current_user.user.id,
        goal_id,
        request,
        &current_user.user.timezone,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}
