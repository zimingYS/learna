//! M12 Phase 1 提案集成测试：生成、接受、拒绝、冲突回滚、过期与越权。
//!
//! ai-service 用本地 axum 桩顶替，验证「HTTP → 信封 → 结构校验 → 落库」全链路。

mod support;

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use support::{AuthData, send_json};

const INTERNAL_TOKEN: &str = "test-internal-token";

// ==================== ai-service 桩 ====================

#[derive(Clone)]
struct StubCtx {
    captured: Arc<Mutex<Vec<Value>>>,
    data: Value,
}

async fn stub_propose(
    State(ctx): State<StubCtx>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    ctx.captured.lock().expect("桩锁未中毒").push(payload);
    let token = headers
        .get("x-internal-token")
        .and_then(|value| value.to_str().ok());
    assert_eq!(token, Some(INTERNAL_TOKEN));

    Json(json!({ "code": "200", "message": "success", "data": ctx.data })).into_response()
}

async fn spawn_stub(data: Value) -> (String, Arc<Mutex<Vec<Value>>>) {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let ctx = StubCtx {
        captured: Arc::clone(&captured),
        data,
    };
    let app = Router::new()
        .route("/internal/plans/propose-adjustment", post(stub_propose))
        .with_state(ctx);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定随机端口");
    let addr = listener.local_addr().expect("读取本地地址");
    tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });

    (format!("http://{addr}"), captured)
}

// ==================== 夹具 ====================

async fn user(app: &axum::Router, email: &str) -> (String, Uuid) {
    let (status, envelope) = send_json::<AuthData>(
        app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": email,
            "password": "passw0rd",
            "display_name": "测试用户"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.expect("注册应返回认证数据");
    (data.token, data.user.id.parse().expect("用户 ID 应为 UUID"))
}

async fn create_project(pool: &PgPool, owner_id: Uuid, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO learning_projects (owner_id, name, status) \
         VALUES ($1, $2, 'active') RETURNING id",
    )
    .bind(owner_id)
    .bind(name)
    .fetch_one(pool)
    .await
    .expect("插入项目")
}

fn at(value: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .expect("合法 RFC 3339")
        .with_timezone(&Utc)
}

async fn create_activity(
    pool: &PgPool,
    owner_id: Uuid,
    date: &str,
    starts_at: Option<DateTime<Utc>>,
    ends_at: Option<DateTime<Utc>>,
    minutes: i32,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO scheduled_activities \
         (owner_id, scheduled_date, starts_at, ends_at, planned_minutes, activity_type, status) \
         VALUES ($1, $2::date, $3, $4, $5, 'free_learning', 'scheduled') RETURNING id",
    )
    .bind(owner_id)
    .bind(date)
    .bind(starts_at)
    .bind(ends_at)
    .bind(minutes)
    .fetch_one(pool)
    .await
    .expect("插入计划活动")
}

async fn create_activity_in_project(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    date: &str,
    minutes: i32,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO scheduled_activities \
         (owner_id, project_id, scheduled_date, starts_at, ends_at, planned_minutes, activity_type, status) \
         VALUES ($1, $2, $3::date, NULL, NULL, $4, 'free_learning', 'scheduled') RETURNING id",
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(date)
    .bind(minutes)
    .fetch_one(pool)
    .await
    .expect("插入项目计划活动")
}

async fn insert_proposal(
    pool: &PgPool,
    owner_id: Uuid,
    target_id: Uuid,
    payload: Value,
    created_days_ago: i32,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO change_proposals \
         (owner_id, proposal_type, target_type, target_id, payload, reason, status, created_at) \
         VALUES ($1, 'schedule_change', 'scheduled_activity', $2, $3, '测试提案', 'pending', \
                 now() - make_interval(days => $4)) RETURNING id",
    )
    .bind(owner_id)
    .bind(target_id)
    .bind(sqlx::types::Json(&payload))
    .bind(created_days_ago)
    .fetch_one(pool)
    .await
    .expect("插入提案")
}

