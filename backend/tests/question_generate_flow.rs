//! M08 Phase 3 集成测试：AI 生成题候选、二次校验、未确认态与审核衔接。

mod support;

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{Value, json};
use sqlx::PgPool;

use support::{register_user, send_json, send_raw};

const INTERNAL_TOKEN: &str = "test-internal-token";

#[derive(Clone)]
struct StubCtx {
    captured: Arc<Mutex<Vec<Value>>>,
}

async fn stub_generate(
    State(ctx): State<StubCtx>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    assert_eq!(
        headers
            .get("x-internal-token")
            .and_then(|value| value.to_str().ok()),
        Some(INTERNAL_TOKEN)
    );
    ctx.captured.lock().expect("桩锁未中毒").push(payload);

    Json(json!({"code": "200", "message": "success", "data": questions_batch()})).into_response()
}

async fn spawn_stub() -> (String, Arc<Mutex<Vec<Value>>>) {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let ctx = StubCtx {
        captured: Arc::clone(&captured),
    };
    let app = Router::new()
        .route("/internal/questions/generate", post(stub_generate))
        .with_state(ctx);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定随机端口");
    let addr = listener.local_addr().expect("读取本地地址");
    tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });
    (format!("http://{addr}"), captured)
}

fn questions_batch() -> Value {
    json!({
        "questions": [
            {
                "question_type": "single_choice",
                "stem": "Rust 中一个值最多可以有多少个所有者?",
                "answer_payload": {"option_key": "A"},
                "options": [
                    {"option_key": "A", "content": "一个", "is_correct": true},
                    {"option_key": "B", "content": "任意多个", "is_correct": false}
                ],
                "analysis": "所有权规则保证同一时刻只有一个所有者。",
                "difficulty": 2
            },
            {
                "question_type": "single_choice",
                "stem": "借用检查器在什么阶段运行?",
                "answer_payload": {"option_key": "C"},
                "options": [
                    {"option_key": "C", "content": "编译期", "is_correct": true},
                    {"option_key": "D", "content": "运行期", "is_correct": false}
                ],
                "analysis": "借用检查发生在编译期。",
                "difficulty": 2
            }
        ],
        "model": "stub-model",
        "prompt_tokens": 10,
        "completion_tokens": 5
    })
}

fn invalid_batch() -> Value {
    json!({
        "questions": [
            {
                "question_type": "single_choice",
                "stem": "答案与选项不一致",
                "answer_payload": {"option_key": "B"},
                "options": [
                    {"option_key": "A", "content": "正确项", "is_correct": true},
                    {"option_key": "B", "content": "错误项", "is_correct": false}
                ],
                "analysis": "这条会被二次校验拒绝。"
            }
        ],
        "model": "stub-model"
    })
}

async fn create_content(app: &Router, token: &str, title: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/learning-contents",
        Some(token),
        Some(json!({"title": title, "content_type": "knowledge_point"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    envelope.data.unwrap()["item"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

#[sqlx::test]
async fn generates_pending_review_candidates_and_can_be_approved(pool: PgPool) {
    let (base_url, captured) = spawn_stub().await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-question@example.com").await;
    let content_id = create_content(&app, &token, "Rust 所有权").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/ai/questions/generate",
        Some(&token),
        Some(json!({
            "question_type": "single_choice",
            "count": 2,
            "content_id": content_id,
            "topic": "所有权与借用"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "生成候选应成功: {envelope:?}");
    let data = envelope.data.unwrap();
    assert_eq!(data["model"], "stub-model");
    let items = data["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    for item in items {
        assert_eq!(item["source"], "ai_generated");
        assert_eq!(item["review_status"], "pending_review");
        assert!(item["analysis"].is_string());
        assert_eq!(item["knowledge_points"][0]["content_id"], content_id);
    }

    {
        let captured = captured.lock().unwrap();
        assert_eq!(captured[0]["question_type"], "single_choice");
        assert_eq!(captured[0]["count"], 2);
        assert_eq!(captured[0]["content_title"], "Rust 所有权");
        assert_eq!(captured[0]["topic"], "所有权与借用");
    }

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/questions?review_status=pending_review",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 2);

    let histories: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM question_review_histories WHERE actor = 'ai' AND to_status = 'pending_review'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(histories, 2, "每题都必须留下 AI 审核留痕");

    let first_id = items[0]["id"].as_str().unwrap().to_string();
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/questions/{first_id}/review"),
        Some(&token),
        Some(json!({"action": "approve"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "用户确认应成功: {envelope:?}");
    assert_eq!(envelope.data.unwrap()["review_status"], "approved");
}

#[sqlx::test]
async fn invalid_ai_output_writes_no_questions(pool: PgPool) {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let ctx = StubCtx {
        captured: Arc::clone(&captured),
    };
    let app = Router::new()
        .route(
            "/internal/questions/generate",
            post(
                |State(ctx): State<StubCtx>, Json(payload): Json<Value>| async move {
                    ctx.captured.lock().unwrap().push(payload);
                    Json(json!({"code": "200", "message": "success", "data": invalid_batch()}))
                },
            ),
        )
        .with_state(ctx);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定随机端口");
    let addr = listener.local_addr().expect("读取本地地址");
    tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });

    let app = support::build_app_with_ai(pool, &format!("http://{addr}"), Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-question-invalid@example.com").await;

    let (status, envelope) = send_raw(
        &app,
        Method::POST,
        "/api/v1/ai/questions/generate",
        Some(&token),
        Some(json!({"question_type": "single_choice", "topic": "所有权"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(envelope["code"], "UPSTREAM_ERROR");

    let (status, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/questions", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 0);
}

#[sqlx::test]
async fn generation_is_owner_scoped_and_rejects_unsupported_types(pool: PgPool) {
    let (base_url, captured) = spawn_stub().await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let alice = register_user(&app, "ai-question-alice@example.com").await;
    let bob = register_user(&app, "ai-question-bob@example.com").await;
    let content_id = create_content(&app, &alice, "Alice 的知识点").await;

    let (status, _) = send_raw(
        &app,
        Method::POST,
        "/api/v1/ai/questions/generate",
        Some(&bob),
        Some(json!({
            "question_type": "single_choice",
            "content_id": content_id,
            "topic": "越权"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(captured.lock().unwrap().is_empty(), "越权不应调用模型");

    let (status, _) = send_raw(
        &app,
        Method::POST,
        "/api/v1/ai/questions/generate",
        Some(&alice),
        Some(json!({"question_type": "programming", "topic": "写代码"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(captured.lock().unwrap().is_empty(), "非法题型不应调用模型");
}
