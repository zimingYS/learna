//! 横切测试：JSON 解析失败也必须返回统一信封（M01 §10 缺口 1）。

mod support;

use axum::http::{Method, StatusCode};
use serde_json::Value;
use sqlx::PgPool;

use support::{register_user, send_json, send_text};

fn assert_envelope(value: &Value) {
    assert!(value["code"].is_string());
    assert!(value["message"].is_string());
    assert!(value.get("data").is_some());
    assert!(
        value["request_id"]
            .as_str()
            .is_some_and(|id| !id.is_empty()),
        "解析失败也必须携带真实 request_id: {value}"
    );
}

#[sqlx::test]
async fn invalid_json_returns_unified_envelope(pool: PgPool) {
    let app = support::build_app(pool);

    let (status, value) = send_text(
        &app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some("application/json"),
        "{ not-json",
    )
    .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_envelope(&value);
    assert_eq!(value["code"], "VALIDATION_ERROR");
    assert!(value["data"].is_null());
}

#[sqlx::test]
async fn wrong_field_type_returns_unified_envelope(pool: PgPool) {
    let app = support::build_app(pool);

    let (status, value) = send_text(
        &app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some("application/json"),
        r#"{"email":"a@example.com","password":123,"display_name":"x"}"#,
    )
    .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_envelope(&value);
    assert_eq!(value["code"], "VALIDATION_ERROR");
}

#[sqlx::test]
async fn missing_content_type_returns_unified_envelope(pool: PgPool) {
    let app = support::build_app(pool);

    let (status, value) = send_text(
        &app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        None,
        r#"{"email":"a@example.com","password":"passw0rd","display_name":"x"}"#,
    )
    .await;

    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_envelope(&value);
    assert_eq!(value["code"], "VALIDATION_ERROR");
}

#[sqlx::test]
async fn optional_body_still_allows_empty_request(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "json-envelope@example.com").await;

    // 不存在的评价 → 业务 409（而不是提取器的 415/422），说明空 body 已成功提取为 None
    let (status, value) = send_text(
        &app,
        Method::POST,
        "/api/v1/mastery-assessments/00000000-0000-0000-0000-000000000000/reject",
        Some(&token),
        None,
        "",
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_envelope(&value);
    assert_eq!(value["code"], "CONFLICT");

    // 正常 JSON 路径仍需可用
    let (status, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/users/me", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.code, "200");
}