async fn insert_roadmap_proposal(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    title: &str,
) -> Uuid {
    let payload = json!({
        "action": "create_task",
        "project_id": project_id,
        "title": title,
        "description": null,
        "stage_id": null,
        "priority": 3,
        "estimated_minutes": 60
    });
    sqlx::query_scalar(
        "INSERT INTO change_proposals \
         (owner_id, proposal_type, target_type, target_id, payload, reason, status) \
         VALUES ($1, 'roadmap_change', 'learning_task', NULL, $2, '测试路线提案', 'pending') \
         RETURNING id",
    )
    .bind(owner_id)
    .bind(sqlx::types::Json(&payload))
    .fetch_one(pool)
    .await
    .expect("插入路线提案")
}

fn reschedule_payload(activity_id: Uuid, date: &str) -> Value {
    json!({
        "action": "reschedule",
        "scheduled_activity_id": activity_id,
        "scheduled_date": date,
        "starts_at": null,
        "ends_at": null,
        "planned_minutes": 60
    })
}

fn schedule_draft(activity_id: Uuid, date: &str) -> Value {
    json!({
        "proposal_type": "schedule_change",
        "target_type": "scheduled_activity",
        "target_id": activity_id,
        "reason": "与近期练习安排冲突, 建议顺延",
        "payload": reschedule_payload(activity_id, date)
    })
}

// ==================== 用例 ====================

#[sqlx::test]
async fn generate_persists_pending_and_accept_reschedules(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let (token, owner_id) = user(&app, "proposal-reschedule@example.com").await;
    create_project(&pool, owner_id, "408").await;
    let activity_id = create_activity(&pool, owner_id, "2026-12-01", None, None, 60).await;

    let (base_url, captured) = spawn_stub(json!({
        "model": "stub-model",
        "proposals": [schedule_draft(activity_id, "2026-12-02")]
    }))
    .await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/ai/plans/propose",
        Some(&token),
        Some(json!({"period_days": 7})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "生成应成功: {envelope:?}");
    let data = envelope.data.expect("生成应返回数据");
    assert_eq!(data["model"], "stub-model");
    assert_eq!(data["items"].as_array().unwrap().len(), 1);
    let proposal_id = data["items"][0]["id"].as_str().unwrap().to_string();
    assert_eq!(data["items"][0]["status"], "pending");
    assert_eq!(data["items"][0]["is_expired"], false);
    assert_eq!(data["items"][0]["target_id"], activity_id.to_string());
    assert_eq!(captured.lock().unwrap().len(), 1);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/proposals/{proposal_id}/accept"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "接受应成功: {envelope:?}");
    let applied = envelope.data.expect("接受应返回提案");
    assert_eq!(applied["status"], "applied");
    assert!(applied["applied_at"].is_string());

    let (date, proposal_ref): (String, Option<Uuid>) = sqlx::query_as(
        "SELECT scheduled_date::text, proposal_id FROM scheduled_activities WHERE id = $1",
    )
    .bind(activity_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(date, "2026-12-02");
    assert_eq!(proposal_ref, Some(proposal_id.parse().unwrap()));

    let audit_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_events WHERE action = 'proposal.apply' AND target_id = $1",
    )
    .bind(proposal_id.parse::<Uuid>().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit_count, 1, "接受提案必须写审计");
}

#[sqlx::test]
async fn accept_roadmap_creates_ai_task(pool: PgPool) {
    let (base_url, _) = spawn_stub(json!({ "model": "stub", "proposals": [] })).await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));
    let (token, owner_id) = user(&app, "proposal-task@example.com").await;
    let project_id = create_project(&pool, owner_id, "数学").await;
    create_activity(&pool, owner_id, "2026-12-01", None, None, 45).await;

    let (base_url, _) = spawn_stub(json!({
        "model": "stub-model",
        "proposals": [{
            "proposal_type": "roadmap_change",
            "target_type": "learning_task",
            "target_id": null,
            "reason": "数学任务停滞, 拆分小任务",
            "payload": {
                "action": "create_task",
                "project_id": project_id,
                "title": "完成第二章练习",
                "description": null,
                "stage_id": null,
                "priority": 2,
                "estimated_minutes": 90
            }
        }]
    }))
    .await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/ai/plans/propose",
        Some(&token),
        Some(json!({"period_days": 7})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "生成应成功: {envelope:?}");
    let proposal_id = envelope.data.unwrap()["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/proposals/{proposal_id}/accept"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "接受应成功: {envelope:?}");
    let applied = envelope.data.unwrap();
    let task_id = applied["target_id"].as_str().expect("target_id 应回填");
    assert_eq!(applied["status"], "applied");

    let (title, created_source, status, priority): (String, String, String, i16) = sqlx::query_as(
        "SELECT title, created_source, status, priority FROM learning_tasks WHERE id = $1",
    )
    .bind(task_id.parse::<Uuid>().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(title, "完成第二章练习");
    assert_eq!(created_source, "ai");
    assert_eq!(status, "todo");
    assert_eq!(priority, 2);
}

