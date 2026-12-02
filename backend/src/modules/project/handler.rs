//! M02 学习项目的 HTTP 层：只做提取器与响应封装，不含业务分支。

use axum::Extension;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::project::dto::{
    CreateProjectRequest, ExtendDeadlineRequest, ProjectItem, ProjectListData, ProjectQuery,
    PurgeProjectRequest, UpdateProjectRequest,
};
use crate::modules::project::rules::ProjectAction;
use crate::modules::project::scheduling_dto::{
    CommitmentRuleItem, CommitmentRuleListData, CommitmentRuleQuery, CommitmentStatusData,
    CreateCommitmentRuleRequest, CreatePriorityOverrideRequest, PriorityOverrideListData,
    PriorityOverrideQuery, PriorityOverrideResult, ProjectEventListData, ProjectEventQuery,
    UpdateCommitmentRuleRequest, UpdatePriorityOverrideRequest,
};
use crate::modules::project::{commitment, delete as delete_service, event, priority, service};
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

/// 项目列表
pub async fn list(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<ProjectQuery>,
) -> ApiReply<ProjectListData> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(10).clamp(1, 100);
    let offset = (page - 1) * page_size;

    ApiReply(
        service::list(&state.db, user_id.0, &query, page_size, offset).await,
        req_id,
    )
}

/// 创建项目
pub async fn create(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<CreateProjectRequest>,
) -> ApiReply<ProjectItem> {
    ApiReply(service::create(&state.db, user_id.0, payload).await, req_id)
}

/// 项目详情
pub async fn detail(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
) -> ApiReply<ProjectItem> {
    ApiReply(
        service::detail(&state.db, user_id.0, project_id).await,
        req_id,
    )
}

/// 部分更新
pub async fn update(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    ApiJson(payload): ApiJson<UpdateProjectRequest>,
) -> ApiReply<ProjectItem> {
    ApiReply(
        service::update(&state.db, user_id.0, project_id, payload).await,
        req_id,
    )
}

/// 删除草稿项目
pub async fn delete(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
) -> ApiReply<()> {
    ApiReply(
        delete_service::delete_draft(&state.db, user_id.0, project_id).await,
        req_id,
    )
}

/// 强制删除
pub async fn purge(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    ApiJson(payload): ApiJson<PurgeProjectRequest>,
) -> ApiReply<()> {
    ApiReply(
        delete_service::purge(&state.db, user_id.0, project_id, payload, req_id.as_str()).await,
        req_id,
    )
}

/// 修改 fixed 截止日期
pub async fn extend_deadline(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    ApiJson(payload): ApiJson<ExtendDeadlineRequest>,
) -> ApiReply<ProjectItem> {
    ApiReply(
        service::extend_deadline(&state.db, user_id.0, project_id, payload, req_id.as_str()).await,
        req_id,
    )
}

/// 六个生命周期动作：共用同一段编排，差异只在动作枚举
macro_rules! action_handler {
    ($name:ident, $action:expr) => {
        pub async fn $name(
            State(state): State<AppState>,
            Extension(user_id): Extension<UserId>,
            Extension(req_id): Extension<RequestId>,
            Path(project_id): Path<Uuid>,
        ) -> ApiReply<ProjectItem> {
            ApiReply(
                service::apply_action(&state.db, user_id.0, project_id, $action).await,
                req_id,
            )
        }
    };
}

action_handler!(activate, ProjectAction::Activate);
action_handler!(pause, ProjectAction::Pause);
action_handler!(resume, ProjectAction::Resume);
action_handler!(complete, ProjectAction::Complete);
action_handler!(reopen, ProjectAction::Reopen);
action_handler!(archive, ProjectAction::Archive);
fn pagination(page: Option<i64>, page_size: Option<i64>) -> (i64, i64) {
    let page = page.unwrap_or(1).max(1);
    let page_size = page_size.unwrap_or(10).clamp(1, 100);
    ((page - 1) * page_size, page_size)
}

/// 临时标记列表
pub async fn list_priority_overrides(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    Query(query): Query<PriorityOverrideQuery>,
) -> ApiReply<PriorityOverrideListData> {
    let (offset, limit) = pagination(query.page, query.page_size);
    ApiReply(
        priority::list(&state.db, user_id.0, project_id, &query, limit, offset).await,
        req_id,
    )
}

/// 创建临时标记
pub async fn create_priority_override(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    ApiJson(payload): ApiJson<CreatePriorityOverrideRequest>,
) -> ApiReply<PriorityOverrideResult> {
    ApiReply(
        priority::create(&state.db, user_id.0, project_id, payload).await,
        req_id,
    )
}

/// 修改临时标记
pub async fn update_priority_override(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, override_id)): Path<(Uuid, Uuid)>,
    ApiJson(payload): ApiJson<UpdatePriorityOverrideRequest>,
) -> ApiReply<PriorityOverrideResult> {
    ApiReply(
        priority::update(&state.db, user_id.0, project_id, override_id, payload).await,
        req_id,
    )
}

/// 取消临时标记
pub async fn cancel_priority_override(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, override_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<PriorityOverrideResult> {
    ApiReply(
        priority::cancel(&state.db, user_id.0, project_id, override_id).await,
        req_id,
    )
}

/// 投入保障规则列表
pub async fn list_commitment_rules(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    Query(query): Query<CommitmentRuleQuery>,
) -> ApiReply<CommitmentRuleListData> {
    let (offset, limit) = pagination(query.page, query.page_size);
    ApiReply(
        commitment::list(&state.db, user_id.0, project_id, &query, limit, offset).await,
        req_id,
    )
}

/// 创建投入保障规则
pub async fn create_commitment_rule(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    ApiJson(payload): ApiJson<CreateCommitmentRuleRequest>,
) -> ApiReply<CommitmentRuleItem> {
    ApiReply(
        commitment::create(&state.db, user_id.0, project_id, payload).await,
        req_id,
    )
}

/// 修改投入保障规则
pub async fn update_commitment_rule(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, rule_id)): Path<(Uuid, Uuid)>,
    ApiJson(payload): ApiJson<UpdateCommitmentRuleRequest>,
) -> ApiReply<CommitmentRuleItem> {
    ApiReply(
        commitment::update(&state.db, user_id.0, project_id, rule_id, payload).await,
        req_id,
    )
}

/// 删除投入保障规则
pub async fn delete_commitment_rule(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path((project_id, rule_id)): Path<(Uuid, Uuid)>,
) -> ApiReply<()> {
    ApiReply(
        commitment::delete(&state.db, user_id.0, project_id, rule_id).await,
        req_id,
    )
}

/// 投入保障当前周期进度
pub async fn commitment_status(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
) -> ApiReply<CommitmentStatusData> {
    ApiReply(
        commitment::status(&state.db, user_id.0, project_id).await,
        req_id,
    )
}

/// 项目事件时间线
pub async fn list_project_events(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    Query(query): Query<ProjectEventQuery>,
) -> ApiReply<ProjectEventListData> {
    let (offset, limit) = pagination(query.page, query.page_size);
    ApiReply(
        event::list(&state.db, user_id.0, project_id, &query, limit, offset).await,
        req_id,
    )
}
