use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use learna_api::app::{AppState, build_app};
use learna_api::config::{AiProviderConfig, AppConfig};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

fn test_state() -> AppState {
    let database_url = "postgres://learna:learna@127.0.0.1:1/learna";
    let pool = PgPoolOptions::new()
        .connect_lazy(database_url)
        .expect("valid pool configuration");
    let config = AppConfig {
        database_url: database_url.to_owned(),
        api_bind: "127.0.0.1:0".parse().unwrap(),
        cookie_secure: false,
        ai: AiProviderConfig::Unconfigured,
    };

    AppState::new(pool, Arc::new(config))
}

#[tokio::test]
async fn healthz_returns_ok_with_request_id() {
    let response = build_app(test_state())
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("request completes");

    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .headers()
            .get("x-request-id")
            .is_some_and(|value| !value.is_empty())
    );

    let body = to_bytes(response.into_body(), 1024)
        .await
        .expect("health response body");
    let json: serde_json::Value = serde_json::from_slice(&body).expect("JSON response");
    assert_eq!(json["status"], "ok");
}
