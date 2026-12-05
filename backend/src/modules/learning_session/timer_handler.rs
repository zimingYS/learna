//! 服务端学习计时器 HTTP 层。

use axum::Extension;
use axum::extract::{Path, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::learning_session::dto::{
    SessionDetailItem, SessionTimerFinishRequest, SessionTimerItem, SessionTimerStartRequest,
};
use crate::modules::learning_session::timer;
use crate::shared::{ApiJson, ApiReply, RequestId, UserId};

pub async fn current_timer(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<Option<SessionTimerItem>> {
    ApiReply(timer::current(&state.db, user_id.0).await, req_id)
}

pub async fn start_timer(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<SessionTimerStartRequest>,
) -> ApiReply<SessionTimerItem> {
    ApiReply(timer::start(&state.db, user_id.0, payload).await, req_id)
}

pub async fn pause_timer(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(timer_id): Path<Uuid>,
) -> ApiReply<SessionTimerItem> {
    ApiReply(timer::pause(&state.db, user_id.0, timer_id).await, req_id)
}

pub async fn resume_timer(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(timer_id): Path<Uuid>,
) -> ApiReply<SessionTimerItem> {
    ApiReply(timer::resume(&state.db, user_id.0, timer_id).await, req_id)
}

pub async fn finish_timer(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(timer_id): Path<Uuid>,
    ApiJson(payload): ApiJson<SessionTimerFinishRequest>,
) -> ApiReply<SessionDetailItem> {
    ApiReply(
        timer::finish(&state.db, user_id.0, timer_id, payload).await,
        req_id,
    )
}

pub async fn cancel_timer(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(timer_id): Path<Uuid>,
) -> ApiReply<()> {
    ApiReply(timer::cancel(&state.db, user_id.0, timer_id).await, req_id)
}
