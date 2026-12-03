//! M04 任务-项目内容关联（TaskContent）集成测试：
//! 同项目一致性、越权隔离、重复关联、解除与列表。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use support::{register_user, send_json};

async fn create_project(app: &Router, token: &str, name: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/projects",
        Some(token),
        Some(json!({ "name": name })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建项目应成功");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_content(app: &Router, token: &str, title: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/learning-contents",
        Some(token),
        Some(json!({ "title": title, "content_type": "knowledge_point" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建内容应成功");
    envelope.data.unwrap()["item"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn attach_project_content(
    app: &Router,
    token: &str,
    project_id: &str,
    content_id: &str,
) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/project-contents",
        Some(token),
        Some(json!({
            "project_id": project_id,
            "content_id": content_id,
            "target_mastery_level": 2
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "内容加入项目应成功");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_task(app: &Router, token: &str, project_id: &str, title: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/tasks"),
        Some(token),
        Some(json!({ "title": title })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建任务应成功");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn attach_list_and_detach_task_content(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "task-content-flow@example.com").await;

    let project = create_project(&app, &token, "任务内容项目").await;
    let content = create_content(&app, &token, "极限的定义").await;
    let project_content = attach_project_content(&app, &token, &project, &content).await;
    let task = create_task(&app, &token, &project, "阅读极限定义").await;

    let base = format!("/api/v1/projects/{project}/tasks/{task}/contents");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &base,
        Some(&token),
        Some(json!({
            "project_content_id": project_content,
            "relation_type": "supporting",
            "sequence_no": 3
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "关联项目内容应成功");
    let item = envelope.data.unwrap();
    assert_eq!(item["project_content_id"], project_content);
    assert_eq!(item["content_id"], content);
    assert_eq!(item["title"], "极限的定义");
    assert_eq!(item["target_mastery_level"], 2);
    assert_eq!(item["current_status"], "not_started");
    assert_eq!(item["relation_type"], "supporting");
    assert_eq!(item["sequence_no"], 3);

    let (status, envelope) = send_json::<Value>(&app, Method::GET, &base, Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    let list = envelope.data.unwrap();
    assert_eq!(list["total"], 1);
    assert_eq!(list["items"][0]["project_content_id"], project_content);
    assert_eq!(list["items"][0]["title"], "极限的定义");

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("{base}/{project_content}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "解除关联应成功");

    let (_, envelope) = send_json::<Value>(&app, Method::GET, &base, Some(&token), None).await;
    assert_eq!(envelope.data.unwrap()["total"], 0, "解除后列表应为空");

    // 重复解除同一关联 → 404
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("{base}/{project_content}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(envelope.code, "NOT_FOUND");
}

#[sqlx::test]
async fn duplicate_relation_returns_conflict_and_defaults_apply(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "task-content-duplicate@example.com").await;

    let project = create_project(&app, &token, "重复关联项目").await;
    let content = create_content(&app, &token, "重复内容").await;
    let project_content = attach_project_content(&app, &token, &project, &content).await;
    let task = create_task(&app, &token, &project, "重复任务").await;
    let base = format!("/api/v1/projects/{project}/tasks/{task}/contents");

    // 省略 relation_type / sequence_no → required / 1
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &base,
        Some(&token),
        Some(json!({ "project_content_id": project_content })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let item = envelope.data.unwrap();
    assert_eq!(item["relation_type"], "required");
    assert_eq!(item["sequence_no"], 1);

    // 同一对 task/project_content 重复关联 → 409
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &base,
        Some(&token),
        Some(json!({ "project_content_id": project_content })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(envelope.code, "CONFLICT");

    // sequence_no 越界 → 422
    let another_content = create_content(&app, &token, "越界顺序内容").await;
    let another = attach_project_content(&app, &token, &project, &another_content).await;
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &base,
        Some(&token),
        Some(json!({ "project_content_id": another, "sequence_no": 0 })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // 未知 relation_type → 反序列化阶段 422
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &base,
        Some(&token),
        Some(json!({ "project_content_id": another, "relation_type": "unknown" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn cross_project_relation_is_rejected(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "task-content-cross@example.com").await;

    let project_a = create_project(&app, &token, "项目 A").await;
    let project_b = create_project(&app, &token, "项目 B").await;
    let content = create_content(&app, &token, "跨项目内容").await;
    let foreign_project_content = attach_project_content(&app, &token, &project_b, &content).await;
    let task = create_task(&app, &token, &project_a, "A 的任务").await;
    let base = format!("/api/v1/projects/{project_a}/tasks/{task}/contents");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &base,
        Some(&token),
        Some(json!({ "project_content_id": foreign_project_content })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "跨项目应 422");
    assert_eq!(envelope.code, "VALIDATION_ERROR");

    let (_, envelope) = send_json::<Value>(&app, Method::GET, &base, Some(&token), None).await;
    assert_eq!(
        envelope.data.unwrap()["total"],
        0,
        "跨项目关联失败后不得落库"
    );

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("{base}/{foreign_project_content}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn other_owner_cannot_read_or_write_task_content(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let owner = register_user(&app, "task-content-owner@example.com").await;
    let stranger = register_user(&app, "task-content-stranger@example.com").await;

    let project = create_project(&app, &owner, "私有任务项目").await;
    let content = create_content(&app, &owner, "私有内容").await;
    let project_content = attach_project_content(&app, &owner, &project, &content).await;
    let task = create_task(&app, &owner, &project, "私有任务").await;
    let base = format!("/api/v1/projects/{project}/tasks/{task}/contents");

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &base,
        Some(&owner),
        Some(json!({ "project_content_id": project_content })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 越权读、写、删统一 404，不泄漏资源存在性
    let (status, _) = send_json::<Value>(&app, Method::GET, &base, Some(&stranger), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &base,
        Some(&stranger),
        Some(json!({ "project_content_id": project_content })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("{base}/{project_content}"),
        Some(&stranger),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (_, envelope) = send_json::<Value>(&app, Method::GET, &base, Some(&owner), None).await;
    assert_eq!(
        envelope.data.unwrap()["total"],
        1,
        "越权操作不得影响 owner 的关联"
    );
}

#[sqlx::test]
async fn soft_deleted_task_cleans_task_content_rows(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "task-content-softdel@example.com").await;

    let project = create_project(&app, &token, "软删项目").await;
    let content = create_content(&app, &token, "软删内容").await;
    let project_content = attach_project_content(&app, &token, &project, &content).await;
    let task = create_task(&app, &token, &project, "将软删任务").await;
    let base = format!("/api/v1/projects/{project}/tasks/{task}/contents");

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &base,
        Some(&token),
        Some(json!({ "project_content_id": project_content })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/projects/{project}/tasks/{task}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 软删是 UPDATE，不触发 ON DELETE CASCADE，关联行须显式清理
    let remaining =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM task_contents WHERE task_id = $1::uuid")
            .bind(&task)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(remaining, 0, "软删任务后任务内容关联应被物理删除");
}
