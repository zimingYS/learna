//! M11 计划分析集成测试：计划 vs 实际、完成率、任务完成趋势与空数据。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, Utc};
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

async fn user_id(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .expect("测试用户应存在")
}

async fn insert_session(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Option<Uuid>,
    started_at: &str,
    minutes: i32,
    deleted: bool,
) {
    let started = DateTime::parse_from_rfc3339(started_at)
        .unwrap()
        .with_timezone(&Utc);
    let ended = started + Duration::minutes(minutes as i64);
    sqlx::query(
        "INSERT INTO learning_sessions \
         (owner_id, primary_project_id, started_at, ended_at, duration_minutes, deleted_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(started)
    .bind(ended)
    .bind(minutes)
    .bind(if deleted { Some(Utc::now()) } else { None })
    .execute(pool)
    .await
    .expect("插入会话应成功");
}

async fn insert_activity(pool: &PgPool, owner_id: Uuid, date: &str, minutes: i32, status: &str) {
    sqlx::query(
        "INSERT INTO scheduled_activities \
         (owner_id, scheduled_date, planned_minutes, activity_type, status, source) \
         VALUES ($1, $2::date, $3, 'free_learning', $4, 'user')",
    )
    .bind(owner_id)
    .bind(date)
    .bind(minutes)
    .bind(status)
    .execute(pool)
    .await
    .expect("插入计划活动应成功");
}

async fn insert_task(
    pool: &PgPool,
    project_id: Uuid,
    title: &str,
    completed_at: Option<&str>,
    deleted: bool,
) {
    let completed = completed_at.map(|value| {
        DateTime::parse_from_rfc3339(value)
            .unwrap()
            .with_timezone(&Utc)
    });
    sqlx::query(
        "INSERT INTO learning_tasks \
         (project_id, title, status, completed_at, deleted_at) \
         VALUES ($1, $2, 'completed', $3, $4)",
    )
    .bind(project_id)
    .bind(title)
    .bind(completed)
    .bind(if deleted { Some(Utc::now()) } else { None })
    .execute(pool)
    .await
    .expect("插入任务应成功");
}

#[sqlx::test]
async fn plan_analysis_compares_planned_and_actual(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "plan-analysis@example.com").await;
    let owner_id = user_id(&pool, "plan-analysis@example.com").await;
    let project = create_project(&app, &token, "计划分析项目").await;
    let project_id = Uuid::parse_str(&project).unwrap();

    insert_activity(&pool, owner_id, "2026-12-01", 60, "scheduled").await;
    insert_activity(&pool, owner_id, "2026-12-01", 30, "completed").await;
    insert_activity(&pool, owner_id, "2026-12-01", 15, "skipped").await;
    insert_activity(&pool, owner_id, "2026-12-01", 999, "cancelled").await;
    insert_activity(&pool, owner_id, "2026-12-01", 500, "proposed").await;

    insert_session(
        &pool,
        owner_id,
        Some(project_id),
        "2026-12-01T10:00:00Z",
        40,
        false,
    )
    .await;
    insert_session(&pool, owner_id, None, "2026-12-01T11:00:00Z", 100, false).await;
    insert_session(
        &pool,
        owner_id,
        Some(project_id),
        "2026-12-01T12:00:00Z",
        999,
        true,
    )
    .await;

    let other = register_user(&app, "plan-analysis-other@example.com").await;
    let other_id = user_id(&pool, "plan-analysis-other@example.com").await;
    let other_project = create_project(&app, &other, "他人计划项目").await;
    insert_session(
        &pool,
        other_id,
        Some(Uuid::parse_str(&other_project).unwrap()),
        "2026-12-01T10:00:00Z",
        120,
        false,
    )
    .await;

    insert_task(
        &pool,
        project_id,
        "任务 A",
        Some("2026-12-01T10:00:00Z"),
        false,
    )
    .await;
    insert_task(
        &pool,
        project_id,
        "任务 B",
        Some("2026-12-01T11:00:00Z"),
        false,
    )
    .await;
    insert_task(
        &pool,
        project_id,
        "已删任务",
        Some("2026-12-01T12:00:00Z"),
        true,
    )
    .await;
    insert_task(
        &pool,
        project_id,
        "第二天任务",
        Some("2026-12-02T10:00:00Z"),
        false,
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/plans?from=2026-12-01&to=2026-12-02",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "计划分析应成功: {envelope:?}");
    let data = envelope.data.unwrap();
    let summary = &data["summary"];

    assert_eq!(summary["planned_minutes"], 105);
    assert_eq!(summary["actual_minutes"], 40);
    assert_eq!(summary["variance_minutes"], -65);
    assert_eq!(summary["planned_count"], 3);
    assert_eq!(summary["completed_count"], 1);
    assert_eq!(summary["skipped_count"], 1);
    assert_eq!(summary["cancelled_count"], 1);
    assert_eq!(summary["scheduled_count"], 1);
    assert_eq!(summary["task_completed_count"], 3);

    let rate = summary["completion_rate"].as_f64().unwrap();
    assert!(
        (rate - 1.0 / 3.0).abs() < 0.001,
        "完成率应为 1/3，实际 {rate}"
    );

    let series = data["daily_series"].as_array().unwrap();
    assert_eq!(series.len(), 2);
    assert_eq!(series[0]["date"], "2026-12-01");
    assert_eq!(series[0]["planned_minutes"], 105);
    assert_eq!(series[0]["actual_minutes"], 40);
    assert_eq!(series[0]["completed_count"], 1);
    assert_eq!(series[0]["task_completed_count"], 2);
    assert_eq!(series[1]["date"], "2026-12-02");
    assert_eq!(series[1]["task_completed_count"], 1);

    let daily_planned: i64 = series
        .iter()
        .map(|point| point["planned_minutes"].as_i64().unwrap())
        .sum();
    let daily_actual: i64 = series
        .iter()
        .map(|point| point["actual_minutes"].as_i64().unwrap())
        .sum();
    assert_eq!(daily_planned, summary["planned_minutes"].as_i64().unwrap());
    assert_eq!(daily_actual, summary["actual_minutes"].as_i64().unwrap());
}

#[sqlx::test]
async fn plan_analysis_empty_user_returns_zeroes(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "plan-analysis-empty@example.com").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/plans",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["summary"]["planned_minutes"], 0);
    assert_eq!(data["summary"]["actual_minutes"], 0);
    assert_eq!(data["summary"]["variance_minutes"], 0);
    assert_eq!(data["summary"]["planned_count"], 0);
    assert_eq!(data["summary"]["completion_rate"], 0.0);
    assert_eq!(data["summary"]["task_completed_count"], 0);
    assert_eq!(data["daily_series"].as_array().unwrap().len(), 7);
    assert!(
        data["daily_series"]
            .as_array()
            .unwrap()
            .iter()
            .all(|point| point["planned_minutes"] == 0 && point["actual_minutes"] == 0)
    );
}

