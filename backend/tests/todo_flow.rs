//! M13 待办集成测试：完成写 completed_at、今日/逾期筛选、跨用户隔离、
//! 删除、非法输入、与项目任务严格分离。

mod support;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use support::{register_user, send_json, send_raw};

async fn create_todo(app: &axum::Router, token: &str, body: Value) -> Value {
    let (status, envelope) =
        send_json::<Value>(app, Method::POST, "/api/v1/todos", Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "创建待办应成功: {envelope:?}");
    envelope.data.expect("创建应返回待办")
}

async fn patch_todo(app: &axum::Router, token: &str, id: &str, body: Value) -> (StatusCode, Value) {
    send_raw(
        app,
        Method::PATCH,
        &format!("/api/v1/todos/{id}"),
        Some(token),
        Some(body),
    )
    .await
}

#[sqlx::test]
async fn complete_writes_completed_at_and_reopen_clears_it(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "todo-complete@example.com").await;

    let item = create_todo(
        &app,
        &token,
        json!({"title": " 买教材 ", "due_date": "2026-12-04"}),
    )
    .await;
    assert_eq!(item["title"], "买教材");
    assert_eq!(item["status"], "open");
    assert!(item["completed_at"].is_null(), "新建待办不应有完成时间");
    let id = item["id"].as_str().unwrap().to_string();

    let (status, body) = patch_todo(&app, &token, &id, json!({"status": "done"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["status"], "done");
    assert!(
        body["data"]["completed_at"].as_str().is_some(),
        "勾选完成必须写 completed_at"
    );

    let completed_at: Option<chrono::DateTime<chrono::Utc>> =
        sqlx::query_scalar("SELECT completed_at FROM todos WHERE id = $1")
            .bind(Uuid::parse_str(&id).unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(completed_at.is_some(), "数据库 completed_at 不得为空");

    let (status, body) = patch_todo(&app, &token, &id, json!({"status": "open"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["status"], "open");
    assert!(
        body["data"]["completed_at"].is_null(),
        "取消完成必须清空 completed_at"
    );
}

#[sqlx::test]
async fn views_filter_today_and_overdue(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "todo-views@example.com").await;

    create_todo(
        &app,
        &token,
        json!({"title": "今天到期", "due_date": "2026-12-04"}),
    )
    .await;
    create_todo(
        &app,
        &token,
        json!({"title": "已经逾期", "due_date": "2026-12-01"}),
    )
    .await;
    create_todo(&app, &token, json!({"title": "没有日期"})).await;

    let (status, today) = send_raw(
        &app,
        Method::GET,
        "/api/v1/todos?view=today&today=2026-12-04",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(today["data"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(today["data"]["items"][0]["title"], "今天到期");
    assert_eq!(today["data"]["summary"]["today"], 1);
    assert_eq!(today["data"]["summary"]["overdue"], 1);

    let (status, overdue) = send_raw(
        &app,
        Method::GET,
        "/api/v1/todos?view=overdue&today=2026-12-04",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(overdue["data"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(overdue["data"]["items"][0]["title"], "已经逾期");

    let (status, all) = send_raw(
        &app,
        Method::GET,
        "/api/v1/todos?view=all&today=2026-12-04",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(all["data"]["total"], 3);
    assert_eq!(all["data"]["summary"]["open"], 3);
}

#[sqlx::test]
async fn todos_are_isolated_between_users(pool: PgPool) {
    let app = support::build_app(pool);
    let alice = register_user(&app, "todo-alice@example.com").await;
    let bob = register_user(&app, "todo-bob@example.com").await;

    create_todo(&app, &alice, json!({"title": "alice 的待办"})).await;

    let (status, body) = send_raw(&app, Method::GET, "/api/v1/todos", Some(&bob), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["total"], 0, "他人待办不得可见");
    assert_eq!(body["data"]["summary"]["open"], 0);
}

#[sqlx::test]
async fn delete_removes_todo(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "todo-delete@example.com").await;
    let item = create_todo(&app, &token, json!({"title": "待删除"})).await;
    let id = item["id"].as_str().unwrap().to_string();

    let (status, _) = send_raw(
        &app,
        Method::DELETE,
        &format!("/api/v1/todos/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_raw(
        &app,
        Method::DELETE,
        &format!("/api/v1/todos/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn blank_title_is_422(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "todo-blank@example.com").await;

    let (status, body) = send_raw(
        &app,
        Method::POST,
        "/api/v1/todos",
        Some(&token),
        Some(json!({"title": "   "})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "VALIDATION_ERROR");
}

#[sqlx::test]
async fn completing_todo_does_not_touch_project_tasks(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "todo-independent@example.com").await;

    let (status, project) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/projects",
        Some(&token),
        Some(json!({"name": "待办独立项目"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let project_id = project.data.unwrap()["id"].as_str().unwrap().to_string();

    let item = create_todo(
        &app,
        &token,
        json!({"title": "项目外待办", "project_id": project_id}),
    )
    .await;
    let id = item["id"].as_str().unwrap().to_string();
    assert_eq!(item["project_id"].as_str(), Some(project_id.as_str()));

    let (status, _) = patch_todo(&app, &token, &id, json!({"status": "done"})).await;
    assert_eq!(status, StatusCode::OK);

    // Todo 完成不产生任务、不改项目进度
    let task_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM learning_tasks WHERE project_id = $1")
            .bind(Uuid::parse_str(&project_id).unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(task_count, 0, "待办不得写入项目任务表");
}

#[sqlx::test]
async fn foreign_project_reference_is_404(pool: PgPool) {
    let app = support::build_app(pool);
    let owner = register_user(&app, "todo-owner@example.com").await;
    let other = register_user(&app, "todo-other@example.com").await;

    let (status, project) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/projects",
        Some(&other),
        Some(json!({"name": "别人的项目"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let foreign_project = project.data.unwrap()["id"].as_str().unwrap().to_string();

    let (status, _) = send_raw(
        &app,
        Method::POST,
        "/api/v1/todos",
        Some(&owner),
        Some(json!({"title": "越权关联", "project_id": foreign_project})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
