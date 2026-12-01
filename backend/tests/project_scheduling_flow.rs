//! M02 Phase 2 集成测试：临时标记、投入保障、项目事件与用户隔离。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use chrono::{Datelike, Days, FixedOffset, NaiveDate, Utc};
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

fn china_today() -> NaiveDate {
    let offset = FixedOffset::east_opt(8 * 3600).expect("UTC+8 是合法偏移");
    Utc::now().with_timezone(&offset).date_naive()
}

fn monday_of(date: NaiveDate) -> NaiveDate {
    date - Days::new(date.weekday().num_days_from_monday() as u64)
}

async fn create_session(
    app: &Router,
    token: &str,
    project_id: &str,
    date: NaiveDate,
    start_hour: u32,
    end_hour: u32,
) {
    let body = json!({
        "title": "投入保障测试活动",
        "started_at": format!("{}T{:02}:00:00+08:00", date.format("%Y-%m-%d"), start_hour),
        "ended_at": format!("{}T{:02}:00:00+08:00", date.format("%Y-%m-%d"), end_hour),
        "primary_project_id": project_id
    });
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/learning-sessions",
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建学习活动应成功: {envelope:?}");
}

#[sqlx::test]
async fn priority_override_lifecycle_and_duplicate_guard(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "scheduling-priority@example.com").await;
    let project_id = create_project(&app, &token, "临时标记项目").await;

    let body = json!({
        "marker_type": "this_week_focus",
        "effective_from": "2026-11-30T00:00:00+08:00",
        "effective_until": "2026-12-07T23:59:59+08:00",
        "note": "本周主攻"
    });
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/priority-overrides"),
        Some(&token),
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建标记应成功: {envelope:?}");
    let data = envelope.data.unwrap();
    assert_eq!(data["item"]["marker_type"], "this_week_focus");
    assert_eq!(data["item"]["status"], "active");
    assert_eq!(data["conflicts"], json!([]));
    let override_id = data["item"]["id"].as_str().unwrap().to_string();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/priority-overrides"),
        Some(&token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "同类型 active 应 409");
    assert_eq!(envelope.code, "CONFLICT");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/priority-overrides"),
        Some(&token),
        Some(json!({
            "marker_type": "sprint",
            "effective_from": "2026-11-30T00:00:00+08:00",
            "effective_until": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "不同类型可并存: {envelope:?}");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/projects/{project_id}/priority-overrides/{override_id}"),
        Some(&token),
        Some(json!({ "note": "改为本周重点：极限" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "修改标记应成功: {envelope:?}");
    assert_eq!(envelope.data.unwrap()["item"]["note"], "改为本周重点：极限");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/priority-overrides/{override_id}/cancel"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["item"]["status"], "cancelled");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/priority-overrides/{override_id}/cancel"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "重复取消应幂等");
    assert_eq!(envelope.data.unwrap()["item"]["status"], "cancelled");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/priority-overrides?status=cancelled"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["total"], 1);
    assert_eq!(data["items"][0]["status"], "cancelled");
}

#[sqlx::test]
async fn priority_conflicts_are_warnings_not_blocks(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "scheduling-conflict@example.com").await;
    let project_id = create_project(&app, &token, "冲突项目").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/commitment-rules"),
        Some(&token),
        Some(json!({
            "period_type": "weekly",
            "metric_type": "learning_minutes",
            "target_value": 300,
            "effective_from": "2026-12-01"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建保障规则应成功: {envelope:?}");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/priority-overrides"),
        Some(&token),
        Some(json!({
            "marker_type": "paused_commitment",
            "effective_from": "2026-11-30T00:00:00+08:00",
            "effective_until": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "冲突不应阻断创建: {envelope:?}");
    let data = envelope.data.unwrap();
    let conflicts = data["conflicts"].as_array().unwrap();
    assert!(
        conflicts
            .iter()
            .any(|item| item["kind"] == "paused_vs_commitment_rule"),
        "应返回暂停投入与保障规则的冲突: {conflicts:?}"
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/priority-overrides"),
        Some(&token),
        Some(json!({
            "marker_type": "sprint",
            "effective_from": "2026-11-30T00:00:00+08:00",
            "effective_until": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert!(
        data["conflicts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["kind"] == "sprint_vs_paused"),
        "冲刺与暂停应提示冲突: {:?}",
        data["conflicts"]
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/commitment-status"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert!(
        data["conflicts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["kind"] == "paused_vs_commitment_rule"),
        "进度接口也应返回冲突提示"
    );
}

#[sqlx::test]
async fn commitment_rules_crud_and_bounds(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "scheduling-rules@example.com").await;
    let project_id = create_project(&app, &token, "保障规则项目").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/commitment-rules"),
        Some(&token),
        Some(json!({
            "period_type": "weekly",
            "metric_type": "learning_days",
            "target_value": 8,
            "effective_from": "2026-12-01"
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "learning_days 超上界应 422"
    );
    assert_eq!(envelope.code, "VALIDATION_ERROR");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/commitment-rules"),
        Some(&token),
        Some(json!({
            "period_type": "weekly",
            "metric_type": "learning_days",
            "target_value": 7,
            "effective_from": "2026-12-01",
            "note": "每周至少 7 天"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建规则应成功: {envelope:?}");
    let rule_id = envelope.data.unwrap()["id"].as_str().unwrap().to_string();

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/projects/{project_id}/commitment-rules/{rule_id}"),
        Some(&token),
        Some(json!({ "target_value": 8 })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/projects/{project_id}/commitment-rules/{rule_id}"),
        Some(&token),
        Some(json!({ "target_value": 3, "enabled": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["target_value"], 3);
    assert_eq!(data["enabled"], false);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/commitment-rules?enabled=false"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 1);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/projects/{project_id}/commitment-rules/{rule_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/commitment-rules"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 0);
}

#[sqlx::test]
async fn commitment_status_aggregates_primary_project_sessions(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "scheduling-status@example.com").await;
    let project_id = create_project(&app, &token, "进度项目").await;
    let monday = monday_of(china_today());

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/commitment-rules"),
        Some(&token),
        Some(json!({
            "period_type": "weekly",
            "metric_type": "learning_minutes",
            "target_value": 120,
            "effective_from": "2020-01-01"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/commitment-rules"),
        Some(&token),
        Some(json!({
            "period_type": "weekly",
            "metric_type": "learning_days",
            "target_value": 2,
            "effective_from": "2020-01-01"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    create_session(&app, &token, &project_id, monday, 9, 10).await;
    create_session(&app, &token, &project_id, monday, 11, 13).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/commitment-status"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    let items = data["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);

    let minutes = items
        .iter()
        .find(|item| item["metric_type"] == "learning_minutes")
        .expect("应有时长规则进度");
    assert_eq!(minutes["achieved_value"], 180);
    assert_eq!(minutes["metric_basis"], "learning_minutes");
    assert_eq!(minutes["risk"], "met");

    let days = items
        .iter()
        .find(|item| item["metric_type"] == "learning_days")
        .expect("应有学习天数规则进度");
    assert_eq!(days["achieved_value"], 1);
    assert_eq!(days["metric_basis"], "raw_activity_days");
}

#[sqlx::test]
async fn project_events_record_key_changes(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "scheduling-events@example.com").await;
    let project_id = create_project(&app, &token, "事件项目").await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/projects/{project_id}"),
        Some(&token),
        Some(json!({ "importance_level": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/activate"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/priority-overrides"),
        Some(&token),
        Some(json!({
            "marker_type": "this_week_focus",
            "effective_from": "2026-11-30T00:00:00+08:00",
            "effective_until": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/commitment-rules"),
        Some(&token),
        Some(json!({
            "period_type": "daily",
            "metric_type": "learning_minutes",
            "target_value": 60,
            "effective_from": "2026-12-01"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/archive"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/events?page_size=50"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    let types: Vec<&str> = data["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["event_type"].as_str().unwrap())
        .collect();
    for expected in [
        "created",
        "importance_changed",
        "status_changed",
        "priority_override_changed",
        "commitment_rule_changed",
        "archived",
    ] {
        assert!(types.contains(&expected), "缺少事件 {expected}: {types:?}");
    }

    let importance = data["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["event_type"] == "importance_changed")
        .expect("应有重要程度事件");
    assert_eq!(importance["from_value"]["importance_level"], 3);
    assert_eq!(importance["to_value"]["importance_level"], 5);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/events?event_type=status_changed"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["total"], 1);
    assert_eq!(data["items"][0]["from_value"]["status"], "draft");
    assert_eq!(data["items"][0]["to_value"]["status"], "active");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/events?page=1&page_size=1"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["items"].as_array().unwrap().len(), 1);
    assert!(data["total"].as_i64().unwrap() >= 6);
}

#[sqlx::test]
async fn expired_marker_is_reconciled_on_read(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "scheduling-expired@example.com").await;
    let project_id = create_project(&app, &token, "过期项目").await;
    let owner_id = user_id(&pool, "scheduling-expired@example.com").await;

    sqlx::query(
        r#"
        INSERT INTO project_priority_overrides
            (owner_id, project_id, marker_type, effective_from, effective_until, status)
        VALUES ($1, $2, 'sprint', now() - interval '2 days', now() - interval '1 day', 'active')
        "#,
    )
    .bind(owner_id)
    .bind(Uuid::parse_str(&project_id).unwrap())
    .execute(&pool)
    .await
    .expect("插入过期标记应成功");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/priority-overrides"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["items"][0]["status"], "expired");

    let db_status = sqlx::query_scalar::<_, String>(
        "SELECT status FROM project_priority_overrides WHERE owner_id = $1",
    )
    .bind(owner_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(db_status, "expired", "读取时应追平数据库状态");
}

#[sqlx::test]
async fn scheduling_endpoints_are_user_isolated(pool: PgPool) {
    let app = support::build_app(pool);
    let alice = register_user(&app, "scheduling-alice@example.com").await;
    let bob = register_user(&app, "scheduling-bob@example.com").await;
    let project_id = create_project(&app, &alice, "Alice 的项目").await;

    for (method, path) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/priority-overrides"),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/commitment-rules"),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/commitment-status"),
        ),
        (Method::GET, format!("/api/v1/projects/{project_id}/events")),
    ] {
        let (status, envelope) = send_json::<Value>(&app, method, &path, Some(&bob), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "越权读取应 404: {path}");
        assert_eq!(envelope.code, "NOT_FOUND");
    }

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/priority-overrides"),
        Some(&bob),
        Some(json!({
            "marker_type": "sprint",
            "effective_from": "2026-11-30T00:00:00+08:00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "越权写入应 404");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{project_id}/priority-overrides"),
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        envelope.data.unwrap()["total"],
        0,
        "本人数据不被越权操作影响"
    );
}
