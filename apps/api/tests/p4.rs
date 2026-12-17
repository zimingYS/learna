use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, COOKIE, SET_COOKIE};
use axum::http::{Request, StatusCode};
use axum::response::Response;
use chrono::NaiveDate;
use learna_api::app::{AppState, build_app};
use learna_api::config::{AiProviderConfig, AppConfig};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_PASSWORD: &str = "correct horse battery staple";
const TEST_TIMEZONE: &str = "Asia/Shanghai";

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

fn test_app(pool: PgPool, ai: AiProviderConfig) -> Router {
    let config = AppConfig {
        database_url: "postgres://example.invalid/test".to_owned(),
        api_bind: "127.0.0.1:0".parse().unwrap(),
        cookie_secure: false,
        ai,
    };

    build_app(AppState::new(pool, Arc::new(config)))
}

struct Session {
    cookie: String,
    csrf: String,
    today: NaiveDate,
}

fn unique_email(tag: &str) -> String {
    format!("p4-{tag}-{}@example.com", Uuid::now_v7().simple())
}

async fn send(app: &Router, request: Request<Body>) -> Response {
    app.clone()
        .oneshot(request)
        .await
        .expect("request completes")
}

async fn send_json(
    app: &Router,
    method: &str,
    uri: &str,
    session: Option<&Session>,
    payload: Option<Value>,
) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);

    if let Some(session) = session {
        builder = builder
            .header(COOKIE, &session.cookie)
            .header("x-csrf-token", &session.csrf);
    }

    let body = match payload {
        Some(payload) => {
            builder = builder.header("content-type", "application/json");
            Body::from(payload.to_string())
        }
        None => Body::empty(),
    };

    send(app, builder.body(body).expect("valid JSON request")).await
}

async fn body_text(response: Response) -> String {
    let bytes = to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .expect("response body readable");
    String::from_utf8(bytes.to_vec()).expect("response is UTF-8")
}

async fn json_body(response: Response) -> Value {
    serde_json::from_str(&body_text(response).await).expect("response is JSON")
}

async fn expect_error(response: Response, status: StatusCode, code: &str) -> Value {
    assert_eq!(response.status(), status, "unexpected status");
    let body = json_body(response).await;
    assert_eq!(body["error"]["code"], code);
    body
}

fn session_cookie(response: &Response) -> String {
    let set_cookie = response
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .find_map(|value| value.to_str().ok())
        .expect("session Set-Cookie header");

    set_cookie
        .split(';')
        .next()
        .expect("cookie pair before attributes")
        .to_owned()
}

