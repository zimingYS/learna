//! M10 生活记录集成测试：四类 CRUD、授权、导入与 M11 生活统计。

mod support;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use support::{register_user, send_json};

async fn send_raw(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    content_type: &str,
    body: &str,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let envelope = serde_json::from_slice(&bytes).unwrap();
    (status, envelope)
}

fn sleep_body(wake: &str, duration: i32) -> Value {
    json!({
        "sleep_start_at": "2026-11-30T23:00:00+08:00",
        "wake_at": wake,
        "duration_minutes": duration,
        "note": "测试睡眠"
    })
}

#[sqlx::test]
async fn record_crud_and_sleep_wake_day(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "life-crud@example.com").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/life-records?type=sleep",
        Some(&token),
        Some(sleep_body("2026-12-01T07:00:00+08:00", 480)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建睡眠应成功: {envelope:?}");
    let created = envelope.data.unwrap();
    assert_eq!(created["record_type"], "sleep");
    assert_eq!(created["record_date"], "2026-12-01");
    let id = created["id"].as_str().unwrap().to_string();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/life-records?type=sleep&from=2026-12-01&to=2026-12-01",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 1);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/life-records/{id}?type=sleep"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["duration_minutes"], 480);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/life-records/{id}?type=sleep"),
        Some(&token),
        Some(sleep_body("2026-12-01T08:00:00+08:00", 540)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "更新应成功: {envelope:?}");
    assert_eq!(envelope.data.unwrap()["duration_minutes"], 540);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/life-records/{id}?type=sleep"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/life-records/{id}?type=sleep"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/life-records?type=sleep",
        Some(&token),
        Some(sleep_body("2026-11-30T22:00:00+08:00", 480)),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "wake 早于入睡应 422"
    );

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/life-records?type=body",
        Some(&token),
        Some(json!({ "measured_at": "2026-12-01T07:00:00+08:00", "weight_kg": 0 })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "体重 0 应 422");

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/life-records",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "缺 type 应 422");
}

#[sqlx::test]
async fn record_is_owner_scoped(pool: PgPool) {
    let app = support::build_app(pool);
    let owner = register_user(&app, "life-owner@example.com").await;
    let other = register_user(&app, "life-other@example.com").await;

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/life-records?type=body",
        Some(&owner),
        Some(json!({ "measured_at": "2026-12-01T07:00:00+08:00", "weight_kg": 70.0 })),
    )
    .await;
    let id = envelope.data.unwrap()["id"].as_str().unwrap().to_string();

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/life-records/{id}?type=body"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn consents_default_deny_and_revoke(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "life-consent@example.com").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/life-consents",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = envelope.data.unwrap()["items"].as_array().unwrap().clone();
    assert_eq!(items.len(), 5);
    assert!(items.iter().all(|item| item["granted"] == false));

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PUT,
        "/api/v1/life-consents/sleep",
        Some(&token),
        Some(json!({ "granted": true, "purpose": "生成作息建议" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "授权应成功: {envelope:?}");
    assert_eq!(envelope.data.unwrap()["granted"], true);

    let (status, _) = send_json::<Value>(
        &app,
        Method::PUT,
        "/api/v1/life-consents/exercise",
        Some(&token),
        Some(json!({ "granted": true })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "授权缺 purpose 应 422"
    );

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PUT,
        "/api/v1/life-consents/sleep",
        Some(&token),
        Some(json!({ "granted": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["granted"], false);

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/life-consents",
        Some(&token),
        None,
    )
    .await;
    let sleep = envelope.data.unwrap()["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["category"] == "sleep")
        .cloned()
        .unwrap();
    assert_eq!(sleep["granted"], false);
}

#[sqlx::test]
async fn json_and_csv_import_are_atomic(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "life-import@example.com").await;

    let json_body = json!([
        {"record_date": "2026-12-01", "exercise_type": "跑步", "duration_minutes": 30, "distance_meters": 5000},
        {"record_date": "2026-12-01", "exercise_type": "拉伸", "duration_minutes": 10}
    ])
    .to_string();
    let (status, envelope) = send_raw(
        &app,
        Method::POST,
        "/api/v1/life-records/import?type=exercise",
        &token,
        "application/json",
        &json_body,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "JSON 导入应成功: {envelope:?}");
    assert_eq!(envelope["data"]["imported"], 2);

    let csv_body = "record_date,meal_type,content,note\n2026-12-01,lunch,米饭,备注\n";
    let (status, envelope) = send_raw(
        &app,
        Method::POST,
        "/api/v1/life-records/import?type=meal",
        &token,
        "text/csv",
        csv_body,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "CSV 导入应成功: {envelope:?}");
    assert_eq!(envelope["data"]["imported"], 1);

    let bad_json = json!([
        {"record_date": "2026-12-01", "exercise_type": "跑步", "duration_minutes": 30},
        {"record_date": "2026-12-01", "exercise_type": "跑步", "duration_minutes": 0}
    ])
    .to_string();
    let (status, envelope) = send_raw(
        &app,
        Method::POST,
        "/api/v1/life-records/import?type=exercise",
        &token,
        "application/json",
        &bad_json,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        envelope["message"]
            .as_str()
            .is_some_and(|message| message.contains("第 2 条记录")),
        "导入错误必须带记录序号: {envelope}"
    );

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/life-records?type=exercise&from=2026-12-01&to=2026-12-01",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["total"], 2, "坏批次不应部分写入");
}

#[sqlx::test]
async fn life_analysis_summary_and_empty(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "life-stats@example.com").await;

    send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/life-records?type=sleep",
        Some(&token),
        Some(sleep_body("2026-12-01T07:00:00+08:00", 480)),
    )
    .await;
    send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/life-records?type=exercise",
        Some(&token),
        Some(json!({
            "record_date": "2026-12-01", "exercise_type": "跑步",
            "duration_minutes": 30, "distance_meters": 5000
        })),
    )
    .await;
    send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/life-records?type=meal",
        Some(&token),
        Some(json!({"record_date": "2026-12-01", "meal_type": "lunch", "content": "米饭"})),
    )
    .await;
    send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/life-records?type=body",
        Some(&token),
        Some(json!({"measured_at": "2026-12-01T07:00:00+08:00", "weight_kg": 70.5})),
    )
    .await;
    send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/life-records?type=body",
        Some(&token),
        Some(json!({"measured_at": "2026-12-01T20:00:00+08:00", "weight_kg": 70.0})),
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/life?from=2026-12-01&to=2026-12-01",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "生活统计应成功: {envelope:?}");
    let data = envelope.data.unwrap();
    assert_eq!(data["available"], true);
    assert_eq!(data["sleep"]["nights"], 1);
    assert_eq!(data["sleep"]["avg_duration_minutes"], 480);
    assert_eq!(data["exercise"]["sessions"], 1);
    assert_eq!(data["exercise"]["total_distance_meters"], 5000);
    assert_eq!(data["meal"]["total_count"], 1);
    assert_eq!(data["meal"]["lunch"], 1);
    assert_eq!(data["body"]["latest_weight_kg"], 70.0);
    assert_eq!(data["body"]["weight_change_kg"], -0.5);

    let empty = register_user(&app, "life-stats-empty@example.com").await;
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/analytics/life",
        Some(&empty),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["available"], false);
    assert_eq!(data["sleep"]["nights"], 0);
    assert_eq!(data["body"]["latest_weight_kg"], Value::Null);
}
