use std::convert::Infallible;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::response::sse::{Event, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use chrono::Utc;
use futures_util::StreamExt;
use futures_util::stream::{self, Stream};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::app::AppState;
use crate::config::AiProviderConfig;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::{ApiError, ServiceError};
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::actions::{
    self, ChangeSetList, ChangeSetRow, CreateMemoryRequest, MemoryList, MemoryRow, PreauthItem,
    PreauthList, ProposalRequest, UpdateMemoryRequest, UpdatePreauthRequest,
};
use super::evaluation::{
    self, CreateGoalEvaluationRequest, DecideGoalEvaluationRequest, GoalAiEvaluation,
    GoalAiEvaluationList,
};
use super::model::{
    ChatRequest, ChatSessionDetail, ChatSessionList, Citation, ParseRecordRequest,
    ParseRecordResponse,
};
use super::provider::{self, ProviderMessage, ProviderReply};
use super::service::{self, PreparedChat};
use super::sse;
use super::template_draft::{self, TemplateDraftRequest};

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
        .route("/ai/chat/sessions", get(list_account_sessions))
        .route("/ai/chat", post(account_chat))
        .route("/ai/parse-record", post(parse_record))
        .route("/ai/memories", get(list_memories).post(create_memory))
        .route(
            "/ai/memories/{memory_id}",
            axum::routing::patch(update_memory).delete(delete_memory),
        )
        .route(
            "/projects/{project_id}/ai/change-sets",
            get(list_change_sets),
        )
        .route(
            "/projects/{project_id}/ai/plan-proposal",
            post(create_plan_proposal),
        )
        .route(
            "/projects/{project_id}/ai/change-sets/{change_set_id}/apply",
            post(apply_change_set),
        )
        .route(
            "/projects/{project_id}/ai/change-sets/{change_set_id}/reject",
            post(reject_change_set),
        )
        .route(
            "/projects/{project_id}/ai/change-sets/{change_set_id}/undo",
            post(undo_change_set),
        )
        .route(
            "/projects/{project_id}/ai/preauthorizations",
            get(list_preauthorizations),
        )
        .route(
            "/projects/{project_id}/ai/preauthorizations/pause",
            post(pause_preauthorizations),
        )
        .route(
            "/projects/{project_id}/ai/preauthorizations/{action_type}",
            put(update_preauthorization),
        )
        .route(
            "/projects/{project_id}/ai/preauthorizations/{action_type}/run",
            post(run_preauthorization),
        )
        .route("/projects/{project_id}/ai/activity", get(list_change_sets))
        .route(
            "/projects/{project_id}/ai/goals/{goal_id}/evaluations",
            get(list_goal_evaluations).post(create_goal_evaluation),
        )
        .route(
            "/projects/{project_id}/ai/goal-evaluations/{evaluation_id}",
            axum::routing::patch(decide_goal_evaluation),
        )
        .route("/ai/template-draft", post(create_template_draft))
}

async fn create_template_draft(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<TemplateDraftRequest>,
) -> Result<(StatusCode, Json<template_draft::TemplateDraftResponse>), ApiError> {
    let draft = template_draft::create_template_draft(
        state.pool(),
        &state.config().ai,
        current_user.user.id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(draft)))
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

async fn list_account_sessions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<ChatSessionList>, ApiError> {
    let sessions = service::list_account_sessions(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(sessions))
}

async fn account_chat(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<ChatRequest>,
) -> Result<Response, ApiError> {
    let prepared = service::prepare_account_chat(
        state.pool(),
        &state.config().ai,
        current_user.user.id,
        &current_user.user.timezone,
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

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct MemoryQuery {
    project_id: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct ChangeSetQuery {
    status: Option<String>,
}

async fn list_goal_evaluations(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, goal_id)): Path<(String, String)>,
) -> Result<Json<GoalAiEvaluationList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let goal_id = parse_uuid(&goal_id, "goalId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let list =
        evaluation::list_evaluations(state.pool(), current_user.user.id, project_id, goal_id)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(list))
}

