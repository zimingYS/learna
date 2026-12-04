//! 项目最终成果（ProjectOutcome）HTTP 层。

use axum::Extension;
use axum::extract::{Path, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::project::outcome_dto::{
    CreateProjectOutcomeRequest, ProjectOutcomeItem, ProjectOutcomeListData,
    UpdateProjectOutcomeRequest,
};
use crate::modules::project::outcome_service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

/// 列出项目全部最终成果
pub async fn list(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
) -> ApiReply<ProjectOutcomeListData> {
    ApiReply(
        outcome_service::list(&state.db, user_id.0, project_id).await,
        req_id,
    )
}

/// 创建最终成果
pub async fn create(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    ApiJson(payload): ApiJson<CreateProjectOutcomeRequest>,
) -> ApiReply<ProjectOutcomeItem> {
    ApiReply(
        outcome_service::create(&state.db, user_id.0, project_id, payload).await,
        req_id,
    )
}

/// 更新最终成果
pub async fn update(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, outcome_id)): Path<(Uuid, Uuid)>,
    ApiJson(payload): ApiJson<UpdateProjectOutcomeRequest>,
) -> ApiReply<ProjectOutcomeItem> {
    ApiReply(
        outcome_service::update(&state.db, user_id.0, project_id, outcome_id, payload).await,
        req_id,
    )
}

/// 删除最终成果
pub async fn delete(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, outcome_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<()> {
    ApiReply(
        outcome_service::delete(&state.db, user_id.0, project_id, outcome_id).await,
        req_id,
    )
}
