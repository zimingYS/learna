//! 横切审计：项目 purge / 固定截止改期写入审计，且审计行在业务删除后仍保留。

mod support;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use support::{register_user, send_json};

async fn owner_id(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn create_project(app: &axum::Router, token: &str, body: Value) -> String {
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
async fn purge_writes_durable_audit_event(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let email = "audit-purge@example.com";
    let token = register_user(&app, email).await;
    let owner = owner_id(&pool, email).await;
    let project_id = create_project(&app, &token, json!({"name": "审计待删项目"})).await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/purge"),
        Some(&token),
        Some(json!({"confirm_name": "审计待删项目"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let project_uuid = Uuid::parse_str(&project_id).unwrap();
    let audit_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_events \
         WHERE action = 'project.purge' AND target_id = $1 AND actor_id = $2",
    )
    .bind(project_uuid)
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit_count, 1, "purge 必须在业务事务内写审计");

    let metadata: Value = sqlx::query_scalar(
        "SELECT metadata FROM audit_events \
         WHERE action = 'project.purge' AND target_id = $1 AND actor_id = $2 \
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(project_uuid)
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(metadata["name"], "审计待删项目");

    let projects: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM learning_projects WHERE id = $1")
        .bind(project_uuid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(projects, 0, "项目已物理删除，审计行仍存在");
}

#[sqlx::test]
async fn extend_deadline_writes_audit_event(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let email = "audit-deadline@example.com";
    let token = register_user(&app, email).await;
    let owner = owner_id(&pool, email).await;
    let project_id = create_project(
        &app,
        &token,
        json!({
            "name": "改期项目",
            "deadline_type": "fixed",
            "deadline_at": "2027-01-01T00:00:00Z"
        }),
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project_id}/extend-deadline"),
        Some(&token),
        Some(json!({
            "new_deadline_at": "2027-02-01T00:00:00Z",
            "reason": "考试时间调整"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "改期应成功: {envelope:?}");

    let project_uuid = Uuid::parse_str(&project_id).unwrap();
    let audit_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_events \
         WHERE action = 'project.extend_deadline' AND target_id = $1 AND actor_id = $2",
    )
    .bind(project_uuid)
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit_count, 1, "改期必须在业务事务内写审计");

    let metadata: Value = sqlx::query_scalar(
        "SELECT metadata FROM audit_events \
         WHERE action = 'project.extend_deadline' AND target_id = $1 AND actor_id = $2 \
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(project_uuid)
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(metadata["reason"], "考试时间调整");
    assert!(metadata["old_deadline_at"].is_string());
    assert!(metadata["new_deadline_at"].is_string());
}
