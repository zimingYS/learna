use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::{Request, StatusCode};
use axum::response::Response;
use chrono::{Datelike, Duration, NaiveDate, Utc};
use learna_api::app::{AppState, build_app};
use learna_api::config::{AiProviderConfig, AppConfig};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_PASSWORD: &str = "correct horse battery staple";
const TEST_TIMEZONE: &str = "Asia/Shanghai";

/// P2 tests exercise the real API against PostgreSQL. Without TEST_DATABASE_URL
/// they are skipped so `cargo test` still works in a database-less environment.
async fn test_pool() -> Option<PgPool> {
    let database_url = std::env::var("TEST_DATABASE_URL").ok()?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("connect to TEST_DATABASE_URL");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("apply migrations for the integration test database");

    Some(pool)
}

fn test_app(pool: PgPool) -> Router {
    let config = AppConfig {
        database_url: "postgres://example.invalid/test".to_owned(),
        api_bind: "127.0.0.1:0".parse().unwrap(),
        cookie_secure: false,
        ai: AiProviderConfig::Unconfigured,
    };

    build_app(AppState::new(pool, Arc::new(config)))
}

struct Session {
    cookie: String,
    csrf: String,
    today: NaiveDate,
}

fn unique_email(tag: &str) -> String {
    format!("p2-{tag}-{}@example.com", Uuid::now_v7().simple())
}

async fn send(app: &Router, request: Request<Body>) -> Response {
    app.clone()
        .oneshot(request)
        .await
        .expect("request completes")
}

async fn send_json(
    app: &Router,
    method: &str,
    uri: &str,
    session: Option<&Session>,
    payload: Option<Value>,
) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);

    if let Some(session) = session {
        builder = builder
            .header(COOKIE, &session.cookie)
            .header("x-csrf-token", &session.csrf);
    }

    let body = match payload {
        Some(payload) => {
            builder = builder.header("content-type", "application/json");
            Body::from(payload.to_string())
        }
        None => Body::empty(),
    };

    send(app, builder.body(body).expect("valid JSON request")).await
}

async fn json_body(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("response body readable");
    serde_json::from_slice(&bytes).expect("response is JSON")
}

async fn expect_error(response: Response, status: StatusCode, code: &str) -> Value {
    assert_eq!(
        response.status(),
        status,
        "expected status {status}, body follows"
    );
    let body = json_body(response).await;
    assert_eq!(body["error"]["code"], code);
    body
}

fn session_cookie(response: &Response) -> String {
    let set_cookie = response
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .find_map(|value| value.to_str().ok())
        .expect("session Set-Cookie header");

    set_cookie
        .split(';')
        .next()
        .expect("cookie pair before attributes")
        .to_owned()
}

