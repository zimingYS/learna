//! M11 报表集成测试：区间/时区、空数据、项目统计、内容掌握与归属隔离。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use support::{register_user, send_json};

fn parse_ts(value: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .expect("测试时间应合法")
        .with_timezone(&Utc)
}

async fn user_id(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .expect("测试用户应存在")
}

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
    assert_eq!(status, StatusCode::OK, "创建技能点应成功: {envelope:?}");
    envelope.data.unwrap()["item"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn link_content(app: &Router, token: &str, project_id: &str, content_id: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/project-contents",
        Some(token),
        Some(json!({ "project_id": project_id, "content_id": content_id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "加入项目应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn self_assess(app: &Router, token: &str, project_content_id: &str, level: i16) {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/mastery-assessments",
        Some(token),
        Some(json!({ "project_content_id": project_content_id, "self_level": level })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "自评应成功: {envelope:?}");
}

#[allow(clippy::too_many_arguments)]
async fn insert_session(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Option<Uuid>,
    started_at: &str,
    minutes: i32,
    deleted: bool,
) {
    let started = parse_ts(started_at);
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

async fn insert_task(pool: &PgPool, project_id: Uuid, title: &str, status: &str) {
    let completed_at = if status == "completed" {
        Some(Utc::now())
    } else {
        None
    };
    sqlx::query(
        "INSERT INTO learning_tasks (project_id, title, status, completed_at) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(project_id)
    .bind(title)
    .bind(status)
    .bind(completed_at)
    .execute(pool)
    .await
    .expect("插入任务应成功");
}

async fn insert_active_roadmap(pool: &PgPool, project_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO roadmaps (project_id, version, status) VALUES ($1, 1, 'active') RETURNING id",
    )
    .bind(project_id)
    .fetch_one(pool)
    .await
    .expect("插入 active 路线应成功")
}

async fn insert_stage(pool: &PgPool, roadmap_id: Uuid, name: &str, sequence: i32, status: &str) {
    sqlx::query(
        "INSERT INTO stages (roadmap_id, name, sequence_no, status) VALUES ($1, $2, $3, $4)",
    )
    .bind(roadmap_id)
    .bind(name)
    .bind(sequence)
    .bind(status)
    .execute(pool)
    .await
    .expect("插入阶段应成功");
}

#[sqlx::test]
async fn dashboard_aggregates_own_sessions_and_series(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "report-dashboard@example.com").await;
    let owner_id = user_id(&pool, "report-dashboard@example.com").await;
    let project = create_project(&app, &token, "报表项目").await;
    let project_id = Uuid::parse_str(&project).unwrap();

    insert_session(
        &pool,
        owner_id,
        Some(project_id),
        "2026-11-01T10:00:00Z",
        60,
        false,
    )
    .await;
    insert_session(
        &pool,
        owner_id,
        Some(project_id),
        "2026-11-02T01:00:00Z",
        30,
        false,
    )
    .await;
    insert_session(
        &pool,
        owner_id,
        Some(project_id),
        "2026-11-02T02:00:00Z",
        999,
        true,
    )
    .await;

    let other = register_user(&app, "report-dashboard-other@example.com").await;
    let other_id = user_id(&pool, "report-dashboard-other@example.com").await;
    let other_project = create_project(&app, &other, "他人项目").await;
    insert_session(
        &pool,
        other_id,
        Some(Uuid::parse_str(&other_project).unwrap()),
        "2026-11-01T10:00:00Z",
        120,
        false,
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/dashboard?from=2026-11-01&to=2026-11-02",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "Dashboard 应成功: {envelope:?}");
    let data = envelope.data.unwrap();

    assert_eq!(data["summary"]["total_minutes"], 90);
    assert_eq!(data["summary"]["session_count"], 2);
    assert_eq!(data["summary"]["active_days"], 2);
    assert_eq!(data["summary"]["active_project_count"], 1);
    assert_eq!(data["range"]["timezone"], "Asia/Shanghai");

    let series = data["daily_series"].as_array().unwrap();
    assert_eq!(series.len(), 2);
    let sum: i64 = series
        .iter()
        .map(|point| point["minutes"].as_i64().unwrap())
        .sum();
    assert_eq!(sum, data["summary"]["total_minutes"].as_i64().unwrap());

    assert_eq!(data["active_projects"].as_array().unwrap().len(), 1);
    assert_eq!(data["active_projects"][0]["project_id"], project);
    assert_eq!(data["active_projects"][0]["minutes"], 90);
}

#[sqlx::test]
async fn dashboard_empty_user_returns_zeroes(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "report-empty@example.com").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/dashboard",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["summary"]["total_minutes"], 0);
    assert_eq!(data["summary"]["session_count"], 0);
    assert_eq!(data["summary"]["active_days"], 0);
    assert_eq!(data["summary"]["active_project_count"], 0);
    assert_eq!(data["daily_series"].as_array().unwrap().len(), 7);
    assert!(
        data["daily_series"]
            .as_array()
            .unwrap()
            .iter()
            .all(|point| point["minutes"] == 0)
    );
    assert_eq!(data["active_projects"].as_array().unwrap().len(), 0);
}

#[sqlx::test]
async fn range_validation(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "report-range@example.com").await;

    for uri in [
        "/api/v1/analytics/dashboard?from=2026-11-30&to=2026-11-01",
        "/api/v1/analytics/dashboard?from=not-a-date&to=2026-11-30",
        "/api/v1/analytics/dashboard?from=2023-01-01&to=2024-01-02",
    ] {
        let (status, envelope) =
            send_json::<Value>(&app, Method::GET, uri, Some(&token), None).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri} 应 422");
        assert_eq!(envelope.code, "VALIDATION_ERROR");
    }

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/dashboard?from=2025-01-01&to=2025-12-31",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "365 天应允许");
}

#[sqlx::test]
async fn timezone_boundary_groups_by_shanghai_date(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "report-timezone@example.com").await;
    let owner_id = user_id(&pool, "report-timezone@example.com").await;

    // UTC 11-27 16:30 = 北京时间 11-28 00:30
    insert_session(&pool, owner_id, None, "2026-11-27T16:30:00Z", 30, false).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/dashboard?from=2026-11-28&to=2026-11-28",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["summary"]["total_minutes"], 30);
    assert_eq!(data["daily_series"][0]["date"], "2026-11-28");
    assert_eq!(data["daily_series"][0]["minutes"], 30);

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/dashboard?from=2026-11-27&to=2026-11-27",
        Some(&token),
        None,
    )
    .await;
    let data = envelope.data.unwrap();
    assert_eq!(data["summary"]["total_minutes"], 0);
    assert_eq!(data["daily_series"][0]["minutes"], 0);
}

