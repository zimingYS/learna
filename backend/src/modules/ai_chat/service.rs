//! M12-B 对话编排：会话 / 消息持久化 + 调用 ai-service。
//!
//! 边界：
//! 1. 会话与消息都按 `owner_id` 隔离；项目上下文只是可选提示，不改变归属；
//! 2. 外部 HTTP 不进事务；AI 失败时保留用户消息，前端可重试；
//! 3. 对话与「AI 建议收件箱」是两个实体，本模块不写 `change_proposals`。

use futures_util::StreamExt;
use sqlx::PgPool;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_chat::dto::{
    AiConversationItem, AiConversationListData, AiMessageItem, AiMessageListData, ChatStreamChunk,
    ConversationRow, CreateConversationRequest, MessageRow, PythonChatData, PythonChatMessage,
    PythonChatRequest, PythonEnvelope, PythonProjectContext, SendMessageRequest, SendMessageResult,
};
use crate::modules::ai_chat::rules;
use crate::shared::{AppError, AppResult};

const CONVERSATION_COLUMNS: &str = "id, project_id, title, last_message_at, created_at, updated_at";
const MESSAGE_COLUMNS: &str = "id, conversation_id, role, content, created_at";

async fn ensure_project_owned(pool: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .is_some();

    if !exists {
        return Err(AppError::NotFound("项目不存在".to_string()));
    }
    Ok(())
}

