//! M12-C AI 只读工具循环集成测试。
//!
//! ai-service 桩模拟两轮：第一轮返回 `list_projects` 工具调用，第二轮基于 tool 结果
//! 返回最终文本。验证 Rust 真的执行了只读工具并把结果回传模型。

mod support;

use std::sync::{Arc, Mutex};

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::{Method, StatusCode};
use axum::routing::post;
use serde_json::{Value, json};
use sqlx::PgPool;

use support::{build_app_with_ai, register_user, send_json};

const INTERNAL_TOKEN: &str = "test-internal-token";

#[derive(Clone)]
struct StubCtx {
    calls: Arc<Mutex<usize>>,
    captured: Arc<Mutex<Vec<Value>>>,
}

async fn stub_chat_tools(State(ctx): State<StubCtx>, Json(payload): Json<Value>) -> Json<Value> {
    ctx.captured.lock().expect("桩锁未中毒").push(payload);

    let mut calls = ctx.calls.lock().expect("桩锁未中毒");
    *calls += 1;
    let round = *calls;

    if round == 1 {
        Json(json!({
            "code": "200",
            "message": "success",
            "data": {
                "reply": null,
                "tool_calls": [{"id": "call_1", "name": "list_projects", "arguments": "{}"}],
                "model": "deepseek-chat"
            }
        }))
    } else {
        Json(json!({
            "code": "200",
            "message": "success",
            "data": {
                "reply": "你有 1 个项目",
                "tool_calls": [],
                "model": "deepseek-chat"
            }
        }))
    }
}

async fn spawn_tools_stub() -> (String, Arc<Mutex<usize>>, Arc<Mutex<Vec<Value>>>) {
    let calls = Arc::new(Mutex::new(0));
    let captured = Arc::new(Mutex::new(Vec::new()));
    let ctx = StubCtx {
        calls: Arc::clone(&calls),
        captured: Arc::clone(&captured),
    };
    let app = Router::new()
        .route("/internal/chat/tools", post(stub_chat_tools))
        .with_state(ctx);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定随机端口");
    let addr = listener.local_addr().expect("读取地址");
    tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });
    (format!("http://{addr}"), calls, captured)
}

async fn create_conversation(app: &Router, token: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/ai/conversations",
        Some(token),
        Some(json!({"title": "工具测试"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建会话应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn tool_loop_executes_read_only_tool_and_replies(pool: PgPool) {
    let (base_url, calls, captured) = spawn_tools_stub().await;
    let app = build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-tools@example.com").await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/projects",
        Some(&token),
        Some(json!({"name": "数学"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let conversation_id = create_conversation(&app, &token).await;
    let (status, result) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/ai/conversations/{conversation_id}/messages"),
        Some(&token),
        Some(json!({"content": "我有几个项目?"})),
    )
    .await;

    assert_eq!(status, StatusCode::OK, "工具对话应成功: {result:?}");
    assert_eq!(
        result.data.unwrap()["assistant_message"]["content"],
        "你有 1 个项目"
    );
    assert_eq!(*calls.lock().unwrap(), 2, "应恰好两轮模型调用");

    let captured = captured.lock().expect("桩锁未中毒");
    let second_round = captured[1]["messages"].to_string();
    assert!(
        second_round.contains("\"role\":\"tool\""),
        "第二轮应包含 tool 消息"
    );
    assert!(second_round.contains("数学"), "工具结果应包含真实项目名");
}
