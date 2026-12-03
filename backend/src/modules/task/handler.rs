//! M04 任务 HTTP 层。

use axum::Extension;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::task::dto::{
    CreateTaskContentRequest, CreateTaskDependencyRequest, CreateTaskRequest, TaskContentItem,
    TaskContentListData, TaskDependencyItem, TaskDependencyListData, TaskItem, TaskListData,
    TaskQuery, TaskSummaryListData, TaskSummaryQuery, UpdateTaskRequest,
};
use crate::modules::task::service;
use crate::modules::task::task_content;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

pub async fn list(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    Query(query): Query<TaskQuery>,
) -> ApiReply<TaskListData> {
    let (limit, offset) = query.window();
    ApiReply(
        service::list(&state.db, user_id.0, project_id, &query, limit, offset).await,
        req_id,
    )
}

pub async fn create(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    ApiJson(payload): ApiJson<CreateTaskRequest>,
) -> ApiReply<TaskItem> {
    ApiReply(
        service::create(&state.db, user_id.0, project_id, payload).await,
        req_id,
    )
}

pub async fn detail(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, task_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<TaskItem> {
    ApiReply(
        service::detail(&state.db, user_id.0, project_id, task_id).await,
        req_id,
    )
}

pub async fn update(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, task_id)): Path<(Uuid, Uuid)>,
    ApiJson(payload): ApiJson<UpdateTaskRequest>,
) -> ApiReply<TaskItem> {
    ApiReply(
        service::update(&state.db, user_id.0, project_id, task_id, payload).await,
        req_id,
    )
}

pub async fn delete(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, task_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<()> {
    ApiReply(
        service::delete(&state.db, user_id.0, project_id, task_id).await,
        req_id,
    )
}

pub async fn list_dependencies(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, task_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<TaskDependencyListData> {
    ApiReply(
        service::list_dependencies(&state.db, user_id.0, project_id, task_id).await,
        req_id,
    )
}

pub async fn create_dependency(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, task_id)): Path<(Uuid, Uuid)>,
    ApiJson(payload): ApiJson<CreateTaskDependencyRequest>,
) -> ApiReply<TaskDependencyItem> {
    ApiReply(
        service::create_dependency(&state.db, user_id.0, project_id, task_id, payload).await,
        req_id,
    )
}

pub async fn delete_dependency(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, task_id, depends_on_task_id)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiReply<()> {
    ApiReply(
        service::delete_dependency(
            &state.db,
            user_id.0,
            project_id,
            task_id,
            depends_on_task_id,
        )
        .await,
        req_id,
    )
}
pub async fn list_contents(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, task_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<TaskContentListData> {
    ApiReply(
        task_content::list(&state.db, user_id.0, project_id, task_id).await,
        req_id,
    )
}

pub async fn create_content(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, task_id)): Path<(Uuid, Uuid)>,
    ApiJson(payload): ApiJson<CreateTaskContentRequest>,
) -> ApiReply<TaskContentItem> {
    ApiReply(
        task_content::create(&state.db, user_id.0, project_id, task_id, payload).await,
        req_id,
    )
}

pub async fn delete_content(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, task_id, project_content_id)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiReply<()> {
    ApiReply(
        task_content::delete(
            &state.db,
            user_id.0,
            project_id,
            task_id,
            project_content_id,
        )
        .await,
        req_id,
    )
}
pub async fn summaries(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<TaskSummaryQuery>,
) -> ApiReply<TaskSummaryListData> {
    ApiReply(
        service::summaries(&state.db, user_id.0, payload.project_ids).await,
        req_id,
    )
}
