//! M04 Phase 2 集成测试：动态优先级评分与按日超载建议。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use chrono::{FixedOffset, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use support::{register_user, send_json};

fn china_today() -> String {
    let offset = FixedOffset::east_opt(8 * 3600).expect("UTC+8 合法");
    Utc::now()
        .with_timezone(&offset)
        .date_naive()
        .format("%Y-%m-%d")
        .to_string()
}

async fn create_project(app: &Router, token: &str, body: Value) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/projects",
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建项目应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn priorities_rank_importance_and_deadline(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "priority-rank@example.com").await;

    let low = create_project(
        &app,
        &token,
        json!({"name": "低优先级", "importance_level": 1}),
    )
    .await;
    let mut high_deadline = (Utc::now() + chrono::Duration::days(2)).to_rfc3339();
    high_deadline = high_deadline.replace("+00:00", "Z");
    let high = create_project(
        &app,
        &token,
        json!({
            "name": "高优先级",
            "importance_level": 5,
            "deadline_type": "soft",
            "deadline_at": high_deadline
        }),
    )
    .await;

    for project_id in [&low, &high] {
        let (status, _) = send_json::<Value>(
            &app,
            Method::POST,
            &format!("/api/v1/projects/{project_id}/activate"),
            Some(&token),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "项目应可激活");
    }

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/scheduling/priorities",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = envelope.data.unwrap()["items"].as_array().unwrap().clone();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["project_id"], high);
    assert_eq!(items[1]["project_id"], low);
    assert!(
        items[0]["priority_score"].as_i64().unwrap() > items[1]["priority_score"].as_i64().unwrap()
    );
    let reasons = items[0]["priority_reasons"].as_array().unwrap();
    assert!(
        reasons
            .iter()
            .any(|reason| reason.as_str().unwrap().contains("基础重要程度"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.as_str().unwrap().contains("截止"))
    );
    assert_eq!(items[0]["deadline_risk"], "high");
}

#[sqlx::test]
async fn suggestions_detect_over_budget(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "priority-suggest@example.com").await;
    let today = china_today();
    create_project(
        &app,
        &token,
        json!({"name": "学习项目", "importance_level": 4}),
    )
    .await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::PUT,
        &format!("/api/v1/daily-goals/{today}"),
        Some(&token),
        Some(json!({"target_minutes": 120})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": today,
            "planned_minutes": 60,
            "activity_type": "free_learning"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/scheduling/suggestions?date={today}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["target_minutes"], 120);
    assert_eq!(data["scheduled_minutes"], 60);
    assert_eq!(data["remaining_minutes"], 60);
    assert_eq!(data["over_budget"], false);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/scheduled-activities",
        Some(&token),
        Some(json!({
            "scheduled_date": today,
            "planned_minutes": 90,
            "activity_type": "free_learning"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/scheduling/suggestions?date={today}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["scheduled_minutes"], 150);
    assert_eq!(data["over_budget"], true);
    assert!(!data["advice"].as_array().unwrap().is_empty());
}

#[sqlx::test]
async fn scheduling_priorities_are_user_isolated(pool: PgPool) {
    let app = support::build_app(pool);
    let alice = register_user(&app, "priority-alice@example.com").await;
    let bob = register_user(&app, "priority-bob@example.com").await;
    create_project(&app, &alice, json!({"name": "Alice 项目"})).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/scheduling/priorities",
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["items"].as_array().unwrap().len(), 0);
}
