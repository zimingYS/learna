//! M12-B AI 对话基础设施：会话 / 消息持久化与对话调用。

pub mod dto;
pub mod handler;
pub mod rules;
pub mod service;
pub mod tools;

pub use dto::{
    AiConversationItem, AiConversationListData, AiMessageItem, AiMessageListData,
    CreateConversationRequest, SendMessageRequest, SendMessageResult,
};
pub use handler::{
    create_conversation, delete_conversation, detail_conversation, list_conversations,
    list_messages, send_message,
};
