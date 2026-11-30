//! M04 调度集成测试：每日目标、计划活动、引用校验、冲突与状态流转。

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

async fn create_review_item(pool: &PgPool, owner_id: Uuid, content_id: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO review_items \
         (owner_id, content_id, scope_type, review_type, status, auto_review_enabled, algorithm_version) \
         VALUES ($1, $2, 'personal_content', 'manual', 'active', true, 'test-1') RETURNING id",
    )
    .bind(owner_id)
    .bind(Uuid::parse_str(content_id).unwrap())
    .fetch_one(pool)
    .await
    .expect("插入复习项应成功")
}

async fn user_id(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .expect("测试用户应存在")
}

fn task_activity(project_id: &str, task_id: Uuid) -> Value {
    json!({
        "scheduled_date": "2026-11-30",
        "starts_at": "2026-11-30T19:00:00+08:00",
        "ends_at": "2026-11-30T20:00:00+08:00",
        "planned_minutes": 60,
        "activity_type": "task",
        "task_id": task_id,
        "project_id": project_id
    })
}

#[sqlx::test]
async fn daily_goals_upsert_and_list(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "schedule-goals@example.com").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PUT,
        "/api/v1/daily-goals/2026-11-30",
        Some(&token),
        Some(json!({ "target_minutes": 120, "note": "晚上 19:00–21:00" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "upsert 应成功: {envelope:?}");
    let created = envelope.data.unwrap();
    assert_eq!(created["target_minutes"], 120);
    assert_eq!(created["note"], "晚上 19:00–21:00");
    let created_at = created["created_at"].clone();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PUT,
        "/api/v1/daily-goals/2026-11-30",
        Some(&token),
        Some(json!({ "target_minutes": 90, "note": null })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let updated = envelope.data.unwrap();
    assert_eq!(updated["target_minutes"], 90);
    assert_eq!(updated["note"], Value::Null);
    assert_eq!(
        updated["created_at"], created_at,
        "upsert 不应重置 created_at"
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/daily-goals?from=2026-11-30&to=2026-12-01",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["items"].as_array().unwrap().len(), 1);
    assert_eq!(data["items"][0]["goal_date"], "2026-11-30");

    let (status, _) = send_json::<Value>(
        &app,
        Method::PUT,
        "/api/v1/daily-goals/2026-13-01",
        Some(&token),
        Some(json!({ "target_minutes": 60 })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _) = send_json::<Value>(
        &app,
        Method::PUT,
        "/api/v1/daily-goals/2026-11-30",
        Some(&token),
        Some(json!({ "target_minutes": 1441 })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/daily-goals?from=2025-01-01&to=2026-01-02",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn activity_create_list_and_fetch(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "schedule-activity@example.com").await;
    let project = create_project(&app, &token, "调度项目").await;
    let task_id = create_task(&pool, &project, "复习所有权").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(task_activity(&project, task_id)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建计划活动应成功: {envelope:?}");
    let activity = envelope.data.unwrap();
    assert_eq!(activity["activity_type"], "task");
    assert_eq!(activity["status"], "scheduled");
    assert_eq!(activity["source"], "user");
    assert_eq!(activity["title"], "复习所有权");
    let activity_id = activity["id"].as_str().unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/scheduled-activities?from=2026-11-30&to=2026-11-30",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["items"].as_array().unwrap().len(), 1);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/scheduled-activities/{activity_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["planned_minutes"], 60);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/scheduled-activities?from=2026-11-30&to=2026-11-30&status=completed",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["items"].as_array().unwrap().len(), 0);
}

#[sqlx::test]
async fn activity_reference_validation(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "schedule-refs@example.com").await;
    let other = register_user(&app, "schedule-refs-other@example.com").await;
    let project = create_project(&app, &token, "引用项目").await;
    let content = create_content(&app, &token, "引用内容").await;
    let owner_id = user_id(&pool, "schedule-refs@example.com").await;
    let review_item_id = create_review_item(&pool, owner_id, &content).await;

    let mut missing_task = task_activity(&project, Uuid::new_v4());
    missing_task["task_id"] = Value::Null;
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(missing_task),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "task 缺 task_id 应 422"
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": "2026-11-30",
            "planned_minutes": 30,
            "activity_type": "review",
            "review_item_id": review_item_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "review 类型应成功: {envelope:?}");
    assert_eq!(envelope.data.unwrap()["title"], "引用内容");

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": "2026-11-30",
            "planned_minutes": 30,
            "activity_type": "free_learning",
            "task_id": Uuid::new_v4()
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "free_learning 禁止 task_id"
    );

    let other_project = create_project(&app, &other, "他人项目").await;
    let other_task = create_task(&pool, &other_project, "他人任务").await;
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(task_activity(&project, other_task)),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "跨用户任务应 422");
}

#[sqlx::test]
async fn conflict_detection_and_override(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "schedule-conflict@example.com").await;
    let project = create_project(&app, &token, "冲突项目").await;
    let task_id = create_task(&pool, &project, "冲突任务").await;

    let first = task_activity(&project, task_id);
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(first),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let mut overlapping = task_activity(&project, task_id);
    overlapping["starts_at"] = json!("2026-11-30T19:30:00+08:00");
    overlapping["ends_at"] = json!("2026-11-30T20:30:00+08:00");
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(overlapping.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "重叠应 409");

    overlapping["allow_conflict"] = json!(true);
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(overlapping),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "allow_conflict 应允许: {envelope:?}"
    );

    let mut adjacent = task_activity(&project, task_id);
    adjacent["scheduled_date"] = json!("2026-12-01");
    adjacent["starts_at"] = json!("2026-12-01T20:00:00+08:00");
    adjacent["ends_at"] = json!("2026-12-01T21:00:00+08:00");
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(adjacent),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "首尾相接不应视为重叠");
}

