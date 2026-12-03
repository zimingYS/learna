//! M12-A 用户级 AI 配置 HTTP 层。

use axum::Extension;
use axum::extract::State;

use crate::app_state::AppState;
use crate::modules::ai_config::dto::{
    AiConfigData, TestAiConfigData, TestAiConfigRequest, UpsertAiConfigRequest,
};
use crate::modules::ai_config::service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

pub async fn get_config(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<AiConfigData> {
    ApiReply(service::get_config(&state, user_id.0).await, req_id)
}

pub async fn put_config(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<UpsertAiConfigRequest>,
) -> ApiReply<AiConfigData> {
    ApiReply(
        service::upsert_config(&state, user_id.0, payload).await,
        req_id,
    )
}

pub async fn delete_config(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<()> {
    ApiReply(service::delete_config(&state, user_id.0).await, req_id)
}

pub async fn test_config(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<TestAiConfigRequest>,
) -> ApiReply<TestAiConfigData> {
    ApiReply(
        service::test_config(&state, user_id.0, payload).await,
        req_id,
    )
}