async fn insert_project_activity(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    date: &str,
    minutes: i32,
    status: &str,
) {
    sqlx::query(
        "INSERT INTO scheduled_activities \
         (owner_id, project_id, scheduled_date, planned_minutes, activity_type, status, source) \
         VALUES ($1, $2, $3::date, $4, 'free_learning', $5, 'user')",
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(date)
    .bind(minutes)
    .bind(status)
    .execute(pool)
    .await
    .expect("插入项目计划活动应成功");
}

#[sqlx::test]
async fn project_plan_analysis_filters_by_project(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "project-plan-analysis@example.com").await;
    let owner_id = user_id(&pool, "project-plan-analysis@example.com").await;
    let first_project = create_project(&app, &token, "项目 A").await;
    let first_id = Uuid::parse_str(&first_project).unwrap();
    let second_project = create_project(&app, &token, "项目 B").await;
    let second_id = Uuid::parse_str(&second_project).unwrap();

    insert_project_activity(&pool, owner_id, first_id, "2026-12-01", 60, "scheduled").await;
    insert_project_activity(&pool, owner_id, second_id, "2026-12-01", 300, "completed").await;
    insert_session(
        &pool,
        owner_id,
        Some(first_id),
        "2026-12-01T09:00:00Z",
        40,
        false,
    )
    .await;
    insert_session(
        &pool,
        owner_id,
        Some(second_id),
        "2026-12-01T10:00:00Z",
        200,
        false,
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/analytics/projects/{first_id}/plans?from=2026-12-01&to=2026-12-01"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();

    assert_eq!(data["summary"]["planned_minutes"], 60);
    assert_eq!(data["summary"]["actual_minutes"], 40);
    assert_eq!(data["summary"]["planned_count"], 1);
    assert_eq!(data["summary"]["completed_count"], 0);
}
