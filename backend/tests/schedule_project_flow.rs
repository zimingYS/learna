//! P4-03 集成测试：计划活动项目上下文与计划-学习关联。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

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
    assert_eq!(status, StatusCode::OK, "创建项目应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_content(app: &Router, token: &str, title: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/learning-contents",
        Some(token),
        Some(json!({ "content_type": "skill_point", "title": title })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建内容应成功: {envelope:?}");
    envelope.data.unwrap()["item"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn create_task(pool: &PgPool, project_id: &str, title: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO learning_tasks (project_id, title, status) \
         VALUES ($1, $2, 'todo') RETURNING id",
    )
    .bind(Uuid::parse_str(project_id).unwrap())
    .bind(title)
    .fetch_one(pool)
    .await
    .expect("插入任务应成功")
}

async fn link_content_to_project(pool: &PgPool, project_id: &str, content_id: &str) {
    sqlx::query("INSERT INTO project_contents (project_id, content_id) VALUES ($1, $2)")
        .bind(Uuid::parse_str(project_id).unwrap())
        .bind(Uuid::parse_str(content_id).unwrap())
        .execute(pool)
        .await
        .expect("关联项目内容应成功");
}

async fn create_session(app: &Router, token: &str, project_id: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/learning-sessions",
        Some(token),
        Some(json!({
            "title": "实际学习",
            "started_at": "2026-12-05T09:00:00+08:00",
            "ended_at": "2026-12-05T10:00:00+08:00",
            "primary_project_id": project_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建学习活动应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

fn base_activity(date: &str) -> Value {
    json!({
        "scheduled_date": date,
        "planned_minutes": 60,
        "activity_type": "free_learning"
    })
}

#[sqlx::test]
async fn task_activity_derives_project_id(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "proj-derive@example.com").await;
    let project = create_project(&app, &token, "推导项目").await;
    let task_id = create_task(&pool, &project, "推导任务").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": "2026-12-05",
            "planned_minutes": 60,
            "activity_type": "task",
            "task_id": task_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建应成功: {envelope:?}");
    let activity = envelope.data.unwrap();
    assert_eq!(
        activity["project_id"], project,
        "未显式传 project_id 时应由任务推导"
    );
}

#[sqlx::test]
async fn explicit_project_conflicts_with_task_project(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "proj-cross-task@example.com").await;
    let project_a = create_project(&app, &token, "项目 A").await;
    let project_b = create_project(&app, &token, "项目 B").await;
    let task_in_b = create_task(&pool, &project_b, "B 的任务").await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": "2026-12-05",
            "planned_minutes": 60,
            "activity_type": "task",
            "task_id": task_in_b,
            "project_id": project_a
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "显式项目与任务所属项目冲突应 422"
    );
}

#[sqlx::test]
async fn content_only_activity_is_project_filterable(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "proj-content@example.com").await;
    let project_a = create_project(&app, &token, "内容项目 A").await;
    let project_b = create_project(&app, &token, "内容项目 B").await;
    let content = create_content(&app, &token, "共享内容").await;
    link_content_to_project(&pool, &project_a, &content).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": "2026-12-05",
            "planned_minutes": 45,
            "activity_type": "free_learning",
            "content_id": content,
            "project_id": project_a
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "内容活动应成功: {envelope:?}");
    assert_eq!(envelope.data.unwrap()["project_id"], project_a);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": "2026-12-05",
            "planned_minutes": 30,
            "activity_type": "free_learning",
            "content_id": content,
            "project_id": project_b
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "内容未关联到目标项目应 422"
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!(
            "/api/v1/scheduled-activities?from=2026-12-05&to=2026-12-05&project_id={project_a}"
        ),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = envelope.data.unwrap()["items"].clone();
    assert_eq!(items.as_array().unwrap().len(), 1, "按项目过滤应只命中 A");
    assert_eq!(items[0]["project_id"], project_a);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!(
            "/api/v1/scheduled-activities?from=2026-12-05&to=2026-12-05&project_id={project_b}"
        ),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["items"].as_array().unwrap().len(), 0);
}

#[sqlx::test]
async fn free_learning_allows_null_project(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "proj-free@example.com").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(base_activity("2026-12-05")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "自由学习应成功: {envelope:?}");
    assert_eq!(
        envelope.data.unwrap()["project_id"],
        Value::Null,
        "自由学习允许无项目"
    );
}

#[sqlx::test]
async fn list_filters_by_project(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "proj-list@example.com").await;
    let project_a = create_project(&app, &token, "列表项目 A").await;
    let project_b = create_project(&app, &token, "列表项目 B").await;
    let task_a = create_task(&pool, &project_a, "A 任务").await;
    let task_b = create_task(&pool, &project_b, "B 任务").await;

    for task_id in [task_a, task_b] {
        let (status, _) = send_json::<Value>(
            &app,
            Method::POST,
            "/api/v1/scheduled-activities",
            Some(&token),
            Some(json!({
                "scheduled_date": "2026-12-05",
                "planned_minutes": 30,
                "activity_type": "task",
                "task_id": task_id
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
    }

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!(
            "/api/v1/scheduled-activities?from=2026-12-05&to=2026-12-05&project_id={project_a}"
        ),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = envelope.data.unwrap()["items"].clone();
    assert_eq!(items.as_array().unwrap().len(), 1, "只应返回项目 A 的活动");
    assert_eq!(items[0]["project_id"], project_a);
}

#[sqlx::test]
async fn link_lifecycle_duplicate_and_cross_project(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "proj-link@example.com").await;
    let project = create_project(&app, &token, "链接项目").await;
    let other_project = create_project(&app, &token, "链接他人项目").await;
    let task_id = create_task(&pool, &project, "链接任务").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": "2026-12-05",
            "planned_minutes": 60,
            "activity_type": "task",
            "task_id": task_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建计划应成功: {envelope:?}");
    let activity_id = envelope.data.unwrap()["id"].as_str().unwrap().to_string();

    let session_id = create_session(&app, &token, &project).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/scheduled-activities/{activity_id}/sessions"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        envelope.data.unwrap()["items"].as_array().unwrap().len(),
        0,
        "初始应无关联"
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/scheduled-activities/{activity_id}/sessions"),
        Some(&token),
        Some(json!({ "learning_session_id": session_id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "建立链接应成功: {envelope:?}");
    let linked = envelope.data.unwrap();
    assert_eq!(linked["learning_session_id"], session_id);
    assert_eq!(linked["primary_project_id"], project);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/scheduled-activities/{activity_id}/sessions"),
        Some(&token),
        Some(json!({ "learning_session_id": session_id })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "重复关联应 409");

    // 创建学习记录并建立链接都不应自动完成计划
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/scheduled-activities/{activity_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        envelope.data.unwrap()["status"],
        "scheduled",
        "关联学习记录不得自动完成计划"
    );

    let cross_session = create_session(&app, &token, &other_project).await;
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/scheduled-activities/{activity_id}/sessions"),
        Some(&token),
        Some(json!({ "learning_session_id": cross_session })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "跨项目关联应被拒绝"
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/scheduled-activities/{activity_id}/sessions"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["items"].as_array().unwrap().len(), 1);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/scheduled-activities/{activity_id}/sessions/{session_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "解除链接应成功");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/scheduled-activities/{activity_id}/sessions"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        envelope.data.unwrap()["items"].as_array().unwrap().len(),
        0,
        "解除后应为空"
    );
}
