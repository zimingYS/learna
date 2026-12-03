//! 集成测试公共支撑：AppState 构造、HTTP 请求助手、信封解析
// 镜像字段供各测试二进制按需读取，统一豁免死码告警
#![allow(dead_code)]

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use backend::app_state::AppState;
use backend::config::AppConfig;
use backend::infrastructure::ai_client::AiClient;
use backend::infrastructure::storage::LocalStorage;
use backend::router::routes::build_router;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::path::PathBuf;
use std::sync::Arc;
use tower::ServiceExt;

/// 统一响应信封（测试侧镜像）
#[derive(Debug, serde::Deserialize)]
pub struct Envelope<T> {
    pub code: String,
    pub message: String,
    pub data: Option<T>,
    pub request_id: String,
}

/// 认证响应数据（测试侧镜像）
#[derive(Debug, serde::Deserialize)]
pub struct AuthData {
    pub token: String,
    pub user: UserData,
}

/// 用户响应数据（测试侧镜像）
#[derive(Debug, serde::Deserialize)]
pub struct UserData {
    pub id: String,
    pub email: String,
    pub display_name: String,
}

/// 用注入的测试数据库构建完整 Router（含全部中间件）
pub fn build_app(pool: PgPool) -> Router {
    build_app_with_ai(pool, "http://ai-service.invalid", None)
}

/// 指定 ai-service 地址构建 Router。
///
/// AI 相关用例起本地桩服务并把地址指过去，才能真实走一遍
/// reqwest → 信封反序列化 → 结构校验这一段，而不是把 AiClient mock 掉。
pub fn build_app_with_ai(pool: PgPool, ai_base_url: &str, ai_token: Option<&str>) -> Router {
    build_app_full(pool, ai_base_url, ai_token, None)
}

/// 带加密主密钥的构建器：用户 AI 配置用例需要能加解密密钥。
pub fn build_app_with_ai_and_master(
    pool: PgPool,
    ai_base_url: &str,
    ai_token: Option<&str>,
    master_key: Option<&str>,
) -> Router {
    build_app_full(pool, ai_base_url, ai_token, master_key)
}

fn build_app_full(
    pool: PgPool,
    ai_base_url: &str,
    ai_token: Option<&str>,
    master_key: Option<&str>,
) -> Router {
    let config = AppConfig {
        app_env: "test".to_string(),
        app_host: "127.0.0.1".to_string(),
        app_port: 0,
        database_url: "postgres://test".to_string(),
        database_max_connections: 5,
        ai_service_base_url: ai_base_url.to_string(),
        ai_service_token: ai_token.map(str::to_string),
        encryption_master_key: master_key.map(str::to_string),
        storage_provider: "local".to_string(),
        storage_root_dir: PathBuf::from("./data/test"),
        jwt_secret: "test-secret".to_string(),
    };

    let ai_client = AiClient::new(
        config.ai_service_base_url.clone(),
        config.ai_service_token.clone(),
    )
    .expect("测试用 AiClient 构造不应失败");

    build_router(AppState {
        db: pool,
        config: Arc::new(config),
        ai_client,
        storage: Arc::new(LocalStorage::new(PathBuf::from("./data/test"))),
    })
}

/// 发送 JSON 请求并解析信封
pub async fn send_json<T: DeserializeOwned>(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Envelope<T>) {
    let (status, value) = send_raw(app, method.clone(), uri, token, body).await;
    let envelope = serde_json::from_value(value)
        .unwrap_or_else(|e| panic!("响应体不是合法信封: {e}; {method} {uri}"));

    (status, envelope)
}

/// 发送 JSON 请求，返回状态码与原始 JSON 体（用于非信封响应）
pub async fn send_raw(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let text = body.map(|value| value.to_string()).unwrap_or_default();
    send_text(app, method, uri, token, Some("application/json"), &text).await
}

/// 发送任意文本请求；`content_type` 为 `None` 时不带 Content-Type，用于覆盖 JSON 提取器拒绝路径。
pub async fn send_text(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    content_type: Option<&str>,
    body: &str,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);

    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    if let Some(content_type) = content_type {
        builder = builder.header("content-type", content_type);
    }

    let request = builder
        .body(if body.is_empty() {
            Body::empty()
        } else {
            Body::from(body.to_string())
        })
        .expect("构建请求失败");

    let response = app.clone().oneshot(request).await.expect("路由应响应");
    let status = response.status();

    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("读取响应体失败");

    if bytes.is_empty() {
        return (status, Value::Null);
    }

    let value = serde_json::from_slice(&bytes).unwrap_or_else(|e| {
        panic!(
            "响应体不是 JSON: {e}; status={status}; body={}",
            String::from_utf8_lossy(&bytes)
        )
    });

    (status, value)
}

/// 注册测试用户并返回 token
pub async fn register_user(app: &Router, email: &str) -> String {
    let (status, envelope) = send_json::<AuthData>(
        app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": email,
            "password": "passw0rd",
            "display_name": "测试用户"
        })),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.code, "200");
    envelope.data.expect("注册应返回认证数据").token
}
