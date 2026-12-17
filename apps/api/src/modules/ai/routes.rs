use std::convert::Infallible;

use axum::extract::{Path, State};
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::response::sse::{Event, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use futures_util::StreamExt;
use futures_util::stream::{self, Stream};
use sqlx::PgPool;
use uuid::Uuid;

use crate::app::AppState;
use crate::config::AiProviderConfig;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::{ApiError, ServiceError};
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    ChatRequest, ChatSessionDetail, ChatSessionList, Citation, ParseRecordRequest,
    ParseRecordResponse,
};
use super::provider::{self, ProviderMessage, ProviderReply};
use super::service::{self, PreparedChat};
use super::sse;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{project_id}/ai/chat/sessions",
            get(list_sessions),
        )
        .route(
            "/ai/chat/sessions/{session_id}",
            get(get_session).delete(delete_session),
        )
        .route("/projects/{project_id}/ai/chat", post(chat))
        .route("/ai/parse-record", post(parse_record))
}

async fn list_sessions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<ChatSessionList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let sessions = service::list_sessions(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(sessions))
}

async fn get_session(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(session_id): Path<String>,
) -> Result<Json<ChatSessionDetail>, ApiError> {
    let session_id = parse_uuid(&session_id, "sessionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let detail = service::get_session_detail(state.pool(), current_user.user.id, session_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(detail))
}

async fn delete_session(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(session_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let session_id = parse_uuid(&session_id, "sessionId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_session(state.pool(), current_user.user.id, session_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn chat(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<ChatRequest>,
) -> Result<Response, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let prepared = service::prepare_chat(
        state.pool(),
        &state.config().ai,
        current_user.user.id,
        &current_user.user.timezone,
        project_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;

    let PreparedChat {
        session_id,
        user_message,
        model_messages,
        source_count,
        redactions,
        sources,
    } = prepared;

    let meta = sse::meta_event(session_id, &user_message, &redactions);
    let meta_stream = stream::once(async move { Ok::<Event, Infallible>(meta) });
    let rest = chat_event_stream(StreamPhase::CallProvider {
        pool: state.pool().clone(),
        config: state.config().ai.clone(),
        session_id,
        messages: model_messages,
        source_count,
        sources,
    });

    let mut response = Sse::new(meta_stream.chain(rest)).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response.headers_mut().insert(
        HeaderName::from_static("x-accel-buffering"),
        HeaderValue::from_static("no"),
    );
    Ok(response)
}

async fn parse_record(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<ParseRecordRequest>,
) -> Result<Json<ParseRecordResponse>, ApiError> {
    let response = service::parse_record(
        state.pool(),
        &state.config().ai,
        current_user.user.id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

enum StreamPhase {
    CallProvider {
        pool: PgPool,
        config: AiProviderConfig,
        session_id: Uuid,
        messages: Vec<ProviderMessage>,
        source_count: usize,
        sources: Vec<Citation>,
    },
    SaveMessage {
        pool: PgPool,
        session_id: Uuid,
        reply: ProviderReply,
        sources: Vec<Citation>,
    },
    Done,
}

fn chat_event_stream(
    initial: StreamPhase,
) -> impl Stream<Item = Result<Event, Infallible>> + Send + 'static {
    stream::unfold(initial, |phase| async move {
        match phase {
            StreamPhase::CallProvider {
                pool,
                config,
                session_id,
                messages,
                source_count,
                sources,
            } => match provider::complete_chat(&config, &messages, source_count).await {
                Ok(reply) => Some((
                    Ok::<Event, Infallible>(sse::delta_event(&reply.content)),
                    StreamPhase::SaveMessage {
                        pool,
                        session_id,
                        reply,
                        sources,
                    },
                )),
                Err(error) => {
                    let (code, message) = stream_error(&error);
                    Some((
                        Ok::<Event, Infallible>(sse::error_event(code, message)),
                        StreamPhase::Done,
                    ))
                }
            },
            StreamPhase::SaveMessage {
                pool,
                session_id,
                reply,
                sources,
            } => {
                let citations = service::resolve_citations(&reply.content, &sources);
                match service::save_assistant_message(
                    &pool,
                    session_id,
                    &reply.content,
                    citations,
                    &reply.model,
                )
                .await
                {
                    Ok(saved) => Some((
                        Ok::<Event, Infallible>(sse::done_event(&saved)),
                        StreamPhase::Done,
                    )),
                    Err(error) => {
                        let (code, message) = stream_error(&error);
                        Some((
                            Ok::<Event, Infallible>(sse::error_event(code, message)),
                            StreamPhase::Done,
                        ))
                    }
                }
            }
            StreamPhase::Done => None,
        }
    })
}

fn stream_error(error: &ServiceError) -> (&'static str, &'static str) {
    match error {
        ServiceError::AiProviderError(detail) => {
            tracing::error!(%detail, "AI provider call failed");
            ("ai_provider_error", "AI 服务调用失败，请稍后重试")
        }
        ServiceError::AiNotConfigured => {
            tracing::error!("AI provider became unconfigured during request");
            ("ai_provider_error", "AI 服务调用失败，请稍后重试")
        }
        _ => {
            tracing::error!(%error, "internal error while streaming chat");
            ("internal_error", "服务器内部错误")
        }
    }
}
