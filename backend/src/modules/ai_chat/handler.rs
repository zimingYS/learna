//! M12-B AI 对话 HTTP 层。

use axum::Extension;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_chat::dto::{
    AiConversationItem, AiConversationListData, AiMessageListData, ConversationQuery,
    CreateConversationRequest, SendMessageRequest, SendMessageResult,
};
use crate::modules::ai_chat::service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

pub async fn list_conversations(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Query(query): Query<ConversationQuery>,
) -> ApiReply<AiConversationListData> {
    let (limit, offset) = query.window();
    ApiReply(
        service::list_conversations(&state.db, user_id.0, limit, offset).await,
        req_id,
    )
}

pub async fn create_conversation(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<CreateConversationRequest>,
) -> ApiReply<AiConversationItem> {
    ApiReply(
        service::create_conversation(&state.db, user_id.0, payload).await,
        req_id,
    )
}

pub async fn detail_conversation(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(conversation_id): Path<Uuid>,
) -> ApiReply<AiConversationItem> {
    ApiReply(
        service::detail_conversation(&state.db, user_id.0, conversation_id).await,
        req_id,
    )
}

pub async fn delete_conversation(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(conversation_id): Path<Uuid>,
) -> ApiReply<()> {
    ApiReply(
        service::delete_conversation(&state.db, user_id.0, conversation_id).await,
        req_id,
    )
}

pub async fn list_messages(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(conversation_id): Path<Uuid>,
) -> ApiReply<AiMessageListData> {
    ApiReply(
        service::list_messages(&state.db, user_id.0, conversation_id).await,
        req_id,
    )
}

pub async fn send_message(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(conversation_id): Path<Uuid>,
    ApiJson(payload): ApiJson<SendMessageRequest>,
) -> ApiReply<SendMessageResult> {
    ApiReply(
        service::send_message(&state, user_id.0, conversation_id, payload).await,
        req_id,
    )
}