#[sqlx::test]
async fn status_transitions_delete_and_no_session_side_effect(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "schedule-status@example.com").await;
    let project = create_project(&app, &token, "状态项目").await;
    let task_id = create_task(&pool, &project, "状态任务").await;
    let owner_id = user_id(&pool, "schedule-status@example.com").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(task_activity(&project, task_id)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let activity_id = envelope.data.unwrap()["id"].as_str().unwrap().to_string();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/scheduled-activities/{activity_id}"),
        Some(&token),
        Some(json!({ "status": "completed" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["status"], "completed");

    let sessions: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM learning_sessions WHERE owner_id = $1")
            .bind(owner_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(sessions, 0, "计划完成不得自动创建 LearningSession");

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/scheduled-activities/{activity_id}"),
        Some(&token),
        Some(json!({ "status": "completed" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "同态幂等");

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/scheduled-activities/{activity_id}"),
        Some(&token),
        Some(json!({ "status": "scheduled" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "终态不可回退");

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/scheduled-activities/{activity_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "终态不可删");

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": "2026-12-01",
            "planned_minutes": 30,
            "activity_type": "free_learning"
        })),
    )
    .await;
    let deletable = envelope.data.unwrap();
    let deletable_id = deletable["id"].as_str().unwrap();
    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/scheduled-activities/{deletable_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "scheduled 可删");

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/scheduled-activities/{deletable_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn activity_is_owner_scoped(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let owner = register_user(&app, "schedule-owner@example.com").await;
    let other = register_user(&app, "schedule-other@example.com").await;
    let project = create_project(&app, &owner, "私有调度").await;
    let task_id = create_task(&pool, &project, "私有任务").await;

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&owner),
        Some(task_activity(&project, task_id)),
    )
    .await;
    let activity_id = envelope.data.unwrap()["id"].as_str().unwrap().to_string();

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/scheduled-activities/{activity_id}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/scheduled-activities/{activity_id}"),
        Some(&other),
        Some(json!({ "planned_minutes": 30 })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/scheduled-activities/{activity_id}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/scheduled-activities?from=2026-11-30&to=2026-11-30",
        Some(&other),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["items"].as_array().unwrap().len(), 0);
}

#[sqlx::test]
async fn activity_update_rechecks_conflict(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "schedule-update@example.com").await;
    let project = create_project(&app, &token, "更新冲突").await;
    let task_id = create_task(&pool, &project, "更新任务").await;

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(task_activity(&project, task_id)),
    )
    .await;
    assert!(envelope.data.is_some());

    let mut second = task_activity(&project, task_id);
    second["starts_at"] = json!("2026-11-30T21:00:00+08:00");
    second["ends_at"] = json!("2026-11-30T22:00:00+08:00");
    let (_, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(second),
    )
    .await;
    let second_id = envelope.data.unwrap()["id"].as_str().unwrap().to_string();

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/scheduled-activities/{second_id}"),
        Some(&token),
        Some(json!({
            "starts_at": "2026-11-30T19:30:00+08:00",
            "ends_at": "2026-11-30T20:30:00+08:00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "改期重叠应 409");

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/scheduled-activities/{second_id}"),
        Some(&token),
        Some(json!({
            "starts_at": "2026-11-30T19:30:00+08:00",
            "ends_at": "2026-11-30T20:30:00+08:00",
            "allow_conflict": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}
