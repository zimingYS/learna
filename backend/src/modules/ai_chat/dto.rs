//! M12-B AI 对话的对外契约与对内（Python）报文。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ==================== 对外：浏览器 → Rust ====================

#[derive(Debug, sqlx::FromRow)]
pub struct ConversationRow {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub last_message_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct AiConversationItem {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub last_message_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ConversationRow> for AiConversationItem {
    fn from(row: ConversationRow) -> Self {
        Self {
            id: row.id,
            project_id: row.project_id,
            title: row.title,
            last_message_at: row.last_message_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AiConversationListData {
    pub items: Vec<AiConversationItem>,
    pub total: i64,
}

#[derive(Debug, Deserialize)]
pub struct ConversationQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

impl ConversationQuery {
    pub fn window(&self) -> (i64, i64) {
        let page = self.page.unwrap_or(1).max(1);
        let page_size = self.page_size.unwrap_or(30).clamp(1, 100);
        (page_size, (page - 1) * page_size)
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateConversationRequest {
    pub title: Option<String>,
    pub project_id: Option<Uuid>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct MessageRow {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub role: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct AiMessageItem {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub role: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

impl From<MessageRow> for AiMessageItem {
    fn from(row: MessageRow) -> Self {
        Self {
            id: row.id,
            conversation_id: row.conversation_id,
            role: row.role,
            content: row.content,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AiMessageListData {
    pub items: Vec<AiMessageItem>,
}

#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct SendMessageResult {
    pub user_message: AiMessageItem,
    pub assistant_message: AiMessageItem,
    pub conversation_title: String,
}

/// SSE 流式对话的领域事件；Handler 负责转成 `text/event-stream`。
#[derive(Debug, Clone)]
pub enum ChatStreamChunk {
    Delta(String),
    Done {
        model: Option<String>,
        conversation_title: String,
    },
}

// ==================== 对内：Rust → Python ====================

#[derive(Debug, Serialize)]
pub struct PythonChatRequest {
    pub messages: Vec<PythonChatMessage>,
    pub project: Option<PythonProjectContext>,
}

#[derive(Debug, Serialize)]
pub struct PythonChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PythonProjectContext {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PythonEnvelope<T> {
    pub data: Option<T>,
}

#[derive(Debug, Deserialize)]
pub struct PythonChatData {
    pub reply: String,
    #[serde(default)]
    pub model: Option<String>,
}
// ==================== 对内：工具调用（M12-C） ====================

#[derive(Debug, Serialize)]
pub struct PythonToolsChatRequest {
    pub messages: Vec<PythonToolMessage>,
    pub tools: Vec<crate::modules::ai_chat::tools::ToolDefinition>,
    pub project: Option<PythonProjectContext>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PythonToolMessage {
    pub role: String,
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Deserialize)]
pub struct PythonToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Deserialize)]
pub struct PythonToolsChatData {
    #[serde(default)]
    pub reply: Option<String>,
    #[serde(default)]
    pub tool_calls: Vec<PythonToolCall>,
    #[serde(default)]
    pub model: Option<String>,
}
