use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::StatusCode;
use axum::http::header::{COOKIE, SET_COOKIE};
use learna_api::app::{AppState, build_app};
use learna_api::config::{AiProviderConfig, AppConfig};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_PASSWORD: &str = "correct horse battery staple";
const TEST_TIMEZONE: &str = "Asia/Shanghai";

/// H2 tests need a real PostgreSQL database. When TEST_DATABASE_URL is absent the
/// tests are skipped so `cargo test` still works in a database-less environment.
async fn test_pool() -> Option<PgPool> {
    let database_url = std::env::var("TEST_DATABASE_URL").ok()?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("connect to TEST_DATABASE_URL");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("apply migrations for the integration test database");

    Some(pool)
}

fn test_app(pool: PgPool) -> Router {
    let config = AppConfig {
        database_url: "postgres://example.invalid/test".to_owned(),
        api_bind: "127.0.0.1:0".parse().unwrap(),
        cookie_secure: false,
        ai: AiProviderConfig::Unconfigured,
    };

    build_app(AppState::new(pool, Arc::new(config)))
}

fn unique_email(tag: &str) -> String {
    format!("p1-{tag}-{}@example.com", Uuid::now_v7().simple())
}

fn json_request(method: &str, uri: &str, payload: &Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(payload.to_string()))
        .expect("valid JSON request")
}

fn register_request(email: &str, password: &str, timezone: &str) -> Request<Body> {
    json_request(
        "POST",
        "/api/v1/auth/register",
        &json!({
            "email": email,
            "password": password,
            "timezone": timezone,
        }),
    )
}

fn login_request(email: &str, password: &str) -> Request<Body> {
    json_request(
        "POST",
        "/api/v1/auth/login",
        &json!({ "email": email, "password": password }),
    )
}

fn me_request(cookie: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri("/api/v1/auth/me")
        .header(COOKIE, cookie)
        .body(Body::empty())
        .expect("valid me request")
}

fn logout_request(cookie: &str, csrf_token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(COOKIE, cookie);

    if let Some(token) = csrf_token {
        builder = builder.header("x-csrf-token", token);
    }

    builder.body(Body::empty()).expect("valid logout request")
}

async fn send(app: &Router, request: Request<Body>) -> axum::response::Response {
    app.clone()
        .oneshot(request)
        .await
        .expect("request completes")
}

async fn json_body(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("response body readable");
    serde_json::from_slice(&bytes).expect("response is JSON")
}

fn session_cookie(response: &axum::response::Response) -> String {
    let set_cookie = response
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .find_map(|value| value.to_str().ok())
        .expect("session Set-Cookie header");

    assert!(set_cookie.contains("learna_session="));
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Lax"));
    assert!(set_cookie.contains("Path=/"));

    set_cookie
        .split(';')
        .next()
        .expect("cookie pair before attributes")
        .to_owned()
}

#[tokio::test]
async fn protected_route_requires_a_session() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);

    let response = send(
        &app,
        Request::builder()
            .method("GET")
            .uri("/api/v1/auth/me")
            .body(Body::empty())
            .expect("valid request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let header_request_id = response
        .headers()
        .get("x-request-id")
        .expect("request id header")
        .to_str()
        .expect("ASCII request id")
        .to_owned();
    let body = json_body(response).await;
    assert_eq!(body["error"]["code"], "unauthorized");
    assert_eq!(
        body["error"]["requestId"].as_str(),
        Some(header_request_id.as_str())
    );
}

#[tokio::test]
async fn register_me_logout_flow_enforces_csrf_and_revokes_session() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let email = unique_email("flow");

    let response = send(&app, register_request(&email, TEST_PASSWORD, TEST_TIMEZONE)).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let cookie = session_cookie(&response);
    let body = json_body(response).await;
    let email_local_part = email.split_once('@').expect("email has @").0;
    assert_eq!(body["user"]["email"].as_str(), Some(email.as_str()));
    assert_eq!(body["user"]["displayName"].as_str(), Some(email_local_part));
    assert_eq!(body["user"]["timezone"].as_str(), Some(TEST_TIMEZONE));
    assert!(
        body["currentLearningDate"]
            .as_str()
            .is_some_and(|value| value.len() == 10)
    );
    let csrf_token = body["csrfToken"]
        .as_str()
        .expect("CSRF token in session response")
        .to_owned();

    // /auth/me works with the session cookie and returns the same CSRF token.
    let response = send(&app, me_request(&cookie)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["user"]["email"].as_str(), Some(email.as_str()));
    assert_eq!(body["csrfToken"].as_str(), Some(csrf_token.as_str()));

    // Unsafe requests without (or with a wrong) CSRF token are rejected.
    let response = send(&app, logout_request(&cookie, None)).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_body(response).await["error"]["code"], "csrf_failed");

    let response = send(&app, logout_request(&cookie, Some("wrong-token"))).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_body(response).await["error"]["code"], "csrf_failed");

    // A rejected CSRF request must not revoke the session.
    let response = send(&app, me_request(&cookie)).await;
    assert_eq!(response.status(), StatusCode::OK);

    // Logout needs the CSRF token, clears the cookie, and revokes the session.
    let response = send(&app, logout_request(&cookie, Some(&csrf_token))).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let clear_cookie = response
        .headers()
        .get(SET_COOKIE)
        .expect("clear Set-Cookie header")
        .to_str()
        .expect("ASCII clear cookie");
    assert!(clear_cookie.contains("learna_session="));
    assert!(clear_cookie.contains("Max-Age=0"));

    let response = send(&app, me_request(&cookie)).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(json_body(response).await["error"]["code"], "unauthorized");
}

#[tokio::test]
async fn login_rejects_bad_credentials_and_duplicate_email() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let email = unique_email("login");

    let response = send(&app, register_request(&email, TEST_PASSWORD, TEST_TIMEZONE)).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    // Duplicate registration is a conflict, independent of casing.
    let response = send(
        &app,
        register_request(&email.to_uppercase(), TEST_PASSWORD, TEST_TIMEZONE),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let body = json_body(response).await;
    assert_eq!(body["error"]["code"], "email_taken");
    assert_eq!(body["error"]["details"][0]["field"], "email");

    // Unknown email and wrong password must be indistinguishable.
    for (candidate_email, candidate_password) in [
        (unique_email("missing"), TEST_PASSWORD.to_owned()),
        (email.clone(), "not the right password".to_owned()),
    ] {
        let response = send(&app, login_request(&candidate_email, &candidate_password)).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            json_body(response).await["error"]["code"],
            "invalid_credentials"
        );
    }

    // Valid credentials create a new working session.
    let response = send(&app, login_request(&email, TEST_PASSWORD)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let cookie = session_cookie(&response);
    let body = json_body(response).await;
    assert_eq!(body["user"]["email"].as_str(), Some(email.as_str()));
    assert!(
        body["csrfToken"]
            .as_str()
            .is_some_and(|value| !value.is_empty())
    );

    let response = send(&app, me_request(&cookie)).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        json_body(response).await["user"]["email"].as_str(),
        Some(email.as_str())
    );
}

#[tokio::test]
async fn registration_validation_errors_are_structured() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);

    let response = send(
        &app,
        register_request("not-an-email", "short", "Mars/Olympus"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = json_body(response).await;
    assert_eq!(body["error"]["code"], "validation_error");
    assert_eq!(body["error"]["details"].as_array().map(Vec::len), Some(3));

    let response = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/v1/auth/register")
            .header("content-type", "application/json")
            .body(Body::from("{not valid json"))
            .expect("valid request"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(response).await["error"]["code"],
        "validation_error"
    );
}
