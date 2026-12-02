//! 调度域 HTTP handler。

use axum::Extension;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::schedule::dto::{
    ActivityQuery, CreateScheduledActivityRequest, DailyGoalDto, DailyGoalListData,
    LinkSessionRequest, RangeQuery, ScheduledActivityDto, ScheduledActivityListData,
    ScheduledActivitySessionItem, ScheduledActivitySessionListData, UpdateScheduledActivityRequest,
    UpsertDailyGoalRequest,
};
use crate::modules::schedule::priority_dto::{
    PriorityListData, ScheduleSuggestionData, SuggestionQuery,
};
use crate::modules::schedule::{activity_service, goal_service, link_service, priority};
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

/// GET /daily-goals
pub async fn list_goals(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<RangeQuery>,
) -> ApiReply<DailyGoalListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        goal_service::list(&mut conn, user_id.0, &query).await,
        req_id,
    )
}

/// PUT /daily-goals/{date}
pub async fn upsert_goal(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(date): Path<String>,
    ApiJson(req): ApiJson<UpsertDailyGoalRequest>,
) -> ApiReply<DailyGoalDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        goal_service::upsert(&mut conn, user_id.0, &date, &req).await,
        req_id,
    )
}

/// GET /scheduled-activities
pub async fn list_activities(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<ActivityQuery>,
) -> ApiReply<ScheduledActivityListData> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        activity_service::list(&mut conn, user_id.0, &query).await,
        req_id,
    )
}

/// POST /scheduled-activities
pub async fn create_activity(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(req): ApiJson<CreateScheduledActivityRequest>,
) -> ApiReply<ScheduledActivityDto> {
    ApiReply(
        activity_service::create(&state.db, user_id.0, &req).await,
        req_id,
    )
}

/// GET /scheduled-activities/{id}
pub async fn fetch_activity(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<ScheduledActivityDto> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        activity_service::fetch(&mut conn, user_id.0, id).await,
        req_id,
    )
}

/// PATCH /scheduled-activities/{id}
pub async fn update_activity(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<UpdateScheduledActivityRequest>,
) -> ApiReply<ScheduledActivityDto> {
    ApiReply(
        activity_service::update(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}

/// DELETE /scheduled-activities/{id}
pub async fn delete_activity(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<()> {
    let mut conn = state.db.acquire().await.expect("db");
    ApiReply(
        activity_service::delete(&mut conn, user_id.0, id).await,
        req_id,
    )
}

/// GET /scheduled-activities/{id}/sessions
pub async fn list_activity_sessions(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> ApiReply<ScheduledActivitySessionListData> {
    ApiReply(link_service::list(&state.db, user_id.0, id).await, req_id)
}

/// POST /scheduled-activities/{id}/sessions
pub async fn link_activity_session(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<LinkSessionRequest>,
) -> ApiReply<ScheduledActivitySessionItem> {
    ApiReply(
        link_service::link(&state.db, user_id.0, id, &req).await,
        req_id,
    )
}

/// DELETE /scheduled-activities/{id}/sessions/{session_id}
pub async fn unlink_activity_session(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((id, session_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<()> {
    ApiReply(
        link_service::unlink(&state.db, user_id.0, id, session_id).await,
        req_id,
    )
}
/// GET /scheduling/priorities
pub async fn list_priorities(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<PriorityListData> {
    ApiReply(priority::list(&state.db, user_id.0).await, req_id)
}

/// GET /scheduling/suggestions?date=YYYY-MM-DD
pub async fn suggestions(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<SuggestionQuery>,
) -> ApiReply<ScheduleSuggestionData> {
    ApiReply(
        priority::suggestions(&state.db, user_id.0, query.date.as_deref()).await,
        req_id,
    )
}
