//! M12-B 对话编排：会话 / 消息持久化 + 调用 ai-service。
//!
//! 边界：
//! 1. 会话与消息都按 `owner_id` 隔离；项目上下文只是可选提示，不改变归属；
//! 2. 外部 HTTP 不进事务；AI 失败时保留用户消息，前端可重试；
//! 3. 对话与「AI 建议收件箱」是两个实体，本模块不写 `change_proposals`。

use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_chat::dto::{
    AiConversationItem, AiConversationListData, AiMessageItem, AiMessageListData, ChatStreamChunk,
    ConversationRow, CreateConversationRequest, MessageRow, PythonEnvelope, PythonProjectContext,
    PythonToolMessage, PythonToolsChatData, PythonToolsChatRequest, SendMessageRequest,
    SendMessageResult,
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

    let project = match conversation.project_id {
        Some(project_id) => Some(fetch_project_context(&state.db, owner_id, project_id).await?),
        None => None,
    };
    let (reply, _model) = run_tool_loop(state, owner_id, &history, &content, project).await?;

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
/// SSE 流式发送消息：先落用户消息；工具轮在后台任务完成，事件经通道推送，结束后落助手消息。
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

    let project = match conversation.project_id {
        Some(project_id) => Some(fetch_project_context(&state.db, owner_id, project_id).await?),
        None => None,
    };

    let (sender, receiver) = tokio::sync::mpsc::channel::<Result<ChatStreamChunk, String>>(16);
    tokio::spawn(async move {
        let (reply, model) =
            match run_tool_loop(&state, owner_id, &history, &content, project).await {
                Ok(value) => value,
                Err(error) => {
                    let _ = sender.send(Err(error.to_string())).await;
                    return;
                }
            };

        let mut chunk = String::new();
        for character in reply.chars() {
            chunk.push(character);
            if chunk.chars().count() >= 24
                && sender
                    .send(Ok(ChatStreamChunk::Delta(std::mem::take(&mut chunk))))
                    .await
                    .is_err()
            {
                return;
            }
        }
        if !chunk.is_empty()
            && sender
                .send(Ok(ChatStreamChunk::Delta(chunk)))
                .await
                .is_err()
        {
            return;
        }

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
            let _ = sender.send(Err(format!("保存 AI 回复失败: {error}"))).await;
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
            let _ = sender.send(Err(format!("更新会话失败: {error}"))).await;
            return;
        }

        let _ = sender
            .send(Ok(ChatStreamChunk::Done {
                model,
                conversation_title: title,
            }))
            .await;
    });

    Ok(futures_util::stream::unfold(
        receiver,
        |mut receiver| async move { receiver.recv().await.map(|item| (item, receiver)) },
    ))
}
/// 工具循环：最多 4 轮「模型 → 工具 → 模型」，最终返回文本与模型名。
async fn run_tool_loop(
    state: &AppState,
    owner_id: Uuid,
    history: &[MessageRow],
    content: &str,
    project: Option<PythonProjectContext>,
) -> AppResult<(String, Option<String>)> {
    let mut messages: Vec<PythonToolMessage> = history
        .iter()
        .map(|row| PythonToolMessage {
            role: row.role.clone(),
            content: Some(row.content.clone()),
            tool_call_id: None,
            tool_calls: None,
        })
        .collect();
    messages.push(PythonToolMessage {
        role: "user".to_string(),
        content: Some(content.to_string()),
        tool_call_id: None,
        tool_calls: None,
    });

    let tools = crate::modules::ai_chat::tools::definitions();
    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;

    for _ in 0..4 {
        let envelope: PythonEnvelope<PythonToolsChatData> = state
            .ai_client
            .post_internal_with_llm(
                "/internal/chat/tools",
                &PythonToolsChatRequest {
                    messages: messages.clone(),
                    tools: tools.clone(),
                    project: project.clone(),
                },
                llm.as_ref(),
            )
            .await?;
        let data = envelope
            .data
            .ok_or_else(|| AppError::Upstream("ai-service 未返回工具调用结果".to_string()))?;

        if data.tool_calls.is_empty() {
            let reply = data
                .reply
                .ok_or_else(|| AppError::Upstream("AI 未返回有效回复".to_string()))?;
            return Ok((rules::normalize_reply(&reply)?, data.model));
        }

        let assistant_calls: Vec<serde_json::Value> = data
            .tool_calls
            .iter()
            .map(|call| {
                json!({
                    "id": call.id,
                    "type": "function",
                    "function": {"name": call.name, "arguments": call.arguments}
                })
            })
            .collect();
        messages.push(PythonToolMessage {
            role: "assistant".to_string(),
            content: data.reply.clone(),
            tool_call_id: None,
            tool_calls: Some(assistant_calls),
        });

        for call in &data.tool_calls {
            let arguments: serde_json::Value =
                serde_json::from_str(&call.arguments).unwrap_or_else(|_| json!({}));
            let result = match crate::modules::ai_chat::tools::execute(
                &state.db, owner_id, &call.name, &arguments,
            )
            .await
            {
                Ok(value) => value,
                Err(error) => json!({"error": error.to_string()}),
            };
            messages.push(PythonToolMessage {
                role: "tool".to_string(),
                content: Some(result.to_string()),
                tool_call_id: Some(call.id.clone()),
                tool_calls: None,
            });
        }
    }

    Err(AppError::Upstream("工具调用轮次过多，已停止".to_string()))
}
