//! M12-B AI 对话集成测试：会话/消息持久化、自动标题、跨用户隔离、删除级联。
//!
//! ai-service 用本地 axum 桩顶替 `/internal/chat` 与 `/internal/chat/tools`，
//! 真实走 reqwest → 信封反序列化。

mod support;

use axum::Json;
use axum::Router;
use axum::http::{Method, StatusCode};
use axum::routing::post;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use support::{build_app_with_ai, register_user, send_json, send_raw};

async fn stub_chat() -> Json<Value> {
    Json(json!({
        "code": "200",
        "message": "success",
        "data": {"reply": "建议先完成今天的复习。", "model": "deepseek-chat"}
    }))
}

async fn spawn_chat_stub() -> String {
    let app = Router::new()
        .route("/internal/chat", post(stub_chat))
        .route("/internal/chat/tools", post(stub_chat));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定随机端口");
    let addr = listener.local_addr().expect("读取地址");
    tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });
    format!("http://{addr}")
}

async fn create_conversation(app: &Router, token: &str, body: Value) -> Value {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/ai/conversations",
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建会话应成功: {envelope:?}");
    envelope.data.expect("创建应返回会话")
}

async fn send_chat(app: &Router, token: &str, id: &str, content: &str) -> (StatusCode, Value) {
    send_raw(
        app,
        Method::POST,
        &format!("/api/v1/ai/conversations/{id}/messages"),
        Some(token),
        Some(json!({"content": content})),
    )
    .await
}

#[sqlx::test]
async fn conversation_persists_user_and_assistant_messages(pool: PgPool) {
    let base_url = spawn_chat_stub().await;
    let app = build_app_with_ai(pool.clone(), &base_url, None);
    let token = register_user(&app, "chat-flow@example.com").await;

    let conversation = create_conversation(&app, &token, json!({"title": "学习规划"})).await;
    let id = conversation["id"].as_str().unwrap().to_string();

    let (status, result) = send_chat(&app, &token, &id, "帮我看看今天该做什么").await;
    assert_eq!(status, StatusCode::OK, "发送消息应成功: {result:?}");
    assert_eq!(result["data"]["user_message"]["role"], "user");
    assert_eq!(
        result["data"]["user_message"]["content"],
        "帮我看看今天该做什么"
    );
    assert_eq!(result["data"]["assistant_message"]["role"], "assistant");
    assert_eq!(
        result["data"]["assistant_message"]["content"],
        "建议先完成今天的复习。"
    );

    let (status, list) = send_raw(
        &app,
        Method::GET,
        &format!("/api/v1/ai/conversations/{id}/messages"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["data"]["items"].as_array().unwrap().len(), 2);

    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM ai_messages WHERE conversation_id = $1")
            .bind(Uuid::parse_str(&id).unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 2);
}

#[sqlx::test]
async fn default_title_becomes_first_message(pool: PgPool) {
    let base_url = spawn_chat_stub().await;
    let app = build_app_with_ai(pool, &base_url, None);
    let token = register_user(&app, "chat-title@example.com").await;

    let conversation = create_conversation(&app, &token, json!({})).await;
    let id = conversation["id"].as_str().unwrap().to_string();
    assert_eq!(conversation["title"], "新对话");

    let (status, result) = send_chat(&app, &token, &id, "帮我总结这周的学习情况").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        result["data"]["conversation_title"],
        "帮我总结这周的学习情况"
    );

    let (status, detail) = send_raw(
        &app,
        Method::GET,
        &format!("/api/v1/ai/conversations/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["data"]["title"], "帮我总结这周的学习情况");
}

#[sqlx::test]
async fn conversations_are_isolated_between_users(pool: PgPool) {
    let base_url = spawn_chat_stub().await;
    let app = build_app_with_ai(pool, &base_url, None);
    let alice = register_user(&app, "chat-alice@example.com").await;
    let bob = register_user(&app, "chat-bob@example.com").await;

    let conversation = create_conversation(&app, &alice, json!({"title": "alice 的对话"})).await;
    let id = conversation["id"].as_str().unwrap().to_string();

    let (status, _) = send_raw(
        &app,
        Method::GET,
        &format!("/api/v1/ai/conversations/{id}/messages"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "他人对话不得可见");

    let (status, list) = send_raw(
        &app,
        Method::GET,
        "/api/v1/ai/conversations",
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["data"]["total"], 0);
}

#[sqlx::test]
async fn blank_message_is_422(pool: PgPool) {
    let base_url = spawn_chat_stub().await;
    let app = build_app_with_ai(pool, &base_url, None);
    let token = register_user(&app, "chat-blank@example.com").await;
    let conversation = create_conversation(&app, &token, json!({})).await;
    let id = conversation["id"].as_str().unwrap().to_string();

    let (status, body) = send_chat(&app, &token, &id, "   ").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "VALIDATION_ERROR");
}

#[sqlx::test]
async fn delete_conversation_cascades_messages(pool: PgPool) {
    let base_url = spawn_chat_stub().await;
    let app = build_app_with_ai(pool.clone(), &base_url, None);
    let token = register_user(&app, "chat-delete@example.com").await;
    let conversation = create_conversation(&app, &token, json!({})).await;
    let id = conversation["id"].as_str().unwrap().to_string();
    send_chat(&app, &token, &id, "你好").await;

    let (status, _) = send_raw(
        &app,
        Method::DELETE,
        &format!("/api/v1/ai/conversations/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM ai_messages WHERE conversation_id = $1")
            .bind(Uuid::parse_str(&id).unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 0, "删除会话必须级联清理消息");
}
