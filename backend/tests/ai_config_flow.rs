//! M12-A 用户级 AI 配置集成测试。
//!
//! 覆盖：未配置为 false、保存后脱敏回显、更新不清空密钥、跨用户隔离、
//! 删除、未认证拒绝、缺少主密钥 fail-closed、连接测试往返、非法 Base URL 拒绝。
//! ai-service 用本地 axum 桩顶替，真实走一遍 reqwest → 信封反序列化。

mod support;

use axum::Json;
use axum::Router;
use axum::http::{Method, StatusCode};
use axum::routing::post;
use serde_json::{Value, json};
use sqlx::PgPool;

use support::{build_app_with_ai_and_master, register_user, send_json, send_raw};

const MASTER: &str = "unit-test-master-key";
const RAW_KEY: &str = "sk-super-secret-1234";

// ==================== ai-service 桩 ====================

async fn stub_llm_test() -> Json<Value> {
    Json(json!({
        "code": "200",
        "message": "success",
        "data": {"ok": true, "model": "deepseek-chat", "latency_ms": 42, "reason": null}
    }))
}

async fn spawn_llm_stub() -> String {
    let app = Router::new().route("/internal/llm/test", post(stub_llm_test));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定随机端口");
    let addr = listener.local_addr().expect("读取地址");
    tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });
    format!("http://{addr}")
}

// ==================== 助手 ====================

fn config_body(model: &str, key: Option<&str>) -> Value {
    let mut body = json!({
        "provider": "deepseek",
        "base_url": "https://api.deepseek.com",
        "model": model,
    });
    if let Some(key) = key {
        body["api_key"] = json!(key);
    }
    body
}

async fn put_config(app: &Router, token: &str, body: Value) -> (StatusCode, Value) {
    send_raw(
        app,
        Method::PUT,
        "/api/v1/ai/config",
        Some(token),
        Some(body),
    )
    .await
}

async fn get_config(app: &Router, token: Option<&str>) -> (StatusCode, Value) {
    send_raw(app, Method::GET, "/api/v1/ai/config", token, None).await
}

// ==================== 用例 ====================

#[sqlx::test]
async fn get_config_when_unconfigured_is_false(pool: PgPool) {
    let app = build_app_with_ai_and_master(pool, "http://ai.invalid", None, Some(MASTER));
    let token = register_user(&app, "aicfg-empty@example.com").await;

    let (status, body) = get_config(&app, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["configured"], false);
    assert_eq!(body["data"]["has_key"], false);
}

#[sqlx::test]
async fn save_then_read_never_exposes_plaintext_key(pool: PgPool) {
    let app = build_app_with_ai_and_master(pool.clone(), "http://ai.invalid", None, Some(MASTER));
    let token = register_user(&app, "aicfg-save@example.com").await;

    let (status, body) =
        put_config(&app, &token, config_body("deepseek-chat", Some(RAW_KEY))).await;
    assert_eq!(status, StatusCode::OK, "保存应成功: {body:?}");
    assert_eq!(body["data"]["configured"], true);
    assert_eq!(body["data"]["api_key_masked"], "••••••1234");
    // 响应体任何位置都不得出现明文密钥
    assert!(!body.to_string().contains(RAW_KEY));

    // 库里存的是密文，且不等于明文
    let cipher: String = sqlx::query_scalar(
        "SELECT api_key_ciphertext FROM user_ai_configs \
         WHERE owner_id = (SELECT id FROM users WHERE email = $1)",
    )
    .bind("aicfg-save@example.com")
    .fetch_one(&pool)
    .await
    .expect("应能查到密文");
    assert_ne!(cipher, RAW_KEY);
    assert!(!cipher.contains("super-secret"));

    // 再次读取仍只回掩码
    let (_, read) = get_config(&app, Some(&token)).await;
    assert_eq!(read["data"]["api_key_masked"], "••••••1234");
    assert!(!read.to_string().contains(RAW_KEY));
}

#[sqlx::test]
async fn update_without_key_keeps_existing_key(pool: PgPool) {
    let app = build_app_with_ai_and_master(pool, "http://ai.invalid", None, Some(MASTER));
    let token = register_user(&app, "aicfg-update@example.com").await;

    put_config(&app, &token, config_body("deepseek-chat", Some(RAW_KEY))).await;

    // 不带 api_key 更新模型：密钥应保留，模型应更新
    let (status, body) = put_config(&app, &token, config_body("deepseek-reasoner", None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["model"], "deepseek-reasoner");
    assert_eq!(body["data"]["api_key_masked"], "••••••1234");
}

#[sqlx::test]
async fn configs_are_isolated_between_users(pool: PgPool) {
    let app = build_app_with_ai_and_master(pool, "http://ai.invalid", None, Some(MASTER));
    let alice = register_user(&app, "aicfg-alice@example.com").await;
    let bob = register_user(&app, "aicfg-bob@example.com").await;

    put_config(&app, &alice, config_body("deepseek-chat", Some(RAW_KEY))).await;

    let (status, body) = get_config(&app, Some(&bob)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["configured"], false, "他人配置不得可见");
}

#[sqlx::test]
async fn delete_clears_config(pool: PgPool) {
    let app = build_app_with_ai_and_master(pool, "http://ai.invalid", None, Some(MASTER));
    let token = register_user(&app, "aicfg-delete@example.com").await;
    put_config(&app, &token, config_body("deepseek-chat", Some(RAW_KEY))).await;

    let (status, _) = send_raw(
        &app,
        Method::DELETE,
        "/api/v1/ai/config",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (_, body) = get_config(&app, Some(&token)).await;
    assert_eq!(body["data"]["configured"], false);
}

#[sqlx::test]
async fn unauthenticated_is_rejected(pool: PgPool) {
    let app = build_app_with_ai_and_master(pool, "http://ai.invalid", None, Some(MASTER));

    let (status, _) = get_config(&app, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn missing_master_key_fails_closed(pool: PgPool) {
    // 未配置 ENCRYPTION_MASTER_KEY 时拒绝保存密钥，绝不降级为明文存储
    let app = build_app_with_ai_and_master(pool, "http://ai.invalid", None, None);
    let token = register_user(&app, "aicfg-nomaster@example.com").await;

    let (status, body) =
        put_config(&app, &token, config_body("deepseek-chat", Some(RAW_KEY))).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "SERVICE_UNAVAILABLE");
    assert!(!body.to_string().contains(RAW_KEY));
}

#[sqlx::test]
async fn invalid_base_url_is_422(pool: PgPool) {
    let app = build_app_with_ai_and_master(pool, "http://ai.invalid", None, Some(MASTER));
    let token = register_user(&app, "aicfg-badurl@example.com").await;

    let body = json!({
        "provider": "custom",
        "base_url": "api.example.com",
        "model": "m",
        "api_key": RAW_KEY,
    });
    let (status, _) = put_config(&app, &token, body).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn test_endpoint_performs_real_roundtrip(pool: PgPool) {
    let base_url = spawn_llm_stub().await;
    let app = build_app_with_ai_and_master(pool, &base_url, None, Some(MASTER));
    let token = register_user(&app, "aicfg-test@example.com").await;
    put_config(&app, &token, config_body("deepseek-chat", Some(RAW_KEY))).await;

    // 空请求体 → 用已保存配置发起一次真实往返
    let (status, body) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/ai/config/test",
        Some(&token),
        Some(json!({})),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.data.unwrap()["ok"], true);
}