#[sqlx::test]
async fn project_analysis_stats_and_isolation(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "report-project@example.com").await;
    let owner_id = user_id(&pool, "report-project@example.com").await;
    let project = create_project(&app, &token, "项目分析").await;
    let project_id = Uuid::parse_str(&project).unwrap();

    insert_session(
        &pool,
        owner_id,
        Some(project_id),
        "2026-11-01T10:00:00Z",
        60,
        false,
    )
    .await;
    insert_task(&pool, project_id, "待办任务", "todo").await;
    insert_task(&pool, project_id, "完成任务", "completed").await;
    insert_task(&pool, project_id, "已删任务", "completed").await;
    sqlx::query("UPDATE learning_tasks SET deleted_at = now() WHERE title = '已删任务'")
        .execute(&pool)
        .await
        .unwrap();

    let roadmap_id = insert_active_roadmap(&pool, project_id).await;
    insert_stage(&pool, roadmap_id, "待开始阶段", 1, "pending").await;
    insert_stage(&pool, roadmap_id, "已完成阶段", 2, "completed").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/analytics/projects/{project_id}?from=2026-11-01&to=2026-11-01"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "项目分析应成功: {envelope:?}");
    let data = envelope.data.unwrap();
    assert_eq!(data["project"]["name"], "项目分析");
    assert!(data["project"]["status"].is_string());
    assert_eq!(data["summary"]["total_minutes"], 60);
    assert_eq!(data["summary"]["session_count"], 1);
    assert_eq!(data["summary"]["active_days"], 1);
    assert_eq!(data["task_stats"]["total"], 2);
    assert_eq!(data["task_stats"]["todo"], 1);
    assert_eq!(data["task_stats"]["completed"], 1);
    assert_eq!(data["stage_stats"]["total"], 2);
    assert_eq!(data["stage_stats"]["pending"], 1);
    assert_eq!(data["stage_stats"]["completed"], 1);
    assert_eq!(data["daily_series"].as_array().unwrap().len(), 1);

    let other = register_user(&app, "report-project-other@example.com").await;
    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/analytics/projects/{project_id}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn content_analysis_latest_assessment_and_weak_items(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "report-content@example.com").await;
    let project = create_project(&app, &token, "内容分析").await;

    let content1 = create_content(&app, &token, "薄弱技能").await;
    let content2 = create_content(&app, &token, "已掌握技能").await;
    let content3 = create_content(&app, &token, "未评价技能").await;

    let link1 = link_content(&app, &token, &project, &content1).await;
    let link2 = link_content(&app, &token, &project, &content2).await;
    link_content(&app, &token, &project, &content3).await;

    self_assess(&app, &token, &link1, 1).await;
    self_assess(&app, &token, &link2, 3).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/analytics/contents?project_id={project}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "内容分析应成功: {envelope:?}");
    let data = envelope.data.unwrap();

    assert_eq!(data["summary"]["content_count"], 3);
    assert_eq!(data["summary"]["assessed_count"], 2);
    assert_eq!(data["summary"]["unassessed_count"], 1);
    assert_eq!(data["summary"]["weak_count"], 1);
    assert_eq!(data["weak_items"].as_array().unwrap().len(), 1);
    assert_eq!(data["weak_items"][0]["recognized_level"], 1);
    assert_eq!(data["level_distribution"].as_array().unwrap().len(), 5);
    assert_eq!(data["type_distribution"][0]["content_type"], "skill_point");

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/contents",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "缺 project_id 应 422"
    );

    let other = register_user(&app, "report-content-other@example.com").await;
    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/analytics/contents?project_id={project}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