#[sqlx::test]
async fn conflicting_reschedule_returns_409_and_keeps_pending(pool: PgPool) {
    let (base_url, _) = spawn_stub(json!({ "model": "stub", "proposals": [] })).await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));
    let (token, owner_id) = user(&app, "proposal-conflict@example.com").await;
    create_project(&pool, owner_id, "408").await;
    let movable = create_activity(&pool, owner_id, "2026-12-01", None, None, 60).await;
    create_activity(
        &pool,
        owner_id,
        "2026-12-02",
        Some(at("2026-12-02T09:00:00Z")),
        Some(at("2026-12-02T10:00:00Z")),
        60,
    )
    .await;

    let (base_url, _) = spawn_stub(json!({
        "model": "stub-model",
        "proposals": [{
            "proposal_type": "schedule_change",
            "target_type": "scheduled_activity",
            "target_id": movable,
            "reason": "改到 12-02 上午",
            "payload": {
                "action": "reschedule",
                "scheduled_activity_id": movable,
                "scheduled_date": "2026-12-02",
                "starts_at": "2026-12-02T09:30:00Z",
                "ends_at": "2026-12-02T10:30:00Z",
                "planned_minutes": 60
            }
        }]
    }))
    .await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/ai/plans/propose",
        Some(&token),
        Some(json!({})),
    )
    .await;
    let proposal_id = envelope.data.unwrap()["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/proposals/{proposal_id}/accept"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (proposal_status, date): (String, String) = sqlx::query_as(
        "SELECT cp.status, sa.scheduled_date::text \
         FROM change_proposals cp JOIN scheduled_activities sa ON sa.id = $2 \
         WHERE cp.id = $1",
    )
    .bind(proposal_id.parse::<Uuid>().unwrap())
    .bind(movable)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(proposal_status, "pending");
    assert_eq!(date, "2026-12-01");
}

#[sqlx::test]
async fn expired_proposal_cannot_be_accepted_but_can_be_rejected(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let (token, owner_id) = user(&app, "proposal-expired@example.com").await;
    create_project(&pool, owner_id, "408").await;
    let activity_id = create_activity(&pool, owner_id, "2026-12-01", None, None, 60).await;
    let proposal_id = insert_proposal(
        &pool,
        owner_id,
        activity_id,
        reschedule_payload(activity_id, "2026-12-03"),
        8,
    )
    .await;

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/proposals/{proposal_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["is_expired"], true);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/proposals/{proposal_id}/accept"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/proposals/{proposal_id}/reject"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["status"], "rejected");

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/proposals/{proposal_id}/reject"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn payload_whitelist_blocks_extra_fields(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let (token, owner_id) = user(&app, "proposal-payload@example.com").await;
    create_project(&pool, owner_id, "408").await;
    let activity_id = create_activity(&pool, owner_id, "2026-12-01", None, None, 60).await;
    let mut payload = reschedule_payload(activity_id, "2026-12-03");
    payload["importance_level"] = json!(5);
    let proposal_id = insert_proposal(&pool, owner_id, activity_id, payload, 0).await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/proposals/{proposal_id}/accept"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let status: String = sqlx::query_scalar("SELECT status FROM change_proposals WHERE id = $1")
        .bind(proposal_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "pending");
}

