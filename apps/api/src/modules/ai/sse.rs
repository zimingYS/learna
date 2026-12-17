use axum::response::sse::Event;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use super::model::ChatMessage;

fn event(name: &str, payload: impl Serialize) -> Event {
    let data = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_owned());
    Event::default().event(name).data(data)
}

pub fn meta_event(session_id: Uuid, user_message: &ChatMessage, redactions: &[String]) -> Event {
    event(
        "meta",
        json!({
            "sessionId": session_id,
            "userMessage": user_message,
            "redactions": redactions,
        }),
    )
}

pub fn delta_event(text: &str) -> Event {
    event("delta", json!({ "text": text }))
}

pub fn done_event(message: &ChatMessage) -> Event {
    event("done", json!({ "message": message }))
}

pub fn error_event(code: &str, message: &str) -> Event {
    event(
        "error",
        json!({ "error": { "code": code, "message": message } }),
    )
}
