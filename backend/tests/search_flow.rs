//! 全局搜索集成测试：跨项目/任务命中、路由可跳转、用户隔离、空关键词 422。

mod support;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use support::{build_app, register_user, send_json, send_raw};

async fn create_project(app: &axum::Router, token: &str, name: &str) -> String {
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
async fn search_finds_project_and_task_with_routes(pool: PgPool) {
    let app = build_app(pool);
    let token = register_user(&app, "search-a@example.com").await;
    let project_id = create_project(&app, &token, "Rust 学习").await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/tasks"),
        Some(&token),
        Some(json!({"title": "复习 Rust 所有权"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = send_raw(
        &app,
        Method::GET,
        "/api/v1/search?q=Rust",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = body["data"]["items"].as_array().unwrap();
    assert!(items.iter().any(|item| item["kind"] == "project"));
    assert!(items.iter().any(|item| item["kind"] == "task"));

    let task = items.iter().find(|item| item["kind"] == "task").unwrap();
    assert_eq!(task["title"], "复习 Rust 所有权");
    assert_eq!(task["project_name"], "Rust 学习");
    assert!(
        task["route"]
            .as_str()
            .unwrap()
            .starts_with(&format!("/projects/{project_id}/tasks/"))
    );
}

#[sqlx::test]
async fn search_is_isolated_between_users(pool: PgPool) {
    let app = build_app(pool);
    let alice = register_user(&app, "search-alice@example.com").await;
    let bob = register_user(&app, "search-bob@example.com").await;
    create_project(&app, &alice, "Rust 学习").await;

    let (status, body) =
        send_raw(&app, Method::GET, "/api/v1/search?q=Rust", Some(&bob), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["total"], 0, "不得搜索到他人数据");
}

#[sqlx::test]
async fn blank_query_is_422(pool: PgPool) {
    let app = build_app(pool);
    let token = register_user(&app, "search-blank@example.com").await;

    let (status, body) = send_raw(
        &app,
        Method::GET,
        "/api/v1/search?q=%20",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "VALIDATION_ERROR");
}