async fn create_goal_evaluation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, goal_id)): Path<(String, String)>,
    ApiJson(request): ApiJson<CreateGoalEvaluationRequest>,
) -> Result<(StatusCode, Json<GoalAiEvaluation>), ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let goal_id = parse_uuid(&goal_id, "goalId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let row = evaluation::create_evaluation(
        state.pool(),
        &state.config().ai,
        current_user.user.id,
        project_id,
        goal_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn decide_goal_evaluation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, evaluation_id)): Path<(String, String)>,
    ApiJson(request): ApiJson<DecideGoalEvaluationRequest>,
) -> Result<Json<GoalAiEvaluation>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let evaluation_id = parse_uuid(&evaluation_id, "evaluationId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let row = evaluation::decide_evaluation(
        state.pool(),
        current_user.user.id,
        project_id,
        evaluation_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(row))
}

async fn list_memories(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<MemoryQuery>,
) -> Result<Json<MemoryList>, ApiError> {
    let project_id = match query.project_id {
        Some(raw) => Some(
            parse_uuid(&raw, "projectId")
                .map_err(|error| error.into_api_error(request_id.as_str()))?,
        ),
        None => None,
    };
    let items = actions::list_memories(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(items))
}

async fn create_memory(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateMemoryRequest>,
) -> Result<(StatusCode, Json<MemoryRow>), ApiError> {
    let row = actions::create_memory(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn update_memory(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(memory_id): Path<String>,
    ApiJson(request): ApiJson<UpdateMemoryRequest>,
) -> Result<Json<MemoryRow>, ApiError> {
    let memory_id = parse_uuid(&memory_id, "memoryId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let row = actions::update_memory(state.pool(), current_user.user.id, memory_id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(row))
}

async fn delete_memory(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(memory_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let memory_id = parse_uuid(&memory_id, "memoryId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    actions::delete_memory(state.pool(), current_user.user.id, memory_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_change_sets(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    Query(query): Query<ChangeSetQuery>,
) -> Result<Json<ChangeSetList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let items = actions::list_change_sets(
        state.pool(),
        current_user.user.id,
        project_id,
        query.status.as_deref(),
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(items))
}

async fn create_plan_proposal(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
    ApiJson(request): ApiJson<ProposalRequest>,
) -> Result<(StatusCode, Json<ChangeSetRow>), ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let row = actions::create_plan_proposal(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        project_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn apply_change_set(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, change_set_id)): Path<(String, String)>,
) -> Result<Json<ChangeSetRow>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let change_set_id = parse_uuid(&change_set_id, "changeSetId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let row = actions::apply_change_set(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        project_id,
        change_set_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(row))
}

async fn reject_change_set(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, change_set_id)): Path<(String, String)>,
) -> Result<Json<ChangeSetRow>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let change_set_id = parse_uuid(&change_set_id, "changeSetId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let row = actions::reject_change_set(
        state.pool(),
        current_user.user.id,
        project_id,
        change_set_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(row))
}

async fn undo_change_set(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, change_set_id)): Path<(String, String)>,
) -> Result<Json<ChangeSetRow>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let change_set_id = parse_uuid(&change_set_id, "changeSetId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let row = actions::undo_change_set(
        state.pool(),
        current_user.user.id,
        project_id,
        change_set_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(row))
}

async fn list_preauthorizations(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<PreauthList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let list = actions::list_preauthorizations(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(list))
}

async fn update_preauthorization(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, action_type)): Path<(String, String)>,
    ApiJson(request): ApiJson<UpdatePreauthRequest>,
) -> Result<Json<PreauthItem>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let item = actions::update_preauthorization(
        state.pool(),
        current_user.user.id,
        project_id,
        &action_type,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(item))
}

async fn pause_preauthorizations(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(project_id): Path<String>,
) -> Result<Json<PreauthList>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let list = actions::pause_preauthorizations(state.pool(), current_user.user.id, project_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(list))
}

async fn run_preauthorization(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path((project_id, action_type)): Path<(String, String)>,
) -> Result<Json<Option<ChangeSetRow>>, ApiError> {
    let project_id = parse_uuid(&project_id, "projectId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let row = actions::run_preauthorization(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        project_id,
        &action_type,
        Utc::now(),
        true,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(row))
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
