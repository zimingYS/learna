//! M06 Phase 3 集成测试：总体掌握的加权聚合、快照、历史与用户隔离。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use chrono::{Days, Utc};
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
    assert_eq!(status, StatusCode::OK);
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_content(app: &Router, token: &str, title: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/learning-contents",
        Some(token),
        Some(json!({ "content_type": "knowledge_point", "title": title })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建内容应成功: {envelope:?}");
    envelope.data.unwrap()["item"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn user_id(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .expect("测试用户应存在")
}

async fn link_content(pool: &PgPool, project_id: &str, content_id: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_contents (project_id, content_id) VALUES ($1, $2) RETURNING id",
    )
    .bind(Uuid::parse_str(project_id).unwrap())
    .bind(Uuid::parse_str(content_id).unwrap())
    .fetch_one(pool)
    .await
    .expect("关联内容应成功")
}

async fn insert_assessment(
    pool: &PgPool,
    owner_id: Uuid,
    project_content_id: Uuid,
    level: i16,
    confidence: f64,
    assessed_at: chrono::DateTime<Utc>,
) {
    sqlx::query(
        r#"
        INSERT INTO mastery_assessments (
            owner_id, project_content_id, recognized_level, confidence,
            assessment_method, assessed_at, confirmed_at
        ) VALUES ($1, $2, $3, $4, 'self_report', $5, now())
        "#,
    )
    .bind(owner_id)
    .bind(project_content_id)
    .bind(level)
    .bind(confidence)
    .bind(assessed_at)
    .execute(pool)
    .await
    .expect("插入评价应成功");
}

#[sqlx::test]
async fn overall_mastery_aggregates_weighted_levels_and_upserts_snapshot(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "overall-mastery@example.com").await;
    let owner_id = user_id(&pool, "overall-mastery@example.com").await;

    let content_id = create_content(&app, &token, "极限的定义").await;
    let project_a = create_project(&app, &token, "高数").await;
    let project_b = create_project(&app, &token, "考研数学").await;
    let pc_a = link_content(&pool, &project_a, &content_id).await;
    let pc_b = link_content(&pool, &project_b, &content_id).await;

    let now = Utc::now();
    insert_assessment(&pool, owner_id, pc_a, 4, 1.0, now - Days::new(180)).await;
    insert_assessment(&pool, owner_id, pc_b, 1, 1.0, now).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/overall-mastery/{content_id}/evaluate"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "总体评估应成功: {envelope:?}");
    let data = envelope.data.unwrap();
    assert_eq!(
        data["current_level"], 2,
        "应按时间衰减加权，不是取最高/最新"
    );
    assert_eq!(data["confidence"], 1.0);
    assert_eq!(data["assessment_method"], "weighted-recency-v1");
    assert_eq!(data["content_title"], "极限的定义");
    assert!(
        data["explanation"]
            .as_str()
            .unwrap()
            .contains("90 天半衰期"),
        "应给出可解释摘要"
    );
    let first_assessment_id = data["latest_assessment_id"].as_str().unwrap().to_string();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/overall-mastery/{content_id}/evaluate"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let second_assessment_id = envelope.data.unwrap()["latest_assessment_id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(
        first_assessment_id, second_assessment_id,
        "每次重算都应追加一条历史"
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/overall-mastery/{content_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let detail = envelope.data.unwrap();
    assert_eq!(detail["current"]["current_level"], 2);
    assert_eq!(detail["history"].as_array().unwrap().len(), 2);
    assert_eq!(
        detail["history"][0]["id"].as_str().unwrap(),
        second_assessment_id
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/overall-mastery",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let list = envelope.data.unwrap();
    assert_eq!(list["total"], 1);
    assert_eq!(list["items"][0]["content_id"], content_id);
    assert_eq!(list["items"][0]["current_level"], 2);
}

#[sqlx::test]
async fn overall_mastery_rejects_content_without_project_recognitions(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "overall-empty@example.com").await;
    let content_id = create_content(&app, &token, "尚未评价的内容").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/overall-mastery/{content_id}/evaluate"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(envelope.code, "VALIDATION_ERROR");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/overall-mastery/{content_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "无快照时应返回空详情而不是错误");
    let detail = envelope.data.unwrap();
    assert_eq!(detail["current"], Value::Null);
    assert_eq!(detail["history"], json!([]));
}

#[sqlx::test]
async fn overall_mastery_is_owner_scoped(pool: PgPool) {
    let app = support::build_app(pool);
    let alice = register_user(&app, "overall-alice@example.com").await;
    let bob = register_user(&app, "overall-bob@example.com").await;
    let content_id = create_content(&app, &alice, "Alice 的内容").await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/overall-mastery/{content_id}/evaluate"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/overall-mastery/{content_id}"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/overall-mastery",
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 0);
}