async fn insert_review_item(
    pool: &PgPool,
    owner_id: Uuid,
    content_id: Uuid,
    next_review_at: DateTime<Utc>,
    status: &str,
    auto_review_enabled: bool,
) {
    sqlx::query(
        "INSERT INTO review_items \
         (owner_id, content_id, scope_type, review_type, status, next_review_at, \
          auto_review_enabled, algorithm_version) \
         VALUES ($1, $2, 'personal_content', 'manual', $3, $4, $5, 'test-1')",
    )
    .bind(owner_id)
    .bind(content_id)
    .bind(status)
    .bind(next_review_at)
    .bind(auto_review_enabled)
    .execute(pool)
    .await
    .expect("插入复习项应成功");
}

#[sqlx::test]
async fn review_load_counts_overdue_today_and_next_week(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "report-reviews@example.com").await;
    let owner_id = user_id(&pool, "report-reviews@example.com").await;
    let now = Utc::now();

    let overdue = create_content(&app, &token, "逾期复习").await;
    let today = create_content(&app, &token, "今日复习").await;
    let tomorrow = create_content(&app, &token, "明日复习").await;
    let far = create_content(&app, &token, "七天后复习").await;
    let paused = create_content(&app, &token, "暂停复习").await;
    let disabled = create_content(&app, &token, "停用复习").await;
    let auto_off = create_content(&app, &token, "关闭自动复习").await;

    insert_review_item(
        &pool,
        owner_id,
        Uuid::parse_str(&overdue).unwrap(),
        now - Duration::days(2),
        "active",
        true,
    )
    .await;
    insert_review_item(
        &pool,
        owner_id,
        Uuid::parse_str(&today).unwrap(),
        now,
        "active",
        true,
    )
    .await;
    insert_review_item(
        &pool,
        owner_id,
        Uuid::parse_str(&tomorrow).unwrap(),
        now + Duration::days(1),
        "active",
        true,
    )
    .await;
    insert_review_item(
        &pool,
        owner_id,
        Uuid::parse_str(&far).unwrap(),
        now + Duration::days(8),
        "active",
        true,
    )
    .await;
    insert_review_item(
        &pool,
        owner_id,
        Uuid::parse_str(&paused).unwrap(),
        now + Duration::days(1),
        "paused",
        true,
    )
    .await;
    insert_review_item(
        &pool,
        owner_id,
        Uuid::parse_str(&disabled).unwrap(),
        now + Duration::days(1),
        "disabled",
        true,
    )
    .await;
    insert_review_item(
        &pool,
        owner_id,
        Uuid::parse_str(&auto_off).unwrap(),
        now + Duration::days(1),
        "active",
        false,
    )
    .await;

    let other = register_user(&app, "report-reviews-other@example.com").await;
    let other_id = user_id(&pool, "report-reviews-other@example.com").await;
    let other_content = create_content(&app, &other, "他人的复习项").await;
    insert_review_item(
        &pool,
        other_id,
        Uuid::parse_str(&other_content).unwrap(),
        now + Duration::days(1),
        "active",
        true,
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/reviews",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "复习负荷应成功: {envelope:?}");
    let data = envelope.data.unwrap();

    assert_eq!(data["summary"]["overdue"], 1);
    assert_eq!(data["summary"]["due_today"], 1);
    assert_eq!(data["summary"]["next_7_days"], 2);
    assert_eq!(data["summary"]["active_total"], 4);
    assert_eq!(data["timezone"], "Asia/Shanghai");

    let series = data["daily_series"].as_array().unwrap();
    assert_eq!(series.len(), 7);
    let sum: i64 = series
        .iter()
        .map(|point| point["due_count"].as_i64().unwrap())
        .sum();
    assert_eq!(sum, 2);

    let items = data["items"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["overdue"], true);
    assert!(items[0]["days_until"].as_i64().unwrap() < 0);
}

