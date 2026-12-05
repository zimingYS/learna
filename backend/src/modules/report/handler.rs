//! 报表域 HTTP handler：三只读端点。

use axum::Extension;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::report::dto::{
    ContentAnalysisDto, DashboardDto, LifeAnalysisDto, PlanAnalysisDto, ProjectAnalysisDto,
    ReviewLoadDto,
};
use crate::modules::report::dto::{ContentAnalysisQuery, RangeQuery};
use crate::modules::report::service;
use crate::shared::types::UserId;
use crate::shared::{ApiReply, RequestId};

/// GET /analytics/dashboard
pub async fn dashboard(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<RangeQuery>,
) -> ApiReply<DashboardDto> {
    ApiReply(
        service::dashboard(&state.db, user_id.0, &query).await,
        req_id,
    )
}

/// GET /analytics/projects/{project_id}
pub async fn project_analysis(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    Query(query): Query<RangeQuery>,
) -> ApiReply<ProjectAnalysisDto> {
    ApiReply(
        service::project_analysis(&state.db, user_id.0, project_id, &query).await,
        req_id,
    )
}

/// GET /analytics/contents
pub async fn content_analysis(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<ContentAnalysisQuery>,
) -> ApiReply<ContentAnalysisDto> {
    ApiReply(
        service::content_analysis(&state.db, user_id.0, &query).await,
        req_id,
    )
}
/// GET /analytics/reviews
pub async fn review_load(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<ReviewLoadDto> {
    ApiReply(service::review_load(&state.db, user_id.0).await, req_id)
}
/// GET /analytics/plans
pub async fn plan_analysis(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<RangeQuery>,
) -> ApiReply<PlanAnalysisDto> {
    ApiReply(
        service::plan_analysis(&state.db, user_id.0, None, &query).await,
        req_id,
    )
}

/// GET /analytics/projects/{project_id}/plans
pub async fn project_plan_analysis(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    Query(query): Query<RangeQuery>,
) -> ApiReply<PlanAnalysisDto> {
    ApiReply(
        service::plan_analysis(&state.db, user_id.0, Some(project_id), &query).await,
        req_id,
    )
}
/// GET /analytics/life
pub async fn life_analysis(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<RangeQuery>,
) -> ApiReply<LifeAnalysisDto> {
    ApiReply(
        service::life_analysis(&state.db, user_id.0, &query).await,
        req_id,
    )
}
