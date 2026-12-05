//! M12 AI 分析路由。

use axum::Router;
use axum::routing::{get, post};

use crate::app_state::AppState;
use crate::modules::ai_chat::handler as chat_handler;
use crate::modules::ai_config::handler as config_handler;
use crate::modules::ai_task::handler;
use crate::modules::plan_change::handler as proposal_handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/status", get(handler::status))
        .route("/analysis", post(handler::analyze))
        .route("/roadmaps/generate", post(handler::generate_roadmap))
        .route("/questions/generate", post(handler::generate_questions))
        .route("/tasks/breakdown", post(handler::breakdown_tasks))
        .route(
            "/projects/{project_id}/priority-suggestion",
            post(handler::suggest_priority),
        )
        .route(
            "/projects/{project_id}/stages/{stage_id}/goals/suggest",
            post(handler::suggest_goals),
        )
        .route(
            "/projects/{project_id}/stages/{stage_id}/milestones/suggest",
            post(handler::suggest_milestones),
        )
        .route("/plans/propose", post(proposal_handler::propose))
        .route(
            "/conversations",
            get(chat_handler::list_conversations).post(chat_handler::create_conversation),
        )
        .route(
            "/conversations/{conversation_id}",
            get(chat_handler::detail_conversation).delete(chat_handler::delete_conversation),
        )
        .route(
            "/conversations/{conversation_id}/messages",
            get(chat_handler::list_messages).post(chat_handler::send_message),
        )
        .route(
            "/conversations/{conversation_id}/messages/stream",
            post(chat_handler::stream_message),
        )
        .route(
            "/config",
            get(config_handler::get_config)
                .put(config_handler::put_config)
                .delete(config_handler::delete_config),
        )
        .route("/config/test", post(config_handler::test_config))
}