#[sqlx::test]
async fn review_load_empty_user_returns_zeroes(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "report-reviews-empty@example.com").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/reviews",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["summary"]["overdue"], 0);
    assert_eq!(data["summary"]["due_today"], 0);
    assert_eq!(data["summary"]["next_7_days"], 0);
    assert_eq!(data["summary"]["active_total"], 0);
    assert_eq!(data["daily_series"].as_array().unwrap().len(), 7);
    assert!(
        data["daily_series"]
            .as_array()
            .unwrap()
            .iter()
            .all(|point| point["due_count"] == 0)
    );
    assert_eq!(data["items"].as_array().unwrap().len(), 0);
}
fn total_minutes(series: &Value) -> i64 {
    series
        .as_array()
        .expect("序列应为数组")
        .iter()
        .map(|point| point["minutes"].as_i64().unwrap_or(0))
        .sum()
}

#[sqlx::test]
async fn dashboard_supports_week_and_month_granularity(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let email = "report-granularity@example.com";
    let token = register_user(&app, email).await;
    let owner = user_id(&pool, email).await;

    insert_session(&pool, owner, None, "2026-12-01T10:00:00+08:00", 30, false).await;
    insert_session(&pool, owner, None, "2026-12-08T10:00:00+08:00", 30, false).await;
    insert_session(&pool, owner, None, "2026-12-15T10:00:00+08:00", 10, false).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/dashboard?from=2026-12-01&to=2026-12-31&granularity=day",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    let day_series = &data["daily_series"];
    assert_eq!(day_series.as_array().unwrap().len(), 31);
    assert_eq!(total_minutes(day_series), 70);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/dashboard?from=2026-12-01&to=2026-12-31&granularity=week",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    let week_series = &data["daily_series"];
    assert_eq!(
        week_series.as_array().unwrap().len(),
        5,
        "12 月跨 5 个自然周"
    );
    assert_eq!(total_minutes(week_series), 70);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/dashboard?from=2026-12-01&to=2026-12-31&granularity=month",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    let month_series = &data["daily_series"];
    assert_eq!(month_series.as_array().unwrap().len(), 1);
    assert_eq!(month_series[0]["date"], "2026-12-01");
    assert_eq!(month_series[0]["minutes"], 70);
    assert_eq!(month_series[0]["session_count"], 3);

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/dashboard?from=2026-12-01&to=2026-12-31&granularity=year",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn plan_analysis_supports_month_granularity(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let email = "report-plan-granularity@example.com";
    let token = register_user(&app, email).await;
    let owner = user_id(&pool, email).await;
    let project_id = create_project(&app, &token, "粒度项目").await;
    let project_uuid = Uuid::parse_str(&project_id).unwrap();

    insert_session(
        &pool,
        owner,
        Some(project_uuid),
        "2026-12-08T10:00:00+08:00",
        30,
        false,
    )
    .await;
    sqlx::query(
        "INSERT INTO scheduled_activities \
         (owner_id, scheduled_date, planned_minutes, activity_type, status) \
         VALUES ($1, '2026-12-08', 60, 'free_learning', 'scheduled')",
    )
    .bind(owner)
    .execute(&pool)
    .await
    .unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/plans?from=2026-12-01&to=2026-12-31&granularity=month",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "月粒度计划分析应成功: {envelope:?}");
    let data = envelope.data.unwrap();
    let series = data["daily_series"].as_array().unwrap();
    assert_eq!(series.len(), 1);
    assert_eq!(series[0]["planned_minutes"], 60);
    assert_eq!(series[0]["actual_minutes"], 30);
}