async fn fetch_conversation(
    pool: &PgPool,
    owner_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<ConversationRow> {
    let sql = format!(
        "SELECT {CONVERSATION_COLUMNS} FROM ai_conversations \
         WHERE id = $1 AND owner_id = $2"
    );
    sqlx::query_as::<_, ConversationRow>(sqlx::AssertSqlSafe(sql))
        .bind(conversation_id)
        .bind(owner_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("对话不存在".to_string()))
}

pub async fn list_conversations(
    pool: &PgPool,
    owner_id: Uuid,
    limit: i64,
    offset: i64,
) -> AppResult<AiConversationListData> {
    let sql = format!(
        "SELECT {CONVERSATION_COLUMNS} FROM ai_conversations \
         WHERE owner_id = $1 \
         ORDER BY COALESCE(last_message_at, updated_at) DESC, created_at DESC \
         LIMIT $2 OFFSET $3"
    );
    let rows = sqlx::query_as::<_, ConversationRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let total =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM ai_conversations WHERE owner_id = $1")
            .bind(owner_id)
            .fetch_one(pool)
            .await?;

    Ok(AiConversationListData {
        items: rows.into_iter().map(AiConversationItem::from).collect(),
        total,
    })
}

pub async fn create_conversation(
    pool: &PgPool,
    owner_id: Uuid,
    payload: CreateConversationRequest,
) -> AppResult<AiConversationItem> {
    let title = rules::normalize_title(payload.title.as_deref())?;
    if let Some(project_id) = payload.project_id {
        ensure_project_owned(pool, owner_id, project_id).await?;
    }

    let sql = format!(
        "INSERT INTO ai_conversations (owner_id, project_id, title) \
         VALUES ($1, $2, $3) RETURNING {CONVERSATION_COLUMNS}"
    );
    let row = sqlx::query_as::<_, ConversationRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(payload.project_id)
        .bind(title)
        .fetch_one(pool)
        .await?;

    Ok(AiConversationItem::from(row))
}

pub async fn detail_conversation(
    pool: &PgPool,
    owner_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<AiConversationItem> {
    let row = fetch_conversation(pool, owner_id, conversation_id).await?;
    Ok(AiConversationItem::from(row))
}

pub async fn delete_conversation(
    pool: &PgPool,
    owner_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM ai_conversations WHERE id = $1 AND owner_id = $2")
        .bind(conversation_id)
        .bind(owner_id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("对话不存在".to_string()));
    }
    Ok(())
}

pub async fn list_messages(
    pool: &PgPool,
    owner_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<AiMessageListData> {
    fetch_conversation(pool, owner_id, conversation_id).await?;

    let sql = format!(
        "SELECT {MESSAGE_COLUMNS} FROM ai_messages \
         WHERE conversation_id = $1 ORDER BY created_at ASC, id ASC LIMIT 200"
    );
    let rows = sqlx::query_as::<_, MessageRow>(sqlx::AssertSqlSafe(sql))
        .bind(conversation_id)
        .fetch_all(pool)
        .await?;

    Ok(AiMessageListData {
        items: rows.into_iter().map(AiMessageItem::from).collect(),
    })
}

/// 发送用户消息：保存用户消息 → 取最近历史 → 调 ai-service → 保存助手回复。
pub async fn send_message(
    state: &AppState,
    owner_id: Uuid,
    conversation_id: Uuid,
    payload: SendMessageRequest,
) -> AppResult<SendMessageResult> {
    let conversation = fetch_conversation(&state.db, owner_id, conversation_id).await?;
    let content = rules::normalize_message(&payload.content)?;

    let history_sql = format!(
        "SELECT {MESSAGE_COLUMNS} FROM ai_messages \
         WHERE conversation_id = $1 ORDER BY created_at DESC, id DESC LIMIT $2"
    );
    let mut history = sqlx::query_as::<_, MessageRow>(sqlx::AssertSqlSafe(history_sql))
        .bind(conversation_id)
        .bind(rules::HISTORY_LIMIT)
        .fetch_all(&state.db)
        .await?;
    history.reverse();

    let user_sql = format!(
        "INSERT INTO ai_messages (conversation_id, role, content) \
         VALUES ($1, 'user', $2) RETURNING {MESSAGE_COLUMNS}"
    );
    let user_row = sqlx::query_as::<_, MessageRow>(sqlx::AssertSqlSafe(user_sql))
        .bind(conversation_id)
        .bind(&content)
        .fetch_one(&state.db)
        .await?;

    let mut messages: Vec<PythonChatMessage> = history
        .into_iter()
        .map(|row| PythonChatMessage {
            role: row.role,
            content: row.content,
        })
        .collect();
    messages.push(PythonChatMessage {
        role: "user".to_string(),
        content: content.clone(),
    });

    let project = match conversation.project_id {
        Some(project_id) => Some(fetch_project_context(&state.db, owner_id, project_id).await?),
        None => None,
    };

    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonEnvelope<PythonChatData> = state
        .ai_client
        .post_internal_with_llm(
            "/internal/chat",
            &PythonChatRequest { messages, project },
            llm.as_ref(),
        )
        .await?;
    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回对话结果".to_string()))?;
    let reply = rules::normalize_reply(&data.reply)?;

    let assistant_sql = format!(
        "INSERT INTO ai_messages (conversation_id, role, content) \
         VALUES ($1, 'assistant', $2) RETURNING {MESSAGE_COLUMNS}"
    );
    let assistant_row = sqlx::query_as::<_, MessageRow>(sqlx::AssertSqlSafe(assistant_sql))
        .bind(conversation_id)
        .bind(&reply)
        .fetch_one(&state.db)
        .await?;

    let title = if conversation.title == rules::DEFAULT_TITLE {
        rules::auto_title(&content)
    } else {
        conversation.title.clone()
    };
    sqlx::query(
        "UPDATE ai_conversations SET title = $2, last_message_at = now(), updated_at = now() \
         WHERE id = $1",
    )
    .bind(conversation_id)
    .bind(&title)
    .execute(&state.db)
    .await?;

    let _ = data.model;

    Ok(SendMessageResult {
        user_message: AiMessageItem::from(user_row),
        assistant_message: AiMessageItem::from(assistant_row),
        conversation_title: title,
    })
}

async fn fetch_project_context(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<PythonProjectContext> {
    let row = sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT name, description FROM learning_projects WHERE id = $1 AND owner_id = $2",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;

    Ok(PythonProjectContext {
        name: row.0,
        description: row.1,
    })
}
/// SSE 流式发送消息：先落用户消息，再把 ai-service 的增量转发给浏览器，结束后落助手消息。
pub async fn stream_message(
    state: AppState,
    owner_id: Uuid,
    conversation_id: Uuid,
    payload: SendMessageRequest,
) -> AppResult<impl futures_util::Stream<Item = Result<ChatStreamChunk, String>>> {
    let conversation = fetch_conversation(&state.db, owner_id, conversation_id).await?;
    let content = rules::normalize_message(&payload.content)?;

    let history_sql = format!(
        "SELECT {MESSAGE_COLUMNS} FROM ai_messages \
         WHERE conversation_id = $1 ORDER BY created_at DESC, id DESC LIMIT $2"
    );
    let mut history = sqlx::query_as::<_, MessageRow>(sqlx::AssertSqlSafe(history_sql))
        .bind(conversation_id)
        .bind(rules::HISTORY_LIMIT)
        .fetch_all(&state.db)
        .await?;
    history.reverse();

    let user_sql = format!(
        "INSERT INTO ai_messages (conversation_id, role, content) \
         VALUES ($1, 'user', $2) RETURNING {MESSAGE_COLUMNS}"
    );
    sqlx::query_as::<_, MessageRow>(sqlx::AssertSqlSafe(user_sql))
        .bind(conversation_id)
        .bind(&content)
        .fetch_one(&state.db)
        .await?;

    let mut messages: Vec<PythonChatMessage> = history
        .into_iter()
        .map(|row| PythonChatMessage {
            role: row.role,
            content: row.content,
        })
        .collect();
    messages.push(PythonChatMessage {
        role: "user".to_string(),
        content: content.clone(),
    });

    let project = match conversation.project_id {
        Some(project_id) => Some(fetch_project_context(&state.db, owner_id, project_id).await?),
        None => None,
    };
    let llm = crate::modules::ai_config::service::load_override(&state, owner_id).await?;
    let request = PythonChatRequest { messages, project };

    let stream = async_stream::stream! {
        let response = match state
            .ai_client
            .post_internal_stream_with_llm("/internal/chat/stream", &request, llm.as_ref())
            .await
        {
            Ok(response) => response,
            Err(error) => {
                yield Err(error.to_string());
                return;
            }
        };

        let mut upstream = response.bytes_stream();
        let mut buffer: Vec<u8> = Vec::new();
        let mut full = String::new();
        let mut model: Option<String> = None;
        let mut finished = false;

        while let Some(chunk) = upstream.next().await {
            let bytes = match chunk {
                Ok(bytes) => bytes,
                Err(error) => {
                    yield Err(format!("读取 AI 流失败: {error}"));
                    return;
                }
            };
            buffer.extend_from_slice(&bytes);

            while let Some(position) = buffer.windows(2).position(|window| window == b"\n\n") {
                let raw = String::from_utf8_lossy(&buffer[..position]).to_string();
                buffer.drain(..position + 2);

                let Some(data_line) = raw.lines().find(|line| line.starts_with("data:")) else {
                    continue;
                };
                let data = data_line.trim_start_matches("data:").trim();
                let Ok(value) = serde_json::from_str::<serde_json::Value>(data) else {
                    continue;
                };

                if let Some(error) = value.get("error").and_then(|value| value.as_str()) {
                    yield Err(error.to_string());
                    return;
                }
                if let Some(delta) = value.get("delta").and_then(|value| value.as_str()) {
                    if !delta.is_empty() {
                        full.push_str(delta);
                        yield Ok(ChatStreamChunk::Delta(delta.to_string()));
                    }
                }
                if value.get("done").and_then(|value| value.as_bool()) == Some(true) {
                    model = value
                        .get("model")
                        .and_then(|value| value.as_str())
                        .map(str::to_string);
                    finished = true;
                    break;
                }
            }

            if finished {
                break;
            }
        }

        if full.trim().is_empty() {
            yield Err("AI 未返回有效回复".to_string());
            return;
        }
        let reply = match rules::normalize_reply(&full) {
            Ok(reply) => reply,
            Err(error) => {
                yield Err(error.to_string());
                return;
            }
        };

        let assistant_sql = format!(
            "INSERT INTO ai_messages (conversation_id, role, content) \
             VALUES ($1, 'assistant', $2) RETURNING {MESSAGE_COLUMNS}"
        );
        if let Err(error) = sqlx::query_as::<_, MessageRow>(sqlx::AssertSqlSafe(assistant_sql))
            .bind(conversation_id)
            .bind(&reply)
            .fetch_one(&state.db)
            .await
        {
            yield Err(format!("保存 AI 回复失败: {error}"));
            return;
        }

        let title = if conversation.title == rules::DEFAULT_TITLE {
            rules::auto_title(&content)
        } else {
            conversation.title.clone()
        };
        if let Err(error) = sqlx::query(
            "UPDATE ai_conversations SET title = $2, last_message_at = now(), updated_at = now() \
             WHERE id = $1",
        )
        .bind(conversation_id)
        .bind(&title)
        .execute(&state.db)
        .await
        {
            yield Err(format!("更新会话失败: {error}"));
            return;
        }

        yield Ok(ChatStreamChunk::Done {
            model,
            conversation_title: title,
        });
    };

    Ok(stream)
}