#[sqlx::test]
async fn proposal_is_owner_scoped(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let (owner_token, owner_id) = user(&app, "proposal-owner@example.com").await;
    let (other_token, _) = user(&app, "proposal-other@example.com").await;
    create_project(&pool, owner_id, "408").await;
    let activity_id = create_activity(&pool, owner_id, "2026-12-01", None, None, 60).await;
    let proposal_id = insert_proposal(
        &pool,
        owner_id,
        activity_id,
        reschedule_payload(activity_id, "2026-12-02"),
        0,
    )
    .await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/proposals/{proposal_id}"),
        Some(&other_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/proposals/{proposal_id}/accept"),
        Some(&other_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/proposals",
        Some(&owner_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 1);
}

#[sqlx::test]
async fn list_filters_schedule_proposals_by_project(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let (token, owner_id) = user(&app, "proposal-project-filter@example.com").await;
    let project_a = create_project(&pool, owner_id, "项目 A").await;
    let project_b = create_project(&pool, owner_id, "项目 B").await;
    let activity_a = create_activity_in_project(&pool, owner_id, project_a, "2026-12-01", 60).await;
    let activity_b = create_activity_in_project(&pool, owner_id, project_b, "2026-12-01", 60).await;
    let proposal_a = insert_proposal(
        &pool,
        owner_id,
        activity_a,
        reschedule_payload(activity_a, "2026-12-02"),
        0,
    )
    .await;
    let proposal_b = insert_proposal(
        &pool,
        owner_id,
        activity_b,
        reschedule_payload(activity_b, "2026-12-02"),
        0,
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/proposals?project_id={project_a}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.expect("列表应返回数据");
    assert_eq!(data["total"], 1);
    assert_eq!(data["items"][0]["id"], proposal_a.to_string());

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/proposals?project_id={project_b}"),
        Some(&token),
        None,
    )
    .await;
    let data = envelope.data.expect("列表应返回数据");
    assert_eq!(data["total"], 1);
    assert_eq!(data["items"][0]["id"], proposal_b.to_string());

    let (_, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/proposals", Some(&token), None).await;
    assert_eq!(envelope.data.unwrap()["total"], 2);

    let missing = Uuid::new_v4();
    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/proposals?project_id={missing}"),
        Some(&token),
        None,
    )
    .await;
    let data = envelope.data.expect("列表应返回数据");
    assert_eq!(data["total"], 0);
    assert!(data["items"].as_array().unwrap().is_empty());

    let (_, other_id) = user(&app, "proposal-project-filter-other@example.com").await;
    let other_project = create_project(&pool, other_id, "他人项目").await;
    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/proposals?project_id={other_project}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["total"], 0);
}

#[sqlx::test]
async fn list_filters_roadmap_proposals_by_payload_project(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let (token, owner_id) = user(&app, "proposal-roadmap-filter@example.com").await;
    let project_a = create_project(&pool, owner_id, "项目 A").await;
    let project_b = create_project(&pool, owner_id, "项目 B").await;
    let proposal_a = insert_roadmap_proposal(&pool, owner_id, project_a, "完成项目 A 的任务").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/proposals?project_id={project_a}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.expect("列表应返回数据");
    assert_eq!(data["total"], 1);
    assert_eq!(data["items"][0]["id"], proposal_a.to_string());

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/proposals?project_id={project_b}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["total"], 0);
}

#[sqlx::test]
async fn generate_without_planning_data_does_not_call_model(pool: PgPool) {
    let (base_url, captured) = spawn_stub(json!({ "model": "stub", "proposals": [] })).await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));
    let (token, _) = user(&app, "proposal-empty@example.com").await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/ai/plans/propose",
        Some(&token),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(captured.lock().unwrap().is_empty());
}

#[sqlx::test]
async fn invalid_model_output_is_502_and_nothing_is_persisted(pool: PgPool) {
    let (base_url, _) = spawn_stub(json!({ "model": "stub", "proposals": [] })).await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));
    let (token, owner_id) = user(&app, "proposal-invalid@example.com").await;
    create_project(&pool, owner_id, "408").await;

    let (base_url, _) = spawn_stub(json!({
        "model": "stub-model",
        "proposals": [{
            "proposal_type": "content_create",
            "target_type": "learning_content",
            "target_id": null,
            "reason": "不应支持的提案类型",
            "payload": {}
        }]
    }))
    .await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));

    create_activity(&pool, owner_id, "2026-12-01", None, None, 60).await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/ai/plans/propose",
        Some(&token),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM change_proposals")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
}
