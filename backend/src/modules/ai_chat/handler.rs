//! M12-B AI 对话 HTTP 层。

use axum::Extension;
use axum::extract::{Path, Query, State};
use axum::response::sse::{Event, Sse};
use axum::response::{IntoResponse, Response};
use futures_util::StreamExt;
use serde_json::json;
use std::convert::Infallible;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_chat::dto::{
    AiConversationItem, AiConversationListData, AiMessageListData, ChatStreamChunk,
    ConversationQuery, CreateConversationRequest, SendMessageRequest, SendMessageResult,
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
/// SSE 流式发送消息：先返回 `delta` 事件，最后 `done`；错误以 `error` 事件返回。
pub async fn stream_message(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    Path(conversation_id): Path<Uuid>,
    ApiJson(payload): ApiJson<SendMessageRequest>,
) -> Response {
    match service::stream_message(state, user_id.0, conversation_id, payload).await {
        Ok(stream) => {
            let events = stream.map(|item| match item {
                Ok(ChatStreamChunk::Delta(delta)) => Ok::<Event, Infallible>(
                    Event::default()
                        .event("delta")
                        .data(json!({"delta": delta}).to_string()),
                ),
                Ok(ChatStreamChunk::Done {
                    model,
                    conversation_title,
                }) => Ok(Event::default().event("done").data(
                    json!({
                        "done": true,
                        "model": model,
                        "conversation_title": conversation_title
                    })
                    .to_string(),
                )),
                Err(message) => Ok(Event::default()
                    .event("error")
                    .data(json!({"error": message}).to_string())),
            });
            Sse::new(events).into_response()
        }
        Err(error) => ApiReply::<()>(Err(error), req_id).into_response(),
    }
}