async fn register(app: &Router, tag: &str) -> Session {
    let email = unique_email(tag);
    let response = send_json(
        app,
        "POST",
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": email,
            "password": TEST_PASSWORD,
            "timezone": TEST_TIMEZONE,
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let cookie = session_cookie(&response);
    let body = json_body(response).await;

    Session {
        cookie,
        csrf: body["csrfToken"].as_str().expect("csrf token").to_owned(),
        today: body["currentLearningDate"]
            .as_str()
            .expect("currentLearningDate")
            .parse::<NaiveDate>()
            .expect("currentLearningDate is a date"),
    }
}

async fn create_project(app: &Router, session: &Session, name: &str) -> Value {
    let response = send_json(
        app,
        "POST",
        "/api/v1/projects",
        Some(session),
        Some(json!({ "name": name })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

async fn create_goal(
    app: &Router,
    session: &Session,
    project_id: &str,
    title: &str,
    criterion_type: &str,
    extra: Value,
) -> Value {
    let mut payload = json!({
        "title": title,
        "criterionType": criterion_type,
    });
    if let (Some(target), Some(extra)) = (payload.as_object_mut(), extra.as_object()) {
        for (key, value) in extra {
            target.insert(key.clone(), value.clone());
        }
    }

    let response = send_json(
        app,
        "POST",
        &format!("/api/v1/projects/{project_id}/goals"),
        Some(session),
        Some(payload),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

async fn create_task(
    app: &Router,
    session: &Session,
    project_id: &str,
    title: &str,
    goal_id: Option<&str>,
) -> Value {
    let mut payload = json!({ "title": title });
    if let Some(goal_id) = goal_id {
        payload["goalId"] = json!(goal_id);
    }

    let response = send_json(
        app,
        "POST",
        &format!("/api/v1/projects/{project_id}/tasks"),
        Some(session),
        Some(payload),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

async fn create_plan_item(
    app: &Router,
    session: &Session,
    task_id: &str,
    planned_for: NaiveDate,
) -> Value {
    let response = send_json(
        app,
        "POST",
        "/api/v1/plan-items",
        Some(session),
        Some(json!({
            "taskId": task_id,
            "plannedFor": planned_for.to_string(),
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

async fn project_detail(app: &Router, session: &Session, project_id: &str) -> Value {
    let response = send_json(
        app,
        "GET",
        &format!("/api/v1/projects/{project_id}"),
        Some(session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    json_body(response).await
}

fn find_by_id<'a>(items: &'a [Value], id: &str, field: &str) -> &'a Value {
    items
        .iter()
        .find(|item| item[field].as_str() == Some(id))
        .expect("item with requested id")
}

/// Inserts a past learning day directly so the stats window boundaries can be
/// asserted against dates relative to the account's current learning date.
async fn insert_archive_record(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    date: NaiveDate,
    total_minutes: i32,
) {
    let now = Utc::now();
    let archive_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO daily_archives (id, user_id, archive_date, created_at) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(archive_id)
    .bind(user_id)
    .bind(date)
    .bind(now)
    .execute(pool)
    .await
    .expect("insert daily archive");

    let record_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO record_sessions \
         (id, user_id, archive_id, total_minutes, occurred_at, created_via, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, 'manual', $5, $5)",
    )
    .bind(record_id)
    .bind(user_id)
    .bind(archive_id)
    .bind(total_minutes)
    .bind(now)
    .execute(pool)
    .await
    .expect("insert record session");

    sqlx::query(
        "INSERT INTO record_entries \
         (id, session_id, project_id, content, minutes, ai_excluded, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, false, $6, $6)",
    )
    .bind(Uuid::now_v7())
    .bind(record_id)
    .bind(project_id)
    .bind(format!("seeded session on {date}"))
    .bind(total_minutes)
    .bind(now)
    .execute(pool)
    .await
    .expect("insert record entry");
}

#[tokio::test]
async fn projects_planning_and_goal_progress_flow() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "planning").await;
    let today = session.today;
    let tomorrow = today + Duration::days(1);

    let project = create_project(&app, &session, "Alpha").await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    assert_eq!(project["status"], "active");
    assert_eq!(project["aiExcluded"], false);

    let response = send_json(&app, "GET", "/api/v1/projects", Some(&session), None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    assert_eq!(body["items"][0]["id"], project["id"]);

    let project_uri = format!("/api/v1/projects/{project_id}");
    let response = send_json(
        &app,
        "PATCH",
        &project_uri,
        Some(&session),
        Some(json!({ "status": "paused", "aiExcluded": true })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["status"], "paused");
    assert_eq!(body["aiExcluded"], true);

    let response = send_json(
        &app,
        "PATCH",
        &project_uri,
        Some(&session),
        Some(json!({ "status": "deleted" })),
    )
    .await;
    let body = expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    assert_eq!(body["error"]["details"][0]["field"], "status");

    let task_goal = create_goal(
        &app,
        &session,
        &project_id,
        "Checklist goal",
        "checklist",
        json!({}),
    )
    .await;
    let task_goal_id = task_goal["id"].as_str().unwrap().to_owned();
    assert_eq!(task_goal["progress"]["percent"], 0);
    assert_eq!(task_goal["progress"]["done"], 0);
    assert_eq!(task_goal["progress"]["total"], 0);
    assert_eq!(task_goal["progress"]["achieved"], false);

    let quantity_goal = create_goal(
        &app,
        &session,
        &project_id,
        "Quantity goal",
        "quantity",
        json!({ "targetValue": 100.0, "currentValue": 40.0, "unit": "pages" }),
    )
    .await;
    assert_eq!(quantity_goal["progress"]["percent"], 40);
    assert!(quantity_goal["progress"]["done"].is_null());
    assert!(quantity_goal["progress"]["total"].is_null());

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/goals"),
        Some(&session),
        Some(json!({ "title": "Missing target", "criterionType": "quantity" })),
    )
    .await;
    let body = expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    assert_eq!(body["error"]["details"][0]["field"], "targetValue");

    let task_one = create_task(&app, &session, &project_id, "Task one", Some(&task_goal_id)).await;
    let task_two = create_task(&app, &session, &project_id, "Task two", Some(&task_goal_id)).await;
    let task_three = create_task(&app, &session, &project_id, "Task three", None).await;
    let task_one_id = task_one["id"].as_str().unwrap().to_owned();
    let task_two_id = task_two["id"].as_str().unwrap().to_owned();
    let task_three_id = task_three["id"].as_str().unwrap().to_owned();
    assert!(task_one["completedAt"].is_null());

    // Same task cannot have two active plan items.
    let plan_one = create_plan_item(&app, &session, &task_one_id, today).await;
    let plan_one_id = plan_one["id"].as_str().unwrap().to_owned();
    let plan_two = create_plan_item(&app, &session, &task_two_id, today).await;
    let plan_three = create_plan_item(&app, &session, &task_three_id, today).await;
    let plan_three_id = plan_three["id"].as_str().unwrap().to_owned();
    assert_eq!(plan_one["plannedFor"], today.to_string());
    assert_eq!(plan_one["status"], "planned");
    assert_eq!(plan_one["task"]["id"], task_one_id);
    assert_eq!(plan_one["project"]["name"], "Alpha");

    let response = send_json(
        &app,
        "POST",
        "/api/v1/plan-items",
        Some(&session),
        Some(json!({ "taskId": task_one_id, "plannedFor": today.to_string() })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "task_already_planned").await;

    // Completing a plan item is the only way a task becomes completed; it also
    // moves checklist goal progress.
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_one_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let completed = json_body(response).await;
    assert_eq!(completed["status"], "done");
    assert!(completed["completedAt"].is_string());
    assert!(completed["task"]["completedAt"].is_string());

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_one_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "plan_item_not_editable").await;

    let response = send_json(
        &app,
        "POST",
        "/api/v1/plan-items",
        Some(&session),
        Some(json!({ "taskId": task_one_id, "plannedFor": today.to_string() })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "task_completed").await;

    let detail = project_detail(&app, &session, &project_id).await;
    let goals = detail["goals"].as_array().unwrap();
    let updated_goal = find_by_id(goals, &task_goal_id, "id");
    assert_eq!(updated_goal["progress"]["percent"], 50);
    assert_eq!(updated_goal["progress"]["done"], 1);
    assert_eq!(updated_goal["progress"]["total"], 2);
    assert_eq!(
        find_by_id(goals, quantity_goal["id"].as_str().unwrap(), "id")["progress"]["percent"],
        40
    );
    assert!(
        find_by_id(detail["tasks"].as_array().unwrap(), &task_one_id, "id")["completedAt"]
            .is_string()
    );

    // Move a plan item to tomorrow, cancel it, and verify the partial unique
    // index allows the task to be planned again after cancellation.
    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/plan-items/{plan_three_id}"),
        Some(&session),
        Some(json!({ "plannedFor": tomorrow.to_string() })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        json_body(response).await["plannedFor"],
        tomorrow.to_string()
    );

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/plan-items/{plan_three_id}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let replanned = create_plan_item(&app, &session, &task_three_id, tomorrow).await;
    let replanned_id = replanned["id"].as_str().unwrap().to_owned();
    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/plan-items/{replanned_id}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", today),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let plan = json_body(response).await;
    let items = plan["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(find_by_id(items, &plan_one_id, "id")["status"], "done");
    assert_eq!(
        find_by_id(items, plan_two["id"].as_str().unwrap(), "id")["status"],
        "planned"
    );

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", tomorrow),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        json_body(response).await["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let response = send_json(&app, "GET", "/api/v1/stats/overview", Some(&session), None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let stats = json_body(response).await;
    assert_eq!(stats["week"]["planCompletion"]["done"], 1);
    assert_eq!(stats["week"]["planCompletion"]["planned"], 2);
    assert_eq!(stats["week"]["planCompletion"]["percent"], 50);
}

#[tokio::test]
async fn records_archives_revisions_and_stats_stay_consistent() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool.clone());
    let session = register(&app, "records").await;
    let today = session.today;

    let alpha = create_project(&app, &session, "Alpha").await;
    let beta = create_project(&app, &session, "Beta").await;
    let alpha_id = alpha["id"].as_str().unwrap().to_owned();
    let beta_id = beta["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        "/api/v1/records",
        Some(&session),
        Some(json!({
            "totalMinutes": 90,
            "entries": [
                { "projectId": alpha_id, "content": "Algebra", "minutes": 50 },
                { "projectId": beta_id, "content": "Reading", "minutes": 30 },
            ],
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let record = json_body(response).await;
    let record_id = record["id"].as_str().unwrap().to_owned();
    assert_eq!(record["learnedOn"], today.to_string());
    assert_eq!(record["totalMinutes"], 90);
    assert_eq!(record["createdVia"], "manual");
    assert_eq!(record["entries"].as_array().unwrap().len(), 2);

    // Validation: one entry per project, summed minutes cannot exceed total.
    let response = send_json(
        &app,
        "POST",
        "/api/v1/records",
        Some(&session),
        Some(json!({
            "totalMinutes": 60,
            "entries": [
                { "projectId": alpha_id, "content": "A", "minutes": 20 },
                { "projectId": alpha_id, "content": "B", "minutes": 20 },
            ],
        })),
    )
    .await;
    let body = expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    assert_eq!(body["error"]["details"][0]["field"], "entries[1].projectId");

    let response = send_json(
        &app,
        "POST",
        "/api/v1/records",
        Some(&session),
        Some(json!({
            "totalMinutes": 50,
            "entries": [
                { "projectId": alpha_id, "content": "A", "minutes": 30 },
                { "projectId": beta_id, "content": "B", "minutes": 30 },
            ],
        })),
    )
    .await;
    let body = expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    assert_eq!(body["error"]["details"][0]["field"], "entries");

    let response = send_json(
        &app,
        "POST",
        "/api/v1/records",
        Some(&session),
        Some(json!({ "totalMinutes": 30, "entries": [] })),
    )
    .await;
    let body = expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    assert_eq!(body["error"]["details"][0]["field"], "entries");

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/archives/{today}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let archive = json_body(response).await;
    assert_eq!(archive["date"], today.to_string());
    assert_eq!(archive["totalMinutes"], 90);
    let sections = archive["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0]["project"]["name"], "Alpha");
    assert_eq!(sections[0]["totalMinutes"], 50);
    assert_eq!(sections[1]["project"]["name"], "Beta");
    assert_eq!(sections[1]["totalMinutes"], 30);

    // Edit replaces the entries of this record and records a new revision; the
    // archive must show only the new values, without double counting.
    let response = send_json(
        &app,
        "PUT",
        &format!("/api/v1/records/{record_id}"),
        Some(&session),
        Some(json!({
            "totalMinutes": 100,
            "entries": [
                { "projectId": alpha_id, "content": "Algebra (edited)", "minutes": 60 },
                { "projectId": beta_id, "content": "Reading (edited)", "minutes": 35 },
            ],
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let edited = json_body(response).await;
    assert_eq!(edited["totalMinutes"], 100);
    assert_eq!(edited["entries"].as_array().unwrap().len(), 2);

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/archives/{today}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let archive = json_body(response).await;
    assert_eq!(archive["totalMinutes"], 100);
    let sections = archive["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0]["totalMinutes"], 60);
    assert_eq!(sections[1]["totalMinutes"], 35);
    assert_eq!(sections[0]["entries"].as_array().unwrap().len(), 1);
    assert_eq!(sections[0]["entries"][0]["content"], "Algebra (edited)");
    assert_eq!(sections[1]["entries"][0]["content"], "Reading (edited)");

    let record_uuid = record_id.parse::<Uuid>().unwrap();
    let revisions: Vec<(i32, String, String)> = sqlx::query_as(
        "SELECT revision_no, operation, snapshot->>'totalMinutes' \
         FROM record_revisions WHERE record_session_id = $1 ORDER BY revision_no",
    )
    .bind(record_uuid)
    .fetch_all(&pool)
    .await
    .expect("read revisions");
    assert_eq!(revisions.len(), 2);
    assert_eq!(revisions[0], (1, "created".to_owned(), "90".to_owned()));
    assert_eq!(revisions[1], (2, "edited".to_owned(), "100".to_owned()));

    let response = send_json(&app, "GET", "/api/v1/stats/overview", Some(&session), None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let stats = json_body(response).await;
    assert_eq!(stats["week"]["totalMinutes"], 100);
    assert_eq!(stats["last30Days"]["totalMinutes"], 100);
    assert_eq!(stats["activeDays7"], 1);
    let by_project = stats["last30Days"]["byProject"].as_array().unwrap();
    assert_eq!(by_project.len(), 2);
    assert_eq!(by_project[0]["projectId"], alpha_id);
    assert_eq!(by_project[0]["minutes"], 60);
    assert_eq!(by_project[1]["projectId"], beta_id);
    assert_eq!(by_project[1]["minutes"], 35);
    assert_eq!(stats["week"]["planCompletion"]["planned"], 0);
    assert!(stats["week"]["planCompletion"]["percent"].is_null());

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{alpha_id}/stats"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let project_stats = json_body(response).await;
    assert_eq!(project_stats["projectId"], alpha_id);
    assert_eq!(project_stats["week"]["totalMinutes"], 60);
    assert_eq!(project_stats["last30Days"]["totalMinutes"], 60);
    assert_eq!(project_stats["activeDays7"], 1);
}

#[tokio::test]
async fn stats_windows_and_active_days_match_the_learning_date() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool.clone());
    let session = register(&app, "windows").await;
    let today = session.today;
    let project = create_project(&app, &session, "Window Project").await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let response = send_json(&app, "GET", "/api/v1/auth/me", Some(&session), None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let me = json_body(response).await;
    let user_id = me["user"]["id"].as_str().unwrap().parse::<Uuid>().unwrap();
    let project_uuid = project_id.parse::<Uuid>().unwrap();

    let seeds = [(0_i64, 10_i32), (-6, 20), (-7, 40), (-29, 80), (-30, 160)];
    for (offset, minutes) in seeds {
        insert_archive_record(
            &pool,
            user_id,
            project_uuid,
            today + Duration::days(offset),
            minutes,
        )
        .await;
    }

    let week_start = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let expected_week: i64 = seeds
        .iter()
        .filter(|(offset, _)| today + Duration::days(*offset) >= week_start)
        .map(|(_, minutes)| i64::from(*minutes))
        .sum();
    let expected_last30: i64 = 10 + 20 + 40 + 80;

    let response = send_json(&app, "GET", "/api/v1/stats/overview", Some(&session), None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let stats = json_body(response).await;
    assert_eq!(stats["week"]["from"], week_start.to_string());
    assert_eq!(stats["week"]["to"], today.to_string());
    assert_eq!(stats["week"]["totalMinutes"], expected_week);
    assert_eq!(
        stats["last30Days"]["from"],
        (today - Duration::days(29)).to_string()
    );
    assert_eq!(stats["last30Days"]["to"], today.to_string());
    assert_eq!(stats["last30Days"]["totalMinutes"], expected_last30);
    assert_eq!(stats["activeDays7"], 2);
    assert_eq!(
        stats["last30Days"]["byProject"][0]["minutes"],
        expected_last30
    );

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{project_id}/stats"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let project_stats = json_body(response).await;
    assert_eq!(project_stats["week"]["totalMinutes"], expected_week);
    assert_eq!(project_stats["last30Days"]["totalMinutes"], expected_last30);
    assert_eq!(project_stats["activeDays7"], 2);
}

#[tokio::test]
async fn other_accounts_resources_are_not_found_and_not_modified() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let owner = register(&app, "isolation-a").await;
    let other = register(&app, "isolation-b").await;
    let today = owner.today;

    let project = create_project(&app, &owner, "Owner Project").await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    let task = create_task(&app, &owner, &project_id, "Owner Task", None).await;
    let task_id = task["id"].as_str().unwrap().to_owned();
    let plan_item = create_plan_item(&app, &owner, &task_id, today).await;
    let plan_item_id = plan_item["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        "/api/v1/records",
        Some(&owner),
        Some(json!({
            "totalMinutes": 30,
            "entries": [
                { "projectId": project_id, "content": "Owner content", "minutes": 30 },
            ],
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let record_id = json_body(response).await["id"].as_str().unwrap().to_owned();

    // Direct reads and mutations against another account's IDs must look
    // exactly like nonexistent resources (404).
    let get_project = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{project_id}"),
        Some(&other),
        None,
    )
    .await;
    expect_error(get_project, StatusCode::NOT_FOUND, "not_found").await;

    let patch_project = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/projects/{project_id}"),
        Some(&other),
        Some(json!({ "name": "Hijacked" })),
    )
    .await;
    expect_error(patch_project, StatusCode::NOT_FOUND, "not_found").await;

    let create_goal = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/goals"),
        Some(&other),
        Some(json!({ "title": "Hijacked goal", "criterionType": "checklist" })),
    )
    .await;
    expect_error(create_goal, StatusCode::NOT_FOUND, "not_found").await;

    let create_task = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/tasks"),
        Some(&other),
        Some(json!({ "title": "Hijacked task" })),
    )
    .await;
    expect_error(create_task, StatusCode::NOT_FOUND, "not_found").await;

    let plan_for_owner_task = send_json(
        &app,
        "POST",
        "/api/v1/plan-items",
        Some(&other),
        Some(json!({ "taskId": task_id, "plannedFor": today.to_string() })),
    )
    .await;
    expect_error(plan_for_owner_task, StatusCode::NOT_FOUND, "not_found").await;

    let update_plan_item = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/plan-items/{plan_item_id}"),
        Some(&other),
        Some(json!({ "plannedFor": today.to_string() })),
    )
    .await;
    expect_error(update_plan_item, StatusCode::NOT_FOUND, "not_found").await;

    let delete_plan_item = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/plan-items/{plan_item_id}"),
        Some(&other),
        None,
    )
    .await;
    expect_error(delete_plan_item, StatusCode::NOT_FOUND, "not_found").await;

    let complete_plan_item = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_item_id}/complete"),
        Some(&other),
        None,
    )
    .await;
    expect_error(complete_plan_item, StatusCode::NOT_FOUND, "not_found").await;

    let read_record = send_json(
        &app,
        "GET",
        &format!("/api/v1/records/{record_id}"),
        Some(&other),
        None,
    )
    .await;
    expect_error(read_record, StatusCode::NOT_FOUND, "not_found").await;

    let update_record = send_json(
        &app,
        "PUT",
        &format!("/api/v1/records/{record_id}"),
        Some(&other),
        Some(json!({
            "totalMinutes": 1,
            "entries": [
                { "projectId": project_id, "content": "Hijacked", "minutes": 1 },
            ],
        })),
    )
    .await;
    expect_error(update_record, StatusCode::NOT_FOUND, "not_found").await;

    let record_for_owner_project = send_json(
        &app,
        "POST",
        "/api/v1/records",
        Some(&other),
        Some(json!({
            "totalMinutes": 10,
            "entries": [
                { "projectId": project_id, "content": "Hijacked", "minutes": 10 },
            ],
        })),
    )
    .await;
    expect_error(record_for_owner_project, StatusCode::NOT_FOUND, "not_found").await;

    let owner_project_stats = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{project_id}/stats"),
        Some(&other),
        None,
    )
    .await;
    expect_error(owner_project_stats, StatusCode::NOT_FOUND, "not_found").await;

    let owner_plan = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?projectId={project_id}"),
        Some(&other),
        None,
    )
    .await;
    expect_error(owner_plan, StatusCode::NOT_FOUND, "not_found").await;

    let list = send_json(&app, "GET", "/api/v1/projects", Some(&other), None).await;
    assert_eq!(list.status(), StatusCode::OK);
    assert!(
        json_body(list).await["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let other_archive = send_json(
        &app,
        "GET",
        &format!("/api/v1/archives/{today}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(other_archive.status(), StatusCode::OK);
    let other_archive = json_body(other_archive).await;
    assert_eq!(other_archive["totalMinutes"], 0);
    assert!(other_archive["sections"].as_array().unwrap().is_empty());

    // Owner's resources are unchanged.
    let owner_project = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{project_id}"),
        Some(&owner),
        None,
    )
    .await;
    assert_eq!(owner_project.status(), StatusCode::OK);
    let owner_project = json_body(owner_project).await;
    assert_eq!(owner_project["project"]["name"], "Owner Project");
    assert_eq!(owner_project["goals"].as_array().unwrap().len(), 0);

    let owner_plan = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={today}"),
        Some(&owner),
        None,
    )
    .await;
    assert_eq!(owner_plan.status(), StatusCode::OK);
    let owner_plan = json_body(owner_plan).await;
    assert_eq!(owner_plan["items"].as_array().unwrap().len(), 1);
    assert_eq!(owner_plan["items"][0]["status"], "planned");

    let owner_record = send_json(
        &app,
        "GET",
        &format!("/api/v1/records/{record_id}"),
        Some(&owner),
        None,
    )
    .await;
    assert_eq!(owner_record.status(), StatusCode::OK);
    let owner_record = json_body(owner_record).await;
    assert_eq!(owner_record["totalMinutes"], 30);
}