async fn register(app: &Router, tag: &str) -> Session {
    let email = unique_email(tag);
    let response = send_json(
        app,
        "POST",
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": email,
            "password": TEST_PASSWORD,
            "timezone": TEST_TIMEZONE,
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let cookie = session_cookie(&response);
    let body = json_body(response).await;

    Session {
        cookie,
        csrf: body["csrfToken"].as_str().unwrap().to_owned(),
        today: body["currentLearningDate"]
            .as_str()
            .unwrap()
            .parse::<NaiveDate>()
            .unwrap(),
    }
}

async fn create_project(app: &Router, session: &Session, name: &str) -> Value {
    let response = send_json(
        app,
        "POST",
        "/api/v1/projects",
        Some(session),
        Some(json!({ "name": name })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

fn parse_sse(raw: &str) -> Vec<(String, Value)> {
    raw.replace("\r\n", "\n")
        .split("\n\n")
        .filter_map(|block| {
            let mut event_name = None;
            let mut data = None;
            for line in block.lines() {
                if let Some(name) = line.strip_prefix("event:") {
                    event_name = Some(name.trim().to_owned());
                } else if let Some(payload) = line.strip_prefix("data:") {
                    data = Some(payload.trim().to_owned());
                }
            }
            match (event_name, data) {
                (Some(name), Some(payload)) => Some((
                    name,
                    serde_json::from_str::<Value>(&payload).expect("SSE JSON data"),
                )),
                _ => None,
            }
        })
        .collect()
}

async fn update_project(
    app: &Router,
    session: &Session,
    project_id: &str,
    payload: Value,
) -> Value {
    let response = send_json(
        app,
        "PATCH",
        &format!("/api/v1/projects/{project_id}"),
        Some(session),
        Some(payload),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    json_body(response).await
}

#[tokio::test]
async fn account_patch_updates_profile_and_rejects_bad_timezone() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool, AiProviderConfig::Mock);
    let session = register(&app, "account").await;

    let response = send_json(
        &app,
        "PATCH",
        "/api/v1/account",
        Some(&session),
        Some(json!({
            "displayName": "Updated Learner",
            "timezone": "America/New_York",
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["user"]["displayName"], "Updated Learner");
    assert_eq!(body["user"]["timezone"], "America/New_York");
    assert!(body["currentLearningDate"].is_string());

    let response = send_json(
        &app,
        "PATCH",
        "/api/v1/account",
        Some(&session),
        Some(json!({ "timezone": "Mars/Olympus" })),
    )
    .await;
    let body = expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    assert_eq!(body["error"]["details"][0]["field"], "timezone");
}

#[tokio::test]
async fn kb_tree_search_moves_and_account_isolation() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool, AiProviderConfig::Mock);
    let alice = register(&app, "kb-alice").await;
    let bob = register(&app, "kb-bob").await;

    let project = create_project(&app, &alice, "Calculus").await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/kb/folders"),
        Some(&alice),
        Some(json!({ "name": "Notes" })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let root_folder = json_body(response).await;
    let root_id = root_folder["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/kb/folders"),
        Some(&alice),
        Some(json!({ "name": "limits", "parentId": root_id })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let child_folder = json_body(response).await;
    let child_id = child_folder["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/kb/folders"),
        Some(&alice),
        Some(json!({ "name": "LIMITS", "parentId": root_id })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "folder_name_taken").await;

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/kb/folders/{root_id}"),
        Some(&alice),
        Some(json!({ "parentId": child_id })),
    )
    .await;
    expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/kb/documents"),
        Some(&alice),
        Some(json!({
            "title": "Limits",
            "folderId": child_id,
            "contentMd": "A calculus note. The limit of a function describes its behavior.",
            "aiExcluded": false,
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let document = json_body(response).await;
    let document_id = document["id"].as_str().unwrap().to_owned();
    assert_eq!(document["folderId"], child_id);
    assert_eq!(document["aiExcluded"], false);

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{project_id}/kb/tree"),
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let tree = json_body(response).await;
    assert_eq!(tree["folders"].as_array().unwrap().len(), 2);
    assert_eq!(tree["documents"].as_array().unwrap().len(), 1);
    assert_eq!(tree["documents"][0]["title"], "Limits");

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{project_id}/kb/search?q=calculus"),
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let search = json_body(response).await;
    let items = search["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], document_id);
    assert!(items[0]["snippet"].as_str().unwrap().contains("calculus"));

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{project_id}/kb/tree"),
        Some(&bob),
        None,
    )
    .await;
    expect_error(response, StatusCode::NOT_FOUND, "not_found").await;

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/kb/documents/{document_id}"),
        Some(&bob),
        None,
    )
    .await;
    expect_error(response, StatusCode::NOT_FOUND, "not_found").await;

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/kb/documents/{document_id}"),
        Some(&bob),
        Some(json!({ "title": "Stolen" })),
    )
    .await;
    expect_error(response, StatusCode::NOT_FOUND, "not_found").await;

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/kb/folders/{root_id}"),
        Some(&alice),
        None,
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "folder_not_empty").await;

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/kb/documents/{document_id}"),
        Some(&alice),
        Some(json!({
            "title": "Limits (edited)",
            "folderId": null,
            "aiExcluded": true,
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let updated = json_body(response).await;
    assert_eq!(updated["title"], "Limits (edited)");
    assert_eq!(updated["folderId"], Value::Null);
    assert_eq!(updated["aiExcluded"], true);

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/kb/documents/{document_id}"),
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await["title"], "Limits (edited)");

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/kb/documents/{document_id}"),
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/kb/documents/{document_id}"),
        Some(&alice),
        None,
    )
    .await;
    expect_error(response, StatusCode::NOT_FOUND, "not_found").await;

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/kb/folders/{child_id}"),
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/kb/folders/{root_id}"),
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn ai_chat_mock_sse_citations_parse_and_isolation() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool.clone(), AiProviderConfig::Mock);
    let unconfigured_app = test_app(pool, AiProviderConfig::Unconfigured);
    let alice = register(&app, "ai-alice").await;
    let bob = register(&app, "ai-bob").await;

    let math = create_project(&app, &alice, "Math").await;
    let math_id = math["id"].as_str().unwrap().to_owned();
    let _english = create_project(&app, &alice, "English").await;
    let hidden = create_project(&app, &alice, "Hidden").await;
    let hidden_id = hidden["id"].as_str().unwrap().to_owned();

    update_project(&app, &alice, &hidden_id, json!({ "aiExcluded": true })).await;

    let chat_uri = format!("/api/v1/projects/{math_id}/ai/chat");
    let response = send_json(
        &unconfigured_app,
        "POST",
        &chat_uri,
        Some(&alice),
        Some(json!({ "message": "hello" })),
    )
    .await;
    expect_error(
        response,
        StatusCode::SERVICE_UNAVAILABLE,
        "ai_not_configured",
    )
    .await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{hidden_id}/ai/chat"),
        Some(&alice),
        Some(json!({ "message": "hello" })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "ai_excluded").await;

    let message =
        "帮我回顾这个项目。我的手机号 13800138000，邮箱 student@example.com，验证码 123456。";
    let response = send_json(
        &app,
        "POST",
        &chat_uri,
        Some(&alice),
        Some(json!({ "message": message })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let headers = response.headers();
    assert!(
        headers
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("text/event-stream")),
        "chat response must be SSE"
    );
    assert_eq!(
        headers
            .get(CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-cache")
    );

    let events = parse_sse(&body_text(response).await);
    let names: Vec<&str> = events.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names.first(), Some(&"meta"));
    assert!(names.contains(&"delta"));
    assert_eq!(names.last(), Some(&"done"));

    let meta = &events.first().unwrap().1;
    let session_id = meta["sessionId"].as_str().unwrap().to_owned();
    assert_eq!(meta["userMessage"]["role"], "user");
    let redactions = meta["redactions"].as_array().unwrap();
    assert!(redactions.iter().any(|value| value == "phone_number"));
    assert!(redactions.iter().any(|value| value == "email"));
    assert!(redactions.iter().any(|value| value == "verification_code"));

    let done = &events.last().unwrap().1;
    let answer = done["message"]["content"].as_str().unwrap();
    assert!(answer.contains("[1]"));
    assert!(!answer.contains("13800138000"));
    assert!(!answer.contains("student@example.com"));
    assert!(!answer.contains("123456"));
    assert_eq!(done["message"]["role"], "assistant");
    let citations = done["message"]["citations"].as_array().unwrap();
    assert!(!citations.is_empty());
    assert_eq!(citations[0]["index"], 1);
    assert_eq!(citations[0]["type"], "project");
    assert_eq!(citations[0]["href"], format!("/projects/{math_id}"));

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{math_id}/ai/chat/sessions"),
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let sessions = json_body(response).await;
    assert_eq!(sessions["items"][0]["id"], session_id);

    let session_uri = format!("/api/v1/ai/chat/sessions/{session_id}");
    let response = send_json(&app, "GET", &session_uri, Some(&alice), None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let detail = json_body(response).await;
    assert_eq!(detail["messages"].as_array().unwrap().len(), 2);

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{math_id}/ai/chat/sessions"),
        Some(&bob),
        None,
    )
    .await;
    expect_error(response, StatusCode::NOT_FOUND, "not_found").await;

    let response = send_json(&app, "GET", &session_uri, Some(&bob), None).await;
    expect_error(response, StatusCode::NOT_FOUND, "not_found").await;

    let response = send_json(&app, "DELETE", &session_uri, Some(&bob), None).await;
    expect_error(response, StatusCode::NOT_FOUND, "not_found").await;

    let response = send_json(
        &app,
        "POST",
        "/api/v1/ai/parse-record",
        Some(&alice),
        Some(json!({
            "text": "Math 40 分钟，English 背单词 30 分钟",
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let parsed = json_body(response).await;
    assert_eq!(parsed["candidate"]["totalMinutes"], 70);
    assert_eq!(parsed["candidate"]["entries"].as_array().unwrap().len(), 2);
    assert_eq!(parsed["candidate"]["entries"][0]["projectName"], "Math");
    assert_eq!(parsed["candidate"]["entries"][1]["projectName"], "English");

    let response = send_json(
        &app,
        "POST",
        "/api/v1/ai/parse-record",
        Some(&alice),
        Some(json!({
            "text": "Math 40 分钟，手机号 13800138000。",
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let parsed_text = body_text(response).await;
    assert!(!parsed_text.contains("13800138000"));
    let parsed = serde_json::from_str::<Value>(&parsed_text).unwrap();
    assert!(
        parsed["redactions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "phone_number")
    );

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/archives/{}", alice.today),
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let archive = json_body(response).await;
    assert_eq!(archive["totalMinutes"], 0);
    assert_eq!(archive["sections"].as_array().unwrap().len(), 0);

    let response = send_json(&app, "DELETE", &session_uri, Some(&alice), None).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = send_json(&app, "GET", &session_uri, Some(&alice), None).await;
    expect_error(response, StatusCode::NOT_FOUND, "not_found").await;
}
