//! M12 Phase 2 集成测试：AI 路线草案生成的归属、二次校验与落库。

mod support;

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use support::{register_user, send_json, send_raw};

const INTERNAL_TOKEN: &str = "test-internal-token";

#[derive(Clone)]
struct StubCtx {
    captured: Arc<Mutex<Vec<Value>>>,
    roadmap_data: Value,
    roadmap_status: StatusCode,
}

async fn stub_status() -> Json<Value> {
    Json(
        json!({"code": "200", "message": "success", "data": {"llm_configured": true, "model": "stub"}}),
    )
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

    if ctx.roadmap_status != StatusCode::OK {
        return (
            ctx.roadmap_status,
            Json(json!({"code": "AI_NOT_CONFIGURED", "message": "未配置", "data": null})),
        )
            .into_response();
    }

    Json(json!({"code": "200", "message": "success", "data": ctx.roadmap_data})).into_response()
}

async fn spawn_stub(
    roadmap_data: Value,
    roadmap_status: StatusCode,
) -> (String, Arc<Mutex<Vec<Value>>>) {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let ctx = StubCtx {
        captured: Arc::clone(&captured),
        roadmap_data,
        roadmap_status,
    };
    let app = Router::new()
        .route("/internal/status", get(stub_status))
        .route("/internal/roadmaps/generate", post(stub_generate))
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

fn valid_roadmap_data() -> Value {
    json!({
        "summary": "先打基础，再做项目",
        "stages": [
            {"name": "基础语法", "description": "变量、类型与控制流"},
            {"name": "异步编程", "description": "Future、tokio 与并发"}
        ],
        "model": "stub-model",
        "prompt_tokens": 10,
        "completion_tokens": 5
    })
}

async fn create_project(app: &Router, token: &str, name: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/projects",
        Some(token),
        Some(json!({"name": name})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn generate_roadmap_creates_draft_and_stages(pool: PgPool) {
    let (base_url, captured) = spawn_stub(valid_roadmap_data(), StatusCode::OK).await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-roadmap@example.com").await;
    let project_id = create_project(&app, &token, "Rust 学习").await;

    sqlx::query(
        "INSERT INTO project_goals (project_id, title, goal_type) VALUES ($1, $2, 'outcome')",
    )
    .bind(Uuid::parse_str(&project_id).expect("项目 ID 应为 UUID"))
    .bind("掌握异步编程")
    .execute(&pool)
    .await
    .expect("插入项目目标");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/ai/roadmaps/generate",
        Some(&token),
        Some(json!({
            "project_id": project_id,
            "goal_description": "三个月掌握 Rust 异步编程"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "生成路线应成功: {envelope:?}");
    let data = envelope.data.unwrap();
    assert_eq!(data["roadmap"]["status"], "draft");
    assert_eq!(data["roadmap"]["source"], "ai");
    assert_eq!(data["roadmap"]["version"], 1);
    assert_eq!(data["stages"].as_array().unwrap().len(), 2);
    assert_eq!(data["stages"][0]["name"], "基础语法");
    assert_eq!(data["model"], "stub-model");

    {
        let captured = captured.lock().unwrap();
        assert_eq!(captured[0]["project_name"], "Rust 学习");
        assert_eq!(captured[0]["goal_description"], "三个月掌握 Rust 异步编程");
        assert_eq!(captured[0]["existing_stage_count"], 0);
        assert_eq!(captured[0]["project_context"]["name"], "Rust 学习");
        assert_eq!(
            captured[0]["project_context"]["goals"][0]["title"],
            "掌握异步编程"
        );
    }

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/roadmaps"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 1);
}

#[sqlx::test]
async fn invalid_ai_output_does_not_write_roadmap(pool: PgPool) {
    let (base_url, _captured) = spawn_stub(
        json!({
            "summary": "空草案",
            "stages": [],
            "model": "stub-model"
        }),
        StatusCode::OK,
    )
    .await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-roadmap-invalid@example.com").await;
    let project_id = create_project(&app, &token, "空草案项目").await;

    let (status, envelope) = send_raw(
        &app,
        Method::POST,
        "/api/v1/ai/roadmaps/generate",
        Some(&token),
        Some(json!({"project_id": project_id, "goal_description": "学习计划"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(envelope["code"], "UPSTREAM_ERROR");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/roadmaps"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 0);
}

#[sqlx::test]
async fn roadmap_generation_is_owner_scoped(pool: PgPool) {
    let (base_url, captured) = spawn_stub(valid_roadmap_data(), StatusCode::OK).await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let alice = register_user(&app, "ai-roadmap-alice@example.com").await;
    let bob = register_user(&app, "ai-roadmap-bob@example.com").await;
    let project_id = create_project(&app, &alice, "Alice 项目").await;

    let (status, _) = send_raw(
        &app,
        Method::POST,
        "/api/v1/ai/roadmaps/generate",
        Some(&bob),
        Some(json!({"project_id": project_id, "goal_description": "越权"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(captured.lock().unwrap().is_empty(), "越权不应调用模型");
}
