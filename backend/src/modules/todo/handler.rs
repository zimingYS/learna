//! M13 待办 HTTP 层。

use axum::Extension;
use axum::extract::{Path, Query, State};
use chrono::Utc;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::todo::dto::{
    CreateTodoRequest, TodoItem, TodoListData, TodoQuery, UpdateTodoRequest,
};
use crate::modules::todo::service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

pub async fn list(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<TodoQuery>,
) -> ApiReply<TodoListData> {
    let (limit, offset) = query.window();
    // 前端传业务时区的今天；缺省用服务端 UTC 日期兜底
    let today = query.today.unwrap_or_else(|| Utc::now().date_naive());
    ApiReply(
        service::list(&state.db, user_id.0, &query, today, limit, offset).await,
        req_id,
    )
}

pub async fn create(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<CreateTodoRequest>,
) -> ApiReply<TodoItem> {
    ApiReply(service::create(&state.db, user_id.0, payload).await, req_id)
}

pub async fn update(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(todo_id): Path<Uuid>,
    ApiJson(payload): ApiJson<UpdateTodoRequest>,
) -> ApiReply<TodoItem> {
    ApiReply(
        service::update(&state.db, user_id.0, todo_id, payload).await,
        req_id,
    )
}

pub async fn delete(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(todo_id): Path<Uuid>,
) -> ApiReply<()> {
    ApiReply(service::delete(&state.db, user_id.0, todo_id).await, req_id)
}
