use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::{Request, StatusCode};
use axum::response::Response;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use chrono::{Duration, NaiveDate};
use learna_api::app::{AppState, build_app};
use learna_api::config::{AiProviderConfig, AppConfig};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_PASSWORD: &str = "correct horse battery staple";
const TEST_TIMEZONE: &str = "Asia/Shanghai";

/// V0.2 integration tests use the real API and PostgreSQL. Without
/// TEST_DATABASE_URL the tests are skipped.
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

fn test_app_with_mock_ai(pool: PgPool) -> Router {
    let config = AppConfig {
        database_url: "postgres://example.invalid/test".to_owned(),
        api_bind: "127.0.0.1:0".parse().unwrap(),
        cookie_secure: false,
        ai: AiProviderConfig::Mock,
    };

    build_app(AppState::new(pool, Arc::new(config)))
}

struct Session {
    cookie: String,
    csrf: String,
    today: NaiveDate,
}

fn unique_email(tag: &str) -> String {
    format!("v02-{tag}-{}@example.com", Uuid::now_v7().simple())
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

async fn expect_status(response: Response, status: StatusCode) -> Value {
    assert_eq!(response.status(), status, "unexpected response status");
    json_body(response).await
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
    let response = send_json(
        app,
        "POST",
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": unique_email(tag),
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

fn find_by_id<'a>(items: &'a Value, id: &str) -> &'a Value {
    items
        .as_array()
        .expect("array")
        .iter()
        .find(|item| item["id"] == id)
        .unwrap_or_else(|| panic!("item {id} not found in {items}"))
}

async fn create_project(app: &Router, session: &Session, payload: Value) -> Value {
    let response = send_json(
        app,
        "POST",
        "/api/v1/projects",
        Some(session),
        Some(payload),
    )
    .await;
    expect_status(response, StatusCode::CREATED).await
}

async fn create_goal(app: &Router, session: &Session, project_id: &str, payload: Value) -> Value {
    let response = send_json(
        app,
        "POST",
        &format!("/api/v1/projects/{project_id}/goals"),
        Some(session),
        Some(payload),
    )
    .await;
    expect_status(response, StatusCode::CREATED).await
}

async fn create_task(app: &Router, session: &Session, project_id: &str, payload: Value) -> Value {
    let response = send_json(
        app,
        "POST",
        &format!("/api/v1/projects/{project_id}/tasks"),
        Some(session),
        Some(payload),
    )
    .await;
    expect_status(response, StatusCode::CREATED).await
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
    expect_status(response, StatusCode::CREATED).await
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
    expect_status(response, StatusCode::OK).await
}

#[tokio::test]
async fn v02_goal_criteria_progress_completion_and_priority() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "goals").await;
    let pid = Uuid::now_v7();

    let project = create_project(
        &app,
        &session,
        json!({
            "name": format!("V02 goals {pid}"),
            "priority": 2,
        }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    assert_eq!(project["effectivePriority"], 2);

    // Child projects inherit priority from their parent.
    let child = create_project(
        &app,
        &session,
        json!({
            "name": "Child project",
            "parentProjectId": project_id,
            "isRequired": false,
        }),
    )
    .await;
    let child_id = child["id"].as_str().unwrap().to_owned();
    assert_eq!(child["effectivePriority"], 2);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/stages"),
        Some(&session),
        Some(json!({ "name": "Stage 1" })),
    )
    .await;
    let stage = expect_status(response, StatusCode::CREATED).await;
    let stage_id = stage["id"].as_str().unwrap().to_owned();
    assert_eq!(stage["effectivePriority"], 2);

    let checklist_goal = create_goal(
        &app,
        &session,
        &project_id,
        json!({
            "title": "Checklist goal",
            "criterionType": "checklist",
            "stageId": stage_id,
            "checklistItems": [
                { "title": "Step 1" },
                { "title": "Step 2" }
            ],
        }),
    )
    .await;
    let checklist_goal_id = checklist_goal["id"].as_str().unwrap().to_owned();
    assert_eq!(checklist_goal["effectivePriority"], 2);
    assert_eq!(checklist_goal["progress"]["percent"], 0);
    assert_eq!(checklist_goal["progress"]["total"], 2);
    assert_eq!(checklist_goal["progress"]["done"], 0);
    assert_eq!(checklist_goal["progress"]["achieved"], false);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{checklist_goal_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "goal_not_achieved").await;

    // A task under the goal counts toward its checklist progress.
    let task = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Checklist task", "goalId": checklist_goal_id }),
    )
    .await;
    let task_id = task["id"].as_str().unwrap().to_owned();
    assert_eq!(task["effectivePriority"], 2);

    let plan_item = create_plan_item(&app, &session, &task_id, session.today).await;
    let plan_item_id = plan_item["id"].as_str().unwrap().to_owned();
    assert_eq!(plan_item["overdue"], false);
    assert_eq!(plan_item["dependenciesMet"], true);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_item_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    let completed_item = expect_status(response, StatusCode::OK).await;
    assert_eq!(completed_item["status"], "done");
    assert!(completed_item["task"]["completedAt"].is_string());

    let detail = project_detail(&app, &session, &project_id).await;
    let goal = find_by_id(&detail["goals"], &checklist_goal_id);
    assert_eq!(goal["progress"]["percent"], 33);
    assert_eq!(goal["progress"]["done"], 1);
    assert_eq!(goal["progress"]["total"], 3);
    assert_eq!(goal["progress"]["achieved"], false);

    let first_item = goal["checklistItems"][0]["id"].as_str().unwrap().to_owned();
    let second_item = goal["checklistItems"][1]["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/checklist-items/{first_item}"),
        Some(&session),
        Some(json!({ "done": true })),
    )
    .await;
    let goal = expect_status(response, StatusCode::OK).await;
    assert_eq!(goal["progress"]["percent"], 67);
    assert_eq!(goal["progress"]["done"], 2);

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/checklist-items/{second_item}"),
        Some(&session),
        Some(json!({ "done": true })),
    )
    .await;
    let goal = expect_status(response, StatusCode::OK).await;
    assert_eq!(goal["progress"]["percent"], 100);
    assert_eq!(goal["progress"]["achieved"], true);
    assert_eq!(goal["progress"]["pendingConfirmation"], true);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{checklist_goal_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    let completed_goal = expect_status(response, StatusCode::OK).await;
    assert!(completed_goal["goal"]["completedAt"].is_string());
    assert_eq!(
        completed_goal["goal"]["progress"]["pendingConfirmation"],
        false
    );
    assert!(completed_goal["goal"]["completionSnapshot"].is_object());

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/goals/{checklist_goal_id}"),
        Some(&session),
        Some(json!({ "title": "Cannot edit" })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "goal_completed").await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{checklist_goal_id}/reopen"),
        Some(&session),
        None,
    )
    .await;
    let reopened = expect_status(response, StatusCode::OK).await;
    assert!(reopened["goal"]["completedAt"].is_null());
    assert!(reopened["goal"]["progress"]["pendingConfirmation"].is_boolean());

    // Re-complete so the project roll-up can reach 100%.
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{checklist_goal_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    let quantity = create_goal(
        &app,
        &session,
        &project_id,
        json!({
            "title": "Read 100 pages",
            "criterionType": "quantity",
            "targetValue": 100,
            "currentValue": 40,
            "unit": "pages",
        }),
    )
    .await;
    let quantity_id = quantity["id"].as_str().unwrap().to_owned();
    assert_eq!(quantity["progress"]["percent"], 40);
    assert_eq!(quantity["progress"]["achieved"], false);

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/goals/{quantity_id}"),
        Some(&session),
        Some(json!({ "currentValue": 100 })),
    )
    .await;
    let quantity = expect_status(response, StatusCode::OK).await;
    assert_eq!(quantity["progress"]["percent"], 100);
    assert_eq!(quantity["progress"]["achieved"], true);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{quantity_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    let exam = create_goal(
        &app,
        &session,
        &project_id,
        json!({ "title": "Pass the exam", "criterionType": "exam" }),
    )
    .await;
    let exam_id = exam["id"].as_str().unwrap().to_owned();
    assert!(exam["progress"]["percent"].is_null());
    assert_eq!(exam["progress"]["computableCount"], 0);
    assert_eq!(exam["progress"]["totalCount"], 1);

    let yesterday = session.today - Duration::days(1);
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{exam_id}/exam-attempts"),
        Some(&session),
        Some(json!({
            "title": "Mock exam",
            "passed": false,
            "takenOn": yesterday.to_string(),
        })),
    )
    .await;
    let exam = expect_status(response, StatusCode::CREATED).await;
    assert_eq!(exam["progress"]["percent"], 0);
    assert_eq!(exam["progress"]["achieved"], false);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{exam_id}/exam-attempts"),
        Some(&session),
        Some(json!({
            "title": "Final exam",
            "passed": true,
            "takenOn": session.today.to_string(),
            "scorePercent": 88.5,
        })),
    )
    .await;
    let exam = expect_status(response, StatusCode::CREATED).await;
    assert_eq!(exam["progress"]["percent"], 100);
    assert_eq!(exam["progress"]["achieved"], true);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{exam_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    let artifact = create_goal(
        &app,
        &session,
        &project_id,
        json!({
            "title": "Ship an artifact",
            "criterionType": "artifact",
            "checklistItems": [{ "title": "Publish report" }],
        }),
    )
    .await;
    let artifact_id = artifact["id"].as_str().unwrap().to_owned();
    let artifact_item = artifact["checklistItems"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(artifact["progress"]["percent"], 0);

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/checklist-items/{artifact_item}"),
        Some(&session),
        Some(json!({ "done": true })),
    )
    .await;
    let artifact = expect_status(response, StatusCode::OK).await;
    assert_eq!(artifact["progress"]["percent"], 100);
    assert_eq!(artifact["progress"]["achieved"], true);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{artifact_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    let mastery = create_goal(
        &app,
        &session,
        &project_id,
        json!({ "title": "Mastery goal", "criterionType": "mastery" }),
    )
    .await;
    let mastery_id = mastery["id"].as_str().unwrap().to_owned();
    assert!(mastery["progress"]["percent"].is_null());
    assert_eq!(mastery["progress"]["totalCount"], 1);

    // V0.4: a mastery goal without knowledge points or evidence has unknown
    // progress and cannot be completed until every required point is achieved.
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/goals/{mastery_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "goal_not_achieved").await;

    let detail = project_detail(&app, &session, &project_id).await;
    assert_eq!(detail["subprojects"].as_array().unwrap().len(), 1);
    assert_eq!(detail["subprojects"][0]["id"], child_id);
    let stage = find_by_id(&detail["stages"], &stage_id);
    assert_eq!(stage["progress"]["percent"], 100);
    assert_eq!(detail["projectProgress"]["percent"], 100);
    // The unfinished mastery goal counts as a required item but stays unknown,
    // so it increases totalCount without lowering the computable average.
    assert_eq!(detail["projectProgress"]["computableCount"], 4);
    assert_eq!(detail["projectProgress"]["totalCount"], 5);
}

#[tokio::test]
async fn v02_planning_capacity_dependencies_overdue_focus_and_split() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "planning").await;
    let project_id_tag = Uuid::now_v7();

    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V02 planning {project_id_tag}") }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let task_a = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Task A", "estimatedMinutes": 40, "bufferMinutes": 5 }),
    )
    .await;
    let task_a_id = task_a["id"].as_str().unwrap().to_owned();

    let task_b = create_task(
        &app,
        &session,
        &project_id,
        json!({
            "title": "Task B",
            "estimatedMinutes": 30,
            "bufferMinutes": 10,
            "dependsOnTaskIds": [task_a_id],
        }),
    )
    .await;
    let task_b_id = task_b["id"].as_str().unwrap().to_owned();

    let task_focus = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Focus task", "estimatedMinutes": 30 }),
    )
    .await;
    let task_focus_id = task_focus["id"].as_str().unwrap().to_owned();

    let task_split = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Split source", "estimatedMinutes": 60 }),
    )
    .await;
    let task_split_id = task_split["id"].as_str().unwrap().to_owned();

    let task_dependent = create_task(
        &app,
        &session,
        &project_id,
        json!({
            "title": "Dependent task",
            "dependsOnTaskIds": [task_split_id],
        }),
    )
    .await;
    let task_dependent_id = task_dependent["id"].as_str().unwrap().to_owned();

    let task_default_focus = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Default note task" }),
    )
    .await;
    let task_default_focus_id = task_default_focus["id"].as_str().unwrap().to_owned();

    // Availability is opt-in; capacity is not judged until configured.
    let response = send_json(
        &app,
        "GET",
        "/api/v1/account/availability",
        Some(&session),
        None,
    )
    .await;
    let availability = expect_status(response, StatusCode::OK).await;
    assert_eq!(availability["configured"], false);
    assert_eq!(availability["days"].as_array().unwrap().len(), 7);

    let response = send_json(
        &app,
        "PUT",
        "/api/v1/account/availability",
        Some(&session),
        Some(json!({
            "days": (0..7).map(|weekday| json!({ "weekday": weekday, "minutes": 60 })).collect::<Vec<_>>(),
        })),
    )
    .await;
    let availability = expect_status(response, StatusCode::OK).await;
    assert_eq!(availability["configured"], true);
    assert_eq!(availability["days"].as_array().unwrap().len(), 7);

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", session.today),
        Some(&session),
        None,
    )
    .await;
    let plan = expect_status(response, StatusCode::OK).await;
    assert_eq!(plan["capacity"]["configured"], true);
    assert_eq!(plan["capacity"]["availableMinutes"], 60);
    assert_eq!(plan["capacity"]["plannedMinutes"], 0);
    assert_eq!(plan["capacity"]["overloaded"], false);

    let plan_a = create_plan_item(&app, &session, &task_a_id, session.today).await;
    let plan_a_id = plan_a["id"].as_str().unwrap().to_owned();
    let plan_b = create_plan_item(&app, &session, &task_b_id, session.today).await;
    let plan_b_id = plan_b["id"].as_str().unwrap().to_owned();
    assert_eq!(plan_b["dependenciesMet"], false);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_b_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_error(
        response,
        StatusCode::CONFLICT,
        "task_dependencies_incomplete",
    )
    .await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_a_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", session.today),
        Some(&session),
        None,
    )
    .await;
    let plan = expect_status(response, StatusCode::OK).await;
    assert_eq!(plan["capacity"]["plannedMinutes"], 85);
    assert_eq!(plan["capacity"]["remainingMinutes"], -25);
    assert_eq!(plan["capacity"]["overloaded"], true);
    let plan_b_now = find_by_id(&plan["items"], &plan_b_id);
    assert_eq!(plan_b_now["dependenciesMet"], true);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_b_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    // Overdue: planned for an earlier date, still planned.
    let task_overdue = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Overdue task", "estimatedMinutes": 10 }),
    )
    .await;
    let task_overdue_id = task_overdue["id"].as_str().unwrap().to_owned();
    let yesterday = session.today - Duration::days(1);
    let overdue_item = create_plan_item(&app, &session, &task_overdue_id, yesterday).await;
    let overdue_item_id = overdue_item["id"].as_str().unwrap().to_owned();
    assert_eq!(overdue_item["overdue"], true);

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", session.today),
        Some(&session),
        None,
    )
    .await;
    let plan = expect_status(response, StatusCode::OK).await;
    assert_eq!(plan["overdueItems"].as_array().unwrap().len(), 1);
    assert_eq!(plan["overdueItems"][0]["id"], overdue_item_id);
    assert!(
        plan["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["id"] != overdue_item_id)
    );

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/plan-items/{overdue_item_id}"),
        Some(&session),
        Some(json!({ "plannedFor": session.today.to_string() })),
    )
    .await;
    let rescheduled = expect_status(response, StatusCode::OK).await;
    assert_eq!(rescheduled["overdue"], false);

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/plan-items/{overdue_item_id}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", session.today),
        Some(&session),
        None,
    )
    .await;
    let plan = expect_status(response, StatusCode::OK).await;
    assert!(plan["overdueItems"].as_array().unwrap().is_empty());
    assert!(
        plan["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["task"]["id"] != task_overdue_id)
    );
    assert_eq!(plan["capacity"]["plannedMinutes"], 85);

    // Focus session: runtime completion creates a record in the same transaction.
    let response = send_json(
        &app,
        "POST",
        "/api/v1/focus-sessions",
        Some(&session),
        Some(json!({ "taskId": task_focus_id, "mode": "pomodoro" })),
    )
    .await;
    let focus = expect_status(response, StatusCode::CREATED).await;
    let focus_id = focus["id"].as_str().unwrap().to_owned();
    assert_eq!(focus["status"], "running");
    assert_eq!(focus["mode"], "pomodoro");

    let response = send_json(
        &app,
        "POST",
        "/api/v1/focus-sessions",
        Some(&session),
        Some(json!({ "taskId": task_focus_id })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "focus_session_running").await;

    let response = send_json(
        &app,
        "GET",
        "/api/v1/focus-sessions/current",
        Some(&session),
        None,
    )
    .await;
    let current = expect_status(response, StatusCode::OK).await;
    assert_eq!(current["session"]["id"], focus_id);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_id}/complete"),
        Some(&session),
        Some(json!({ "minutes": 25, "note": "Focused work" })),
    )
    .await;
    let completed = expect_status(response, StatusCode::OK).await;
    assert_eq!(completed["session"]["status"], "completed");
    assert_eq!(completed["session"]["minutes"], 25);
    assert_eq!(completed["record"]["totalMinutes"], 25);
    assert_eq!(completed["record"]["entries"][0]["projectId"], project_id);
    assert_eq!(completed["record"]["entries"][0]["content"], "Focused work");
    assert_eq!(completed["record"]["entries"][0]["minutes"], 25);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_id}/complete"),
        Some(&session),
        Some(json!({})),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "focus_session_not_running").await;

    let detail = project_detail(&app, &session, &project_id).await;
    let focus_task_now = find_by_id(&detail["tasks"], &task_focus_id);
    assert_eq!(focus_task_now["actualMinutes"], 25);

    let response = send_json(
        &app,
        "POST",
        "/api/v1/focus-sessions",
        Some(&session),
        Some(json!({ "taskId": task_default_focus_id })),
    )
    .await;
    let default_focus = expect_status(response, StatusCode::CREATED).await;
    let default_focus_id = default_focus["id"].as_str().unwrap().to_owned();
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{default_focus_id}/complete"),
        Some(&session),
        Some(json!({})),
    )
    .await;
    let completed = expect_status(response, StatusCode::OK).await;
    assert_eq!(
        completed["record"]["entries"][0]["content"],
        "专注学习：Default note task"
    );
    assert!(completed["record"]["totalMinutes"].as_i64().unwrap() >= 1);

    // A cancelled focus session leaves no record and allows splitting.
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/tasks"),
        Some(&session),
        Some(json!({ "title": "Planned for split", "estimatedMinutes": 15 })),
    )
    .await;
    expect_status(response, StatusCode::CREATED).await;
    let split_plan = create_plan_item(&app, &session, &task_split_id, session.today).await;
    let split_plan_id = split_plan["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        "/api/v1/focus-sessions",
        Some(&session),
        Some(json!({ "taskId": task_split_id })),
    )
    .await;
    let cancelled_focus = expect_status(response, StatusCode::CREATED).await;
    let cancelled_focus_id = cancelled_focus["id"].as_str().unwrap().to_owned();
    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/focus-sessions/{cancelled_focus_id}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/tasks/{task_split_id}/split"),
        Some(&session),
        Some(json!({
            "tasks": [
                { "title": "Part 1", "estimatedMinutes": 30 },
                { "title": "Part 2", "estimatedMinutes": 30 }
            ],
        })),
    )
    .await;
    let split = expect_status(response, StatusCode::OK).await;
    assert!(split["original"]["splitAt"].is_string());
    let parts = split["tasks"].as_array().unwrap();
    assert_eq!(parts.len(), 2);
    let part_ids: Vec<&str> = parts
        .iter()
        .map(|part| part["id"].as_str().unwrap())
        .collect();
    for part in parts {
        assert_eq!(part["splitFromTaskId"], task_split_id);
    }

    let detail = project_detail(&app, &session, &project_id).await;
    let dependent_now = find_by_id(&detail["tasks"], &task_dependent_id);
    let dependency_ids: Vec<&str> = dependent_now["dependsOnTaskIds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    assert_eq!(dependency_ids.len(), 2);
    for part_id in &part_ids {
        assert!(dependency_ids.contains(part_id));
    }

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", session.today),
        Some(&session),
        None,
    )
    .await;
    let plan = expect_status(response, StatusCode::OK).await;
    assert!(
        plan["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["id"] != split_plan_id)
    );
    assert_eq!(plan["capacity"]["plannedMinutes"], 85);
}

#[tokio::test]
async fn v02_templates_versions_and_from_template() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "templates").await;

    // The three built-in templates are visible to every account.
    let response = send_json(&app, "GET", "/api/v1/templates", Some(&session), None).await;
    let list = expect_status(response, StatusCode::OK).await;
    let items = list["items"].as_array().unwrap();
    let builtin_ids = [
        "0190b100-0000-7000-8000-000000000101",
        "0190b100-0000-7000-8000-000000000102",
        "0190b100-0000-7000-8000-000000000103",
    ];
    for id in builtin_ids {
        let item = items
            .iter()
            .find(|item| item["id"] == id)
            .unwrap_or_else(|| panic!("built-in template {id} not listed"));
        assert_eq!(item["isBuiltin"], true);
        assert_eq!(item["currentVersion"], 1);
    }

    let builtin_id = builtin_ids[0];
    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/templates/{builtin_id}"),
        Some(&session),
        None,
    )
    .await;
    let builtin = expect_status(response, StatusCode::OK).await;
    assert_eq!(builtin["snapshot"]["schemaVersion"], 1);
    assert_eq!(builtin["versions"].as_array().unwrap().len(), 1);

    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/templates/{builtin_id}"),
        Some(&session),
        Some(json!({ "name": "cannot edit builtin" })),
    )
    .await;
    expect_error(response, StatusCode::FORBIDDEN, "forbidden").await;

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/templates/{builtin_id}"),
        Some(&session),
        None,
    )
    .await;
    expect_error(response, StatusCode::FORBIDDEN, "forbidden").await;

    let response = send_json(
        &app,
        "POST",
        "/api/v1/projects/from-template",
        Some(&session),
        Some(json!({
            "templateId": builtin_id,
            "name": "Built-in template project",
            "projectType": "exam",
            "startDate": session.today.to_string(),
        })),
    )
    .await;
    let builtin_project = expect_status(response, StatusCode::CREATED).await;
    assert_eq!(builtin_project["project"]["templateId"], builtin_id);
    assert_eq!(builtin_project["project"]["templateVersion"], 1);

    let snapshot_v1 = json!({
        "schemaVersion": 1,
        "stages": [{
            "ref": "s1",
            "name": "Stage One",
            "startOffsetDays": 0,
            "dueOffsetDays": 10,
            "priority": 1,
        }],
        "goals": [
            {
                "ref": "g1",
                "stageRef": "s1",
                "title": "Goal One",
                "criterionType": "checklist",
                "dueOffsetDays": 5,
                "priority": 2,
                "checklistItems": [
                    { "title": "Item 1" },
                    { "title": "Item 2", "isRequired": false }
                ],
            },
            {
                "ref": "g2",
                "parentRef": "g1",
                "title": "Child artifact goal",
                "criterionType": "artifact",
            }
        ],
        "tasks": [
            {
                "ref": "t1",
                "goalRef": "g1",
                "title": "Task One",
                "estimatedMinutes": 30,
                "bufferMinutes": 5,
            },
            {
                "ref": "t2",
                "title": "Task Two",
                "dependsOnRefs": ["t1"],
                "priority": 4,
            }
        ],
    });

    let response = send_json(
        &app,
        "POST",
        "/api/v1/templates",
        Some(&session),
        Some(json!({
            "name": "V02 template",
            "description": "checklist structure",
            "projectType": "skill",
            "snapshot": snapshot_v1,
        })),
    )
    .await;
    let template = expect_status(response, StatusCode::CREATED).await;
    let template_id = template["id"].as_str().unwrap().to_owned();
    assert_eq!(template["name"], "V02 template");
    assert_eq!(template["isBuiltin"], false);
    assert_eq!(template["projectType"], "skill");
    assert_eq!(template["currentVersion"], 1);
    assert_eq!(template["versions"].as_array().unwrap().len(), 1);
    assert_eq!(template["versions"][0]["version"], 1);
    assert_eq!(template["snapshot"]["stages"][0]["name"], "Stage One");

    let response = send_json(
        &app,
        "POST",
        "/api/v1/projects/from-template",
        Some(&session),
        Some(json!({
            "templateId": template_id,
            "name": "Project from v1",
            "projectType": "skill",
            "startDate": session.today.to_string(),
        })),
    )
    .await;
    let project_v1 = expect_status(response, StatusCode::CREATED).await;
    let project_v1_id = project_v1["project"]["id"].as_str().unwrap().to_owned();
    assert_eq!(project_v1["project"]["templateId"], template_id);
    assert_eq!(project_v1["project"]["templateVersion"], 1);
    assert_eq!(project_v1["project"]["projectType"], "skill");

    let detail_v1 = project_detail(&app, &session, &project_v1_id).await;
    assert_eq!(detail_v1["stages"].as_array().unwrap().len(), 1);
    let stage = &detail_v1["stages"][0];
    assert_eq!(stage["name"], "Stage One");
    assert_eq!(stage["startDate"], session.today.to_string());
    assert_eq!(
        stage["dueDate"],
        (session.today + Duration::days(10)).to_string()
    );
    assert_eq!(detail_v1["goals"].as_array().unwrap().len(), 2);
    let goal_one = detail_v1["goals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|goal| goal["title"] == "Goal One")
        .unwrap();
    assert_eq!(
        goal_one["dueDate"],
        (session.today + Duration::days(5)).to_string()
    );
    assert_eq!(goal_one["checklistItems"].as_array().unwrap().len(), 2);
    assert_eq!(detail_v1["tasks"].as_array().unwrap().len(), 2);
    let task_two = detail_v1["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| task["title"] == "Task Two")
        .unwrap();
    assert_eq!(task_two["priority"], 4);
    assert_eq!(task_two["dependsOnTaskIds"].as_array().unwrap().len(), 1);

    // Editing the template creates a new version; existing projects keep v1 data.
    let snapshot_v2 = json!({
        "schemaVersion": 1,
        "stages": [{
            "ref": "s2",
            "name": "Stage Two",
            "startOffsetDays": 1,
            "dueOffsetDays": 8,
            "priority": 1,
        }],
        "goals": [],
        "tasks": [],
    });
    let response = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/templates/{template_id}"),
        Some(&session),
        Some(json!({
            "name": "V02 template v2",
            "snapshot": snapshot_v2,
        })),
    )
    .await;
    let updated = expect_status(response, StatusCode::OK).await;
    assert_eq!(updated["currentVersion"], 2);
    assert_eq!(updated["name"], "V02 template v2");
    assert_eq!(updated["snapshot"]["stages"][0]["name"], "Stage Two");
    assert_eq!(updated["versions"].as_array().unwrap().len(), 2);
    assert_eq!(updated["versions"][0]["version"], 2);

    let detail_after_update = project_detail(&app, &session, &project_v1_id).await;
    assert_eq!(detail_after_update["stages"].as_array().unwrap().len(), 1);
    assert_eq!(detail_after_update["stages"][0]["name"], "Stage One");
    assert_eq!(detail_after_update["project"]["templateVersion"], 1);

    let start_v2 = session.today + Duration::days(1);
    let response = send_json(
        &app,
        "POST",
        "/api/v1/projects/from-template",
        Some(&session),
        Some(json!({
            "templateId": template_id,
            "name": "Project from v2",
            "projectType": "skill",
            "startDate": start_v2.to_string(),
        })),
    )
    .await;
    let project_v2 = expect_status(response, StatusCode::CREATED).await;
    let project_v2_id = project_v2["project"]["id"].as_str().unwrap().to_owned();
    assert_eq!(project_v2["project"]["templateVersion"], 2);
    let detail_v2 = project_detail(&app, &session, &project_v2_id).await;
    assert_eq!(detail_v2["stages"].as_array().unwrap().len(), 1);
    assert_eq!(detail_v2["stages"][0]["name"], "Stage Two");
    assert_eq!(
        detail_v2["stages"][0]["startDate"],
        (start_v2 + Duration::days(1)).to_string()
    );
    assert_eq!(
        detail_v2["stages"][0]["dueDate"],
        (start_v2 + Duration::days(8)).to_string()
    );

    // A template version can be pinned explicitly.
    let response = send_json(
        &app,
        "POST",
        "/api/v1/projects/from-template",
        Some(&session),
        Some(json!({
            "templateId": template_id,
            "templateVersion": 1,
            "name": "Project from pinned v1",
            "projectType": "skill",
            "startDate": session.today.to_string(),
        })),
    )
    .await;
    let project_pinned = expect_status(response, StatusCode::CREATED).await;
    let project_pinned_id = project_pinned["project"]["id"].as_str().unwrap().to_owned();
    assert_eq!(project_pinned["project"]["templateVersion"], 1);
    let detail_pinned = project_detail(&app, &session, &project_pinned_id).await;
    assert_eq!(detail_pinned["stages"][0]["name"], "Stage One");

    // A template can be created from an existing project's structure only.
    let response = send_json(
        &app,
        "POST",
        "/api/v1/templates",
        Some(&session),
        Some(json!({
            "name": "Copied from project",
            "sourceProjectId": project_v1_id,
        })),
    )
    .await;
    let copied = expect_status(response, StatusCode::CREATED).await;
    assert_eq!(copied["projectType"], "skill");
    assert_eq!(copied["snapshot"]["stages"][0]["name"], "Stage One");
    assert_eq!(copied["snapshot"]["goals"].as_array().unwrap().len(), 2);
    assert_eq!(copied["snapshot"]["tasks"].as_array().unwrap().len(), 2);

    // Validation errors: missing and conflicting source/snapshot.
    let response = send_json(
        &app,
        "POST",
        "/api/v1/templates",
        Some(&session),
        Some(json!({ "name": "No source", "projectType": "skill" })),
    )
    .await;
    expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    let response = send_json(
        &app,
        "POST",
        "/api/v1/templates",
        Some(&session),
        Some(json!({
            "name": "Both sources",
            "projectType": "skill",
            "sourceProjectId": project_v1_id,
            "snapshot": {
                "schemaVersion": 1,
                "stages": [{ "ref": "s1", "name": "Stage" }],
                "goals": [],
                "tasks": [],
            },
        })),
    )
    .await;
    expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    let response = send_json(
        &app,
        "POST",
        "/api/v1/templates",
        Some(&session),
        Some(json!({
            "name": "Invalid quantity",
            "projectType": "skill",
            "snapshot": {
                "schemaVersion": 1,
                "stages": [],
                "goals": [{
                    "ref": "g1",
                    "title": "Missing target",
                    "criterionType": "quantity",
                }],
                "tasks": [],
            },
        })),
    )
    .await;
    expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;

    // Deleting a custom template hides it but leaves created projects intact.
    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/templates/{template_id}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/templates/{template_id}"),
        Some(&session),
        None,
    )
    .await;
    expect_error(response, StatusCode::NOT_FOUND, "not_found").await;
    let still_there = project_detail(&app, &session, &project_v1_id).await;
    assert_eq!(still_there["project"]["name"], "Project from v1");
}

#[tokio::test]
async fn v02_tags_search_and_account_isolation() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "tags-search").await;
    let marker = format!("zqx{}", Uuid::now_v7().simple());

    let project = create_project(
        &app,
        &session,
        json!({
            "name": format!("Project {marker}"),
            "priority": 1,
        }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/stages"),
        Some(&session),
        Some(json!({ "name": format!("Stage {marker}") })),
    )
    .await;
    let stage = expect_status(response, StatusCode::CREATED).await;
    let _stage_id = stage["id"].as_str().unwrap().to_owned();

    let goal = create_goal(
        &app,
        &session,
        &project_id,
        json!({
            "title": format!("Goal {marker}"),
            "criterionType": "checklist",
        }),
    )
    .await;
    let goal_id = goal["id"].as_str().unwrap().to_owned();

    let task = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": format!("Task {marker}") }),
    )
    .await;
    let task_id = task["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        "/api/v1/records",
        Some(&session),
        Some(json!({
            "totalMinutes": 10,
            "entries": [{
                "projectId": project_id,
                "content": format!("Record {marker} content"),
                "minutes": 10,
            }],
        })),
    )
    .await;
    let record = expect_status(response, StatusCode::CREATED).await;
    assert!(record["entries"][0]["id"].is_string());

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/kb/documents"),
        Some(&session),
        Some(json!({
            "title": format!("KB {marker}"),
            "contentMd": "knowledge body",
        })),
    )
    .await;
    let kb_document = expect_status(response, StatusCode::CREATED).await;
    assert!(kb_document["id"].is_string());

    let other_project = create_project(
        &app,
        &session,
        json!({ "name": "Other project for tag scope" }),
    )
    .await;
    let other_project_id = other_project["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        "/api/v1/tag-categories",
        Some(&session),
        Some(json!({ "name": "Topic" })),
    )
    .await;
    let category = expect_status(response, StatusCode::CREATED).await;
    let category_id = category["id"].as_str().unwrap().to_owned();
    let response = send_json(
        &app,
        "POST",
        "/api/v1/tag-categories",
        Some(&session),
        Some(json!({ "name": "Topic" })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "tag_category_name_conflict").await;

    let response = send_json(
        &app,
        "POST",
        "/api/v1/tags",
        Some(&session),
        Some(json!({
            "name": "Public Physics",
            "scope": "public",
            "categoryId": category_id,
        })),
    )
    .await;
    let public_tag = expect_status(response, StatusCode::CREATED).await;
    let public_tag_id = public_tag["id"].as_str().unwrap().to_owned();
    assert_eq!(public_tag["scope"], "public");
    assert!(public_tag["projectId"].is_null());
    assert_eq!(public_tag["categoryName"], "Topic");

    let response = send_json(
        &app,
        "POST",
        "/api/v1/tags",
        Some(&session),
        Some(json!({ "name": "Public Physics", "scope": "public" })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "tag_name_conflict").await;

    let response = send_json(
        &app,
        "POST",
        "/api/v1/tags",
        Some(&session),
        Some(json!({
            "name": "Project Only",
            "scope": "project",
            "projectId": other_project_id,
        })),
    )
    .await;
    let other_project_tag = expect_status(response, StatusCode::CREATED).await;
    let other_project_tag_id = other_project_tag["id"].as_str().unwrap().to_owned();
    assert_eq!(other_project_tag["projectId"], other_project_id);

    let response = send_json(
        &app,
        "POST",
        "/api/v1/tags",
        Some(&session),
        Some(json!({
            "name": "Project Only",
            "scope": "project",
            "projectId": project_id,
        })),
    )
    .await;
    let project_tag = expect_status(response, StatusCode::CREATED).await;
    let project_tag_id = project_tag["id"].as_str().unwrap().to_owned();
    assert_eq!(project_tag["projectId"], project_id);

    let response = send_json(
        &app,
        "POST",
        "/api/v1/tags",
        Some(&session),
        Some(json!({
            "name": "Public Physics",
            "scope": "project",
            "projectId": project_id,
        })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "tag_name_conflict").await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/entities/goal/{goal_id}/tags"),
        Some(&session),
        Some(json!({ "tagId": public_tag_id })),
    )
    .await;
    let attached = expect_status(response, StatusCode::CREATED).await;
    assert!(
        attached["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tag| tag["id"] == public_tag_id)
    );

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/entities/task/{task_id}/tags"),
        Some(&session),
        Some(json!({ "tagId": project_tag_id })),
    )
    .await;
    expect_status(response, StatusCode::CREATED).await;
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/entities/task/{task_id}/tags"),
        Some(&session),
        Some(json!({ "tagId": other_project_tag_id })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "tag_scope_mismatch").await;

    let response = send_json(
        &app,
        "GET",
        "/api/v1/tags?scope=public",
        Some(&session),
        None,
    )
    .await;
    let tags = expect_status(response, StatusCode::OK).await;
    let public_items = tags["items"].as_array().unwrap();
    assert!(public_items.iter().any(|tag| tag["id"] == public_tag_id));
    assert!(public_items.iter().all(|tag| tag["scope"] == "public"));

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/tags?scope=project&projectId={project_id}"),
        Some(&session),
        None,
    )
    .await;
    let tags = expect_status(response, StatusCode::OK).await;
    let project_items = tags["items"].as_array().unwrap();
    assert!(project_items.iter().any(|tag| tag["id"] == project_tag_id));
    assert!(project_items.iter().all(|tag| tag["scope"] == "project"));

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/search?q={marker}"),
        Some(&session),
        None,
    )
    .await;
    let search = expect_status(response, StatusCode::OK).await;
    let results = search["items"].as_array().unwrap();
    let entity_types: Vec<&str> = results
        .iter()
        .map(|item| item["entityType"].as_str().unwrap())
        .collect();
    for expected in [
        "project",
        "stage",
        "goal",
        "task",
        "record_entry",
        "kb_document",
    ] {
        assert!(
            entity_types.contains(&expected),
            "search result missing {expected}: {results:?}"
        );
    }
    assert_eq!(results.len(), 6);
    assert_eq!(search["query"], marker);

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/search?q={marker}&types=record_entry,kb_document"),
        Some(&session),
        None,
    )
    .await;
    let filtered = expect_status(response, StatusCode::OK).await;
    let filtered_items = filtered["items"].as_array().unwrap();
    assert_eq!(filtered_items.len(), 2);
    assert!(filtered_items.iter().all(|item| matches!(
        item["entityType"].as_str(),
        Some("record_entry" | "kb_document")
    )));

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/search?q={marker}&projectId={project_id}"),
        Some(&session),
        None,
    )
    .await;
    let filtered = expect_status(response, StatusCode::OK).await;
    let filtered_items = filtered["items"].as_array().unwrap();
    assert_eq!(filtered_items.len(), 6);
    assert!(
        filtered_items
            .iter()
            .all(|item| item["projectId"] == project_id)
    );

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/search?q={marker}&tagId={public_tag_id}"),
        Some(&session),
        None,
    )
    .await;
    let tagged = expect_status(response, StatusCode::OK).await;
    let tagged_items = tagged["items"].as_array().unwrap();
    assert_eq!(tagged_items.len(), 1);
    assert_eq!(tagged_items[0]["entityType"], "goal");
    assert_eq!(tagged_items[0]["id"], goal_id);

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/search?q={marker}&types=bogus"),
        Some(&session),
        None,
    )
    .await;
    expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    let response = send_json(&app, "GET", "/api/v1/search?q=", Some(&session), None).await;
    expect_error(response, StatusCode::BAD_REQUEST, "validation_error").await;

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/entities/goal/{goal_id}/tags/{public_tag_id}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/entities/goal/{goal_id}/tags"),
        Some(&session),
        None,
    )
    .await;
    let entity_tags = expect_status(response, StatusCode::OK).await;
    assert!(entity_tags["items"].as_array().unwrap().is_empty());
    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/search?q={marker}&tagId={public_tag_id}"),
        Some(&session),
        None,
    )
    .await;
    let untagged = expect_status(response, StatusCode::OK).await;
    assert!(untagged["items"].as_array().unwrap().is_empty());

    // Every account sees only its own data.
    let other_session = register(&app, "tags-search-other").await;
    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/search?q={marker}"),
        Some(&other_session),
        None,
    )
    .await;
    let other_search = expect_status(response, StatusCode::OK).await;
    assert!(other_search["items"].as_array().unwrap().is_empty());

    let response = send_json(&app, "GET", "/api/v1/tags", Some(&other_session), None).await;
    let other_tags = expect_status(response, StatusCode::OK).await;
    assert!(other_tags["items"].as_array().unwrap().is_empty());

    let response = send_json(
        &app,
        "GET",
        "/api/v1/tag-categories",
        Some(&other_session),
        None,
    )
    .await;
    let other_categories = expect_status(response, StatusCode::OK).await;
    assert!(other_categories["items"].as_array().unwrap().is_empty());

    assert!(!project_id.is_empty());
    assert!(!category_id.is_empty());
    assert!(!task_id.is_empty());
}

#[tokio::test]
async fn v03_reminders_vacations_reports_and_privacy_endpoints() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "v03-endpoints").await;
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V03 endpoints {}", Uuid::now_v7()) }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let settings = expect_status(
        send_json(
            &app,
            "GET",
            "/api/v1/account/reminder-settings",
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(settings["dailyBriefEnabled"], true);
    assert_eq!(settings["dailyBriefTime"], "08:00");
    assert_eq!(settings["taskRemindersEnabled"], false);
    assert_eq!(settings["quietStart"], "22:00");

    let updated = expect_status(
        send_json(
            &app,
            "PUT",
            "/api/v1/account/reminder-settings",
            Some(&session),
            Some(json!({
                "taskRemindersEnabled": true,
                "dailyBriefTime": "09:30",
                "taskReminderLeadMinutes": 30
            })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(updated["taskRemindersEnabled"], true);
    assert_eq!(updated["dailyBriefTime"], "09:30");
    assert_eq!(updated["taskReminderLeadMinutes"], 30);

    let invalid = send_json(
        &app,
        "PUT",
        "/api/v1/account/reminder-settings",
        Some(&session),
        Some(json!({ "dailyBriefTime": "25:00" })),
    )
    .await;
    expect_error(invalid, StatusCode::BAD_REQUEST, "validation_error").await;

    let start = session.today;
    let end = start + Duration::days(2);
    let vacation = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/vacations",
            Some(&session),
            Some(json!({ "startDate": start.to_string(), "note": "trip" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let vacation_id = vacation["id"].as_str().unwrap().to_owned();
    assert_eq!(vacation["endDate"], Value::Null);

    let vacation = expect_status(
        send_json(
            &app,
            "PATCH",
            &format!("/api/v1/vacations/{vacation_id}"),
            Some(&session),
            Some(json!({ "endDate": end.to_string() })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(vacation["endDate"], end.to_string());

    let delete = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/vacations/{vacation_id}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(delete.status(), StatusCode::NO_CONTENT);

    let report = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/reports"),
            Some(&session),
            Some(json!({ "reportType": "weekly" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let report_id = report["id"].as_str().unwrap().to_owned();
    assert_eq!(report["reportType"], "weekly");
    assert!(report["contentMd"].as_str().unwrap().contains("计划执行"));

    let duplicate = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/reports"),
            Some(&session),
            Some(json!({ "reportType": "weekly" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(duplicate["id"], report_id);

    let list = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/projects/{project_id}/reports"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(list["items"][0]["id"], report_id);

    let report_settings = expect_status(
        send_json(
            &app,
            "PUT",
            &format!("/api/v1/projects/{project_id}/report-settings"),
            Some(&session),
            Some(json!({ "weeklyEnabled": true })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(report_settings["weeklyEnabled"], true);

    let privacy = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/projects/{project_id}/privacy"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(privacy["level"], "p2");

    let ai_settings = expect_status(
        send_json(
            &app,
            "GET",
            "/api/v1/account/ai-settings",
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(ai_settings["allowInternalAi"], true);
    assert_eq!(ai_settings["allowExternalAi"], true);
    let ai_settings = expect_status(
        send_json(
            &app,
            "PUT",
            "/api/v1/account/ai-settings",
            Some(&session),
            Some(json!({ "allowExternalAi": false })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(ai_settings["allowExternalAi"], false);
}

#[tokio::test]
async fn v03_ai_privacy_gate_memories_and_preauthorizations() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v03-ai").await;
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V03 AI {}", Uuid::now_v7()) }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "PUT",
        &format!("/api/v1/projects/{project_id}/privacy"),
        Some(&session),
        Some(json!({ "level": "p0" })),
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/ai/chat"),
        Some(&session),
        Some(json!({ "message": "hello" })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "ai_privacy_blocked").await;

    let response = send_json(
        &app,
        "PUT",
        &format!("/api/v1/projects/{project_id}/privacy"),
        Some(&session),
        Some(json!({ "level": "p1" })),
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/ai/chat"),
        Some(&session),
        Some(json!({ "message": "hello" })),
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "ai_privacy_required").await;

    let grant = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/privacy/grants"),
        Some(&session),
        Some(json!({ "purpose": "internal_ai" })),
    )
    .await;
    expect_status(grant, StatusCode::CREATED).await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/ai/chat"),
        Some(&session),
        Some(json!({ "message": "hello" })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);

    let memory = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/ai/memories",
            Some(&session),
            Some(json!({ "content": "Morning study works best", "projectId": project_id })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let memory_id = memory["id"].as_str().unwrap().to_owned();

    let memory = expect_status(
        send_json(
            &app,
            "PATCH",
            &format!("/api/v1/ai/memories/{memory_id}"),
            Some(&session),
            Some(json!({ "content": "Morning study works best after breakfast" })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(
        memory["content"]
            .as_str()
            .unwrap()
            .contains("after breakfast")
    );

    let memories = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/ai/memories?projectId={project_id}"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(memories["items"].as_array().unwrap().len(), 1);

    let delete = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/ai/memories/{memory_id}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(delete.status(), StatusCode::NO_CONTENT);

    let preauths = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/projects/{project_id}/ai/preauthorizations"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(preauths["items"].as_array().unwrap().len(), 3);

    let preauth = expect_status(
        send_json(
            &app,
            "PUT",
            &format!("/api/v1/projects/{project_id}/ai/preauthorizations/b1_planning"),
            Some(&session),
            Some(json!({ "enabled": true, "config": {} })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(preauth["enabled"], true);

    let paused = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/ai/preauthorizations/pause"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(
        paused["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["enabled"] == false)
    );
}

#[tokio::test]
async fn v03_ai_goal_evaluation_only_counts_after_user_acceptance() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v03-eval").await;
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V03 Evaluation {}", Uuid::now_v7()) }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    let goal = create_goal(
        &app,
        &session,
        &project_id,
        json!({ "title": "Write a reflective essay", "criterionType": "ai_judgment" }),
    )
    .await;
    assert_eq!(goal["progress"]["percent"], Value::Null);
    let goal_id = goal["id"].as_str().unwrap().to_owned();

    let created = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/ai/goals/{goal_id}/evaluations"),
            Some(&session),
            Some(json!({ "evidence": "I wrote three drafts and reflected on each one." })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(created["status"], "pending");
    assert_eq!(created["estimatedPercent"], 50);
    let evaluation_id = created["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{project_id}"),
        Some(&session),
        None,
    )
    .await;
    let detail = expect_status(response, StatusCode::OK).await;
    let goal = detail["goals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == goal_id)
        .unwrap();
    assert_eq!(goal["progress"]["percent"], Value::Null);
    assert_eq!(goal["progress"]["aiEstimated"], false);

    let accepted = expect_status(
        send_json(
            &app,
            "PATCH",
            &format!("/api/v1/projects/{project_id}/ai/goal-evaluations/{evaluation_id}"),
            Some(&session),
            Some(json!({ "accept": true })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(accepted["status"], "accepted");

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/projects/{project_id}"),
        Some(&session),
        None,
    )
    .await;
    let detail = expect_status(response, StatusCode::OK).await;
    let goal = detail["goals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == goal_id)
        .unwrap();
    assert_eq!(goal["progress"]["percent"], 50);
    assert_eq!(goal["progress"]["aiEstimated"], true);
    assert_eq!(goal["progress"]["achieved"], false);
    assert_eq!(goal["completedAt"], Value::Null);

    let completed = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/goals/{goal_id}/complete"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(completed["goal"]["completedAt"].is_string());
    assert_eq!(completed["goal"]["progress"]["achieved"], false);
}

#[tokio::test]
async fn v03_ai_template_draft_respects_account_switch_and_redacts() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v03-template-draft").await;

    let created = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/ai/template-draft",
            Some(&session),
            Some(json!({
                "prompt": "我想用 8 周学习 Python，我的邮箱 learner@example.com"
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(created["model"], "mock/learna-mock");
    assert_eq!(created["projectType"], "skill");
    assert!(!created["snapshot"]["stages"].as_array().unwrap().is_empty());
    assert!(
        created["redactions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item == "email")
    );

    expect_status(
        send_json(
            &app,
            "PUT",
            "/api/v1/account/ai-settings",
            Some(&session),
            Some(json!({ "allowInternalAi": false, "allowExternalAi": false })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    expect_error(
        send_json(
            &app,
            "POST",
            "/api/v1/ai/template-draft",
            Some(&session),
            Some(json!({ "prompt": "再帮我制定一个计划" })),
        )
        .await,
        StatusCode::FORBIDDEN,
        "forbidden",
    )
    .await;
}

#[tokio::test]
async fn v03_account_chat_lists_and_reuses_null_project_sessions() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v03-account-chat").await;

    let response = send_json(
        &app,
        "POST",
        "/api/v1/ai/chat",
        Some(&session),
        Some(json!({ "message": "帮我回顾本周的学习安排" })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("chat SSE readable");
    assert!(String::from_utf8_lossy(&body).contains("event: done"));

    let sessions = expect_status(
        send_json(
            &app,
            "GET",
            "/api/v1/ai/chat/sessions",
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    let items = sessions["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["projectId"], Value::Null);
    let session_id = items[0]["id"].as_str().unwrap().to_owned();

    let detail = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/ai/chat/sessions/{session_id}"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(detail["messages"].as_array().unwrap().len(), 2);

    let response = send_json(
        &app,
        "POST",
        "/api/v1/ai/chat",
        Some(&session),
        Some(json!({ "sessionId": session_id, "message": "再给我一个建议" })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let _ = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("chat SSE readable");
    let sessions = expect_status(
        send_json(
            &app,
            "GET",
            "/api/v1/ai/chat/sessions",
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(sessions["items"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn v03_report_ai_section_and_kb_document() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v03-report-ai").await;
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V03 Report AI {}", Uuid::now_v7()) }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let report = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/reports"),
            Some(&session),
            Some(json!({ "reportType": "weekly" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(report["aiGenerated"], true);
    assert_eq!(report["model"], "mock/learna-mock");
    assert!(report["contentMd"].as_str().unwrap().contains("AI 分析"));
    assert!(!report["citations"].as_array().unwrap().is_empty());
    let kb_document_id = report["kbDocumentId"]
        .as_str()
        .expect("AI report is stored in the project knowledge base")
        .to_owned();

    let document = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/kb/documents/{kb_document_id}"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(document["title"], report["title"]);
    assert!(document["contentMd"].as_str().unwrap().contains("AI 分析"));

    expect_status(
        send_json(
            &app,
            "PUT",
            "/api/v1/account/ai-settings",
            Some(&session),
            Some(json!({ "allowInternalAi": false })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    let second_project = create_project(
        &app,
        &session,
        json!({ "name": format!("V03 Report No AI {}", Uuid::now_v7()) }),
    )
    .await;
    let second_project_id = second_project["id"].as_str().unwrap().to_owned();
    let fallback = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{second_project_id}/reports"),
            Some(&session),
            Some(json!({ "reportType": "weekly" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(fallback["aiGenerated"], false);
    assert_eq!(fallback["model"], Value::Null);
    assert!(fallback["citations"].as_array().unwrap().is_empty());
    assert!(fallback["kbDocumentId"].as_str().is_some());
}

#[tokio::test]
async fn v03_b2_tagging_preauthorization_applies_and_undoes() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v03-b2").await;
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V03 B2 {}", Uuid::now_v7()) }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        "/api/v1/tags",
        Some(&session),
        Some(json!({ "name": "Physics", "scope": "public" })),
    )
    .await;
    expect_status(response, StatusCode::CREATED).await;

    let response = send_json(
        &app,
        "PUT",
        &format!("/api/v1/projects/{project_id}/ai/preauthorizations/b2_tagging"),
        Some(&session),
        Some(json!({ "enabled": true, "config": {} })),
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    // Only goals created after the preauthorization was enabled are candidates.
    let goal = create_goal(
        &app,
        &session,
        &project_id,
        json!({ "title": "Study Physics", "criterionType": "checklist" }),
    )
    .await;
    let goal_id = goal["id"].as_str().unwrap().to_owned();

    let change_set = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/ai/preauthorizations/b2_tagging/run"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    // B-class preauthorization applies within its boundary without a second click.
    assert_eq!(change_set["status"], "applied");
    assert_eq!(change_set["payload"][0]["type"], "tag_entity");
    assert_eq!(change_set["payload"][0]["entityId"], goal_id);
    let change_set_id = change_set["id"].as_str().unwrap().to_owned();

    let after = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/entities/goal/{goal_id}/tags"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(
        after["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["name"] == "Physics")
    );

    // A second run must not auto-tag the same entity again.
    let second_run = send_json(
        &app,
        "POST",
        &format!("/api/v1/projects/{project_id}/ai/preauthorizations/b2_tagging/run"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(second_run.status(), StatusCode::OK);
    assert_eq!(json_body(second_run).await, Value::Null);

    expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/ai/change-sets/{change_set_id}/undo"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    let undone = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/entities/goal/{goal_id}/tags"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(
        undone["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["name"] != "Physics")
    );
}

#[tokio::test]
async fn v03_report_risks_notify_once_within_seven_days() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "v03-risk").await;
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V03 Risk {}", Uuid::now_v7()) }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    let goal = create_goal(
        &app,
        &session,
        &project_id,
        json!({
            "title": "Overdue quantity goal",
            "criterionType": "quantity",
            "targetValue": 10,
            "currentValue": 0,
            "unit": "pages",
            "dueDate": (session.today - Duration::days(1)).to_string(),
        }),
    )
    .await;
    assert!(goal["id"].is_string());

    let weekly = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/reports"),
            Some(&session),
            Some(json!({ "reportType": "weekly" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let risks = weekly["risks"].as_array().unwrap();
    assert!(
        risks
            .iter()
            .any(|risk| risk["code"] == "goal_deadline_passed")
    );

    let notifications = expect_status(
        send_json(&app, "GET", "/api/v1/notifications", Some(&session), None).await,
        StatusCode::OK,
    )
    .await;
    let risk_count = notifications["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["kind"] == "risk")
        .count();
    assert!(risk_count >= 1, "report risk should create a notification");

    // A second report covering a different period must not repeat the same risk
    // within seven days.
    expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/reports"),
            Some(&session),
            Some(json!({ "reportType": "monthly" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let notifications = expect_status(
        send_json(&app, "GET", "/api/v1/notifications", Some(&session), None).await,
        StatusCode::OK,
    )
    .await;
    let risk_count_after = notifications["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["kind"] == "risk")
        .count();
    assert_eq!(risk_count, risk_count_after);
}

#[tokio::test]
async fn v03_vacation_releases_non_hard_plans_and_blocks_new_planning() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "v03-vacation-plans").await;
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V03 vacation plans {}", Uuid::now_v7()) }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let soft = create_task(&app, &session, &project_id, json!({ "title": "柔性学习" })).await;
    let soft_id = soft["id"].as_str().unwrap().to_owned();
    let state = create_plan_item(&app, &session, &soft_id, session.today).await;
    let state_id = state["id"].as_str().unwrap().to_owned();

    let deadline_goal = create_goal(
        &app,
        &session,
        &project_id,
        json!({
            "title": "有硬截止的目标",
            "criterionType": "checklist",
            "dueDate": (session.today + Duration::days(1)).to_string(),
        }),
    )
    .await;
    let deadline_goal_id = deadline_goal["id"].as_str().unwrap().to_owned();
    let hard_plan = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "硬截止任务", "goalId": deadline_goal_id }),
    )
    .await;
    let hard_task_id = hard_plan["id"].as_str().unwrap().to_owned();
    let hard_plan = create_plan_item(&app, &session, &hard_task_id, session.today).await;
    let hard_plan_id = hard_plan["id"].as_str().unwrap().to_owned();

    let fresh = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "假期新任务" }),
    )
    .await;
    let fresh_id = fresh["id"].as_str().unwrap().to_owned();

    expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/vacations",
            Some(&session),
            Some(json!({
                "startDate": session.today.to_string(),
                "endDate": (session.today + Duration::days(2)).to_string(),
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;

    let plan = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/plan?date={}", session.today),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    let ids: Vec<&str> = plan["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item["id"].as_str())
        .collect();
    assert!(!ids.contains(&state_id.as_str()));
    assert!(ids.contains(&hard_plan_id.as_str()));

    let blocked = send_json(
        &app,
        "POST",
        "/api/v1/plan-items",
        Some(&session),
        Some(json!({
            "taskId": fresh_id,
            "plannedFor": session.today.to_string(),
        })),
    )
    .await;
    expect_error(blocked, StatusCode::CONFLICT, "vacation_day").await;
}

#[tokio::test]
async fn v04_knowledge_points_mastery_evidence_and_goal_progress() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "v04mastery").await;
    let pid = Uuid::now_v7();
    let project = create_project(
        &app,
        &session,
        json!({
            "name": format!("V04 mastery {pid}"),
            "projectType": "skill",
        }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    let goal = create_goal(
        &app,
        &session,
        &project_id,
        json!({ "title": "Mastery goal", "criterionType": "mastery" }),
    )
    .await;
    let goal_id = goal["id"].as_str().unwrap().to_owned();

    // Without knowledge points or evidence the goal cannot be completed.
    expect_error(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/goals/{goal_id}/complete"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::CONFLICT,
        "goal_not_achieved",
    )
    .await;

    let kp = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/knowledge-points",
            Some(&session),
            Some(json!({
                "name": format!("KP {}", Uuid::now_v7()),
                "description": "V04 test point",
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let kp_id = kp["id"].as_str().unwrap().to_owned();

    let linked = expect_status(
        send_json(
            &app,
            "PUT",
            &format!("/api/v1/goals/{goal_id}/knowledge-points"),
            Some(&session),
            Some(json!({
                "items": [{ "knowledgePointId": kp_id, "targetLevel": 2, "weight": 1.0 }]
            })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(linked.as_array().unwrap().len(), 1);
    assert_eq!(linked[0]["currentLevel"], "未学习");

    let detail = project_detail(&app, &session, &project_id).await;
    let goal_view = find_by_id(&detail["goals"], &goal_id);
    assert_eq!(goal_view["progress"]["computableCount"], 1);
    assert_eq!(goal_view["progress"]["percent"], 0);
    assert_eq!(goal_view["progress"]["achieved"], false);

    let evidence = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/knowledge-points/{kp_id}/evidence"),
            Some(&session),
            Some(json!({
                "channel": "T",
                "scorePercent": 100,
                "quality": 1.0,
                "objective": true,
                "source": "manual",
                "sourceLabel": "V04 test",
                "occurredOn": session.today.to_string(),
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(evidence["mastery"]["score"], 70.0);
    assert_eq!(evidence["mastery"]["level"], "熟练");
    assert_eq!(evidence["mastery"]["fullyMastered"], false);

    let detail = project_detail(&app, &session, &project_id).await;
    let goal_view = find_by_id(&detail["goals"], &goal_id);
    assert_eq!(goal_view["progress"]["percent"], 100);
    assert_eq!(goal_view["progress"]["achieved"], true);

    let completed = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/goals/{goal_id}/complete"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(completed["goal"]["completedAt"].is_string());

    expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/goals/{goal_id}/reopen"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
}

#[tokio::test]
async fn v04_questions_cards_attempts_fsrs_review_queue_and_import() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "v04practice").await;
    let pid = Uuid::now_v7();
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V04 practice {pid}") }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let question = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/questions",
            Some(&session),
            Some(json!({
                "projectId": project_id,
                "questionType": "single_choice",
                "body": "2 + 2 = ?",
                "options": ["3", "4"],
                "answer": "4",
                "explanation": "Basic addition",
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let question_id = question["id"].as_str().unwrap().to_owned();

    let list = expect_status(
        send_json(&app, "GET", "/api/v1/questions", Some(&session), None).await,
        StatusCode::OK,
    )
    .await;
    let item = find_by_id(&list["items"], &question_id);
    assert!(item.get("answer").is_none());
    assert_eq!(item["hasCard"], false);

    let card = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/cards",
            Some(&session),
            Some(json!({ "questionId": question_id })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let card_id = card["id"].as_str().unwrap().to_owned();
    assert_eq!(card["state"], "new");

    let queue = expect_status(
        send_json(&app, "GET", "/api/v1/reviews/queue", Some(&session), None).await,
        StatusCode::OK,
    )
    .await;
    assert!(
        queue["newCards"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["cardId"] == card_id)
    );

    let attempt = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/questions/{question_id}/attempts"),
            Some(&session),
            Some(json!({ "answer": "4", "durationSeconds": 12 })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(attempt["feedback"]["correct"], true);
    assert_eq!(attempt["feedback"]["scorePercent"], 100.0);
    assert_eq!(attempt["feedback"]["answer"], "4");
    assert_eq!(attempt["card"]["state"], "review");
    assert_eq!(attempt["card"]["reps"], 1);
    assert!(attempt["nextDueDate"].as_str().is_some());
    assert_ne!(attempt["nextDueDate"], session.today.to_string());

    let queue = expect_status(
        send_json(&app, "GET", "/api/v1/reviews/queue", Some(&session), None).await,
        StatusCode::OK,
    )
    .await;
    assert!(
        !queue["due"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["cardId"] == card_id)
    );

    let wrong_question = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/questions",
            Some(&session),
            Some(json!({
                "projectId": project_id,
                "questionType": "true_false",
                "body": "The sky is green.",
                "answer": true,
                "explanation": "It is blue.",
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let wrong_id = wrong_question["id"].as_str().unwrap().to_owned();
    expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/cards",
            Some(&session),
            Some(json!({ "questionId": wrong_id })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let wrong_attempt = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/questions/{wrong_id}/attempts"),
            Some(&session),
            Some(json!({ "answer": false })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(wrong_attempt["feedback"]["correct"], false);

    let wrong_list = expect_status(
        send_json(&app, "GET", "/api/v1/wrong-questions", Some(&session), None).await,
        StatusCode::OK,
    )
    .await;
    let wrong = wrong_list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["questionId"] == wrong_id.as_str())
        .expect("wrong question entry");
    assert_eq!(wrong["status"], "open");
    assert_eq!(wrong["wrongCount"], 1);
    let corrected = expect_status(
        send_json(
            &app,
            "PATCH",
            &format!("/api/v1/wrong-questions/{wrong_id}"),
            Some(&session),
            Some(json!({ "status": "corrected", "note": "reviewed" })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(corrected["status"], "corrected");

    let settings = expect_status(
        send_json(
            &app,
            "PUT",
            "/api/v1/reviews/settings",
            Some(&session),
            Some(json!({ "newCardsPerDay": 5, "reviewsPerDay": 50 })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(settings["newCardsPerDay"], 5);
    assert_eq!(settings["desiredRetention"], 0.9);
    let project_settings = expect_status(
        send_json(
            &app,
            "PUT",
            &format!("/api/v1/projects/{project_id}/review-settings"),
            Some(&session),
            Some(json!({ "newCardsPerDay": 3 })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(project_settings["effectiveNewCardsPerDay"], 3);
    assert_eq!(project_settings["effectiveReviewsPerDay"], 50);

    let exported = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/questions/export?format=json&projectId={project_id}"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(exported["schemaVersion"], 1);
    assert_eq!(exported["format"], "json");
    let preview = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/questions/import",
            Some(&session),
            Some(json!({
                "projectId": project_id,
                "format": "json",
                "payload": exported["content"],
                "dryRun": true,
            })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(preview["total"], 2);
    assert_eq!(preview["duplicates"], 2);
    assert_eq!(preview["valid"], 0);
    assert_eq!(preview["imported"], 0);
    assert_eq!(preview["dryRun"], true);
}

#[tokio::test]
async fn v04_ai_subjective_review_and_review_load_stats_report_are_consistent() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "v04integration").await;
    let pid = Uuid::now_v7();
    let project = create_project(
        &app,
        &session,
        json!({
            "name": format!("V04 integration {pid}"),
            "projectType": "skill",
        }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    let goal = create_goal(
        &app,
        &session,
        &project_id,
        json!({ "title": "AI reviewed mastery", "criterionType": "mastery" }),
    )
    .await;
    let goal_id = goal["id"].as_str().unwrap().to_owned();
    let kp = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/knowledge-points",
            Some(&session),
            Some(json!({ "name": format!("KP {}", Uuid::now_v7()) })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let kp_id = kp["id"].as_str().unwrap().to_owned();
    expect_status(
        send_json(
            &app,
            "PUT",
            &format!("/api/v1/goals/{goal_id}/knowledge-points"),
            Some(&session),
            Some(json!({ "items": [{ "knowledgePointId": kp_id, "targetLevel": 2, "weight": 1.0 }] })),
        )
        .await,
        StatusCode::OK,
    )
    .await;

    // AI subjective evidence below the 0.70 confidence threshold stays pending and does not move mastery.
    let pending = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/knowledge-points/{kp_id}/evidence"),
            Some(&session),
            Some(json!({
                "channel": "T",
                "scorePercent": 80,
                "quality": 1.0,
                "source": "ai_subjective",
                "confidence": 0.5,
                "occurredOn": session.today.to_string(),
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(pending["evidence"]["status"], "pending_review");
    assert_eq!(pending["mastery"]["score"], 0.0);
    let evidence_id = pending["evidence"]["id"].as_str().unwrap().to_owned();
    let confirmed = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/mastery/evidence/{evidence_id}/confirm"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(confirmed["evidence"]["status"], "valid");
    assert!((confirmed["mastery"]["score"].as_f64().unwrap() - 56.0).abs() < 0.01);

    let question = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/questions",
            Some(&session),
            Some(json!({
                "projectId": project_id,
                "knowledgePointId": kp_id,
                "questionType": "single_choice",
                "body": "1 + 1 = ?",
                "options": ["1", "2"],
                "answer": "2",
                "explanation": "Arithmetic.",
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/cards",
            Some(&session),
            Some(json!({ "questionId": question["id"] })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;

    let plan = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/plan?date={}", session.today),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(plan["reviewLoad"]["newAvailable"].as_i64().unwrap() >= 1);
    assert!(plan["reviewLoad"]["estimatedMinutes"].as_i64().unwrap() >= 1);

    let report = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/reports"),
            Some(&session),
            Some(json!({ "reportType": "weekly" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert!(
        report["contentMd"]
            .as_str()
            .unwrap()
            .contains("掌握度与复习")
    );

    let overview = expect_status(
        send_json(&app, "GET", "/api/v1/stats/overview", Some(&session), None).await,
        StatusCode::OK,
    )
    .await;
    assert!(overview["mastery"]["knowledgePoints"].as_i64().unwrap() >= 1);
    assert!(overview["mastery"]["averageScore"].as_f64().unwrap() > 0.0);
    assert_eq!(overview["review"]["reviewsToday"], 0);
    assert!(overview["review"]["newAvailable"].as_i64().unwrap() >= 1);
}

#[tokio::test]
async fn v05_attachments_kb_versions_public_references_and_annotations() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v05-kb").await;
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V05 KB {}", Uuid::now_v7()) }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    let other = create_project(
        &app,
        &session,
        json!({ "name": format!("V05 KB Other {}", Uuid::now_v7()) }),
    )
    .await;
    let other_id = other["id"].as_str().unwrap().to_owned();

    let text = format!("附件提取内容 {}", Uuid::now_v7());
    let attachment = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/attachments",
            Some(&session),
            Some(json!({
                "fileName": "notes.txt",
                "mimeType": "text/plain",
                "contentBase64": STANDARD.encode(text.as_bytes()),
                "projectId": project_id,
                "privacyLevel": "p1",
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(attachment["extractionStatus"], "success");
    let attachment_id = attachment["id"].as_str().unwrap().to_owned();
    let extracted = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/attachments/{attachment_id}/text"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(extracted["extractedText"].as_str().unwrap().contains(&text));

    let document = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/kb/documents"),
            Some(&session),
            Some(json!({ "title": "版本测试", "contentMd": "v1 内容" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(document["currentVersion"], 1);
    let document_id = document["id"].as_str().unwrap().to_owned();

    let updated = expect_status(
        send_json(
            &app,
            "PATCH",
            &format!("/api/v1/kb/documents/{document_id}"),
            Some(&session),
            Some(json!({ "contentMd": "v2 草稿" })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(updated["contentMd"], "v2 草稿");
    assert_eq!(updated["currentVersion"], 1);

    let published = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/kb/documents/{document_id}/publish"),
            Some(&session),
            Some(json!({
                "expectedVersion": 1,
                "changeNote": "v2",
                "attachmentId": attachment_id,
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(published["version"], 2);
    assert_eq!(published["attachmentId"], attachment_id);

    expect_error(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/kb/documents/{document_id}/publish"),
            Some(&session),
            Some(json!({ "expectedVersion": 1 })),
        )
        .await,
        StatusCode::CONFLICT,
        "kb_version_conflict",
    )
    .await;

    expect_status(
        send_json(
            &app,
            "PATCH",
            &format!("/api/v1/kb/documents/{document_id}"),
            Some(&session),
            Some(json!({ "contentMd": "v3 草稿" })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    let third = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/kb/documents/{document_id}/publish"),
            Some(&session),
            Some(json!({ "expectedVersion": 2 })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(third["version"], 3);

    let restored = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/kb/documents/{document_id}/versions/restore"),
            Some(&session),
            Some(json!({ "version": 1, "expectedVersion": 3 })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(restored["version"], 4);
    assert_eq!(restored["contentMd"], "v1 内容");

    let current = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/kb/documents/{document_id}"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(current["currentVersion"], 4);
    assert_eq!(current["contentMd"], "v1 内容");
    let versions = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/kb/documents/{document_id}/versions"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(versions["items"].as_array().unwrap().len(), 4);

    let public_doc = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/kb/public/documents",
            Some(&session),
            Some(json!({ "title": "公共文档", "contentMd": "公共正文" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(public_doc["scope"], "public");
    assert_eq!(public_doc["projectId"], Value::Null);
    let public_doc_id = public_doc["id"].as_str().unwrap().to_owned();

    let tree = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{other_id}/kb/references"),
            Some(&session),
            Some(json!({ "documentId": public_doc_id })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(
        tree["references"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reference| reference["documentId"] == public_doc_id)
    );

    let annotation = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{other_id}/kb/documents/{public_doc_id}/annotations"),
            Some(&session),
            Some(json!({ "body": "重要批注" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(annotation["body"], "重要批注");

    let annotations = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/projects/{other_id}/kb/documents/{public_doc_id}/annotations"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(annotations["items"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn v05_archive_sharing_copy_export_and_revocation() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v05-share").await;
    let source = create_project(
        &app,
        &session,
        json!({ "name": format!("V05 Share Source {}", Uuid::now_v7()) }),
    )
    .await;
    let source_id = source["id"].as_str().unwrap().to_owned();
    let target = create_project(
        &app,
        &session,
        json!({ "name": format!("V05 Share Target {}", Uuid::now_v7()) }),
    )
    .await;
    let target_id = target["id"].as_str().unwrap().to_owned();

    let content = format!("共享条目内容 {}", Uuid::now_v7());
    let record = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/records",
            Some(&session),
            Some(json!({
                "totalMinutes": 30,
                "entries": [{
                    "projectId": source_id,
                    "content": content,
                    "minutes": 30,
                }],
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let entry_id = record["entries"][0]["id"].as_str().unwrap().to_owned();

    let share = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/archive-shares",
            Some(&session),
            Some(json!({
                "sourceProjectId": source_id,
                "targetProjectId": target_id,
                "entryIds": [entry_id],
                "aiRead": true,
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let share_id = share["id"].as_str().unwrap().to_owned();

    let shared = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/projects/{target_id}/shared-entries"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    let items = shared["items"].as_array().unwrap();
    assert!(items.iter().any(|item| item["entryId"] == entry_id));
    let shared_item = items
        .iter()
        .find(|item| item["entryId"] == entry_id)
        .unwrap();
    assert_eq!(shared_item["content"], content);
    assert_eq!(shared_item["aiRead"], true);

    let annotation = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/archive-shares/{share_id}/annotations"),
            Some(&session),
            Some(json!({ "entryId": entry_id, "body": "重点批注" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(annotation["body"], "重点批注");

    let shared = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/projects/{target_id}/shared-entries"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(
        shared["items"][0]["annotations"][0]["body"],
        Value::from("重点批注")
    );

    let copied = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{target_id}/archive-copies"),
            Some(&session),
            Some(json!({
                "entryId": entry_id,
                "learnedOn": session.today.to_string(),
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let copied_record_id = copied["recordId"].as_str().unwrap().to_owned();
    let copied_record = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/records/{copied_record_id}"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(copied_record["entries"][0]["copiedFromEntryId"], entry_id);
    assert_eq!(
        copied_record["entries"][0]["copiedFromProjectId"],
        source_id
    );

    let export = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/exports",
            Some(&session),
            Some(json!({ "projectId": source_id })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let export_id = export["id"].as_str().unwrap().to_owned();
    let download = send_json(
        &app,
        "GET",
        &format!("/api/v1/exports/{export_id}/download"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(download.status(), StatusCode::OK);
    let bytes = to_bytes(download.into_body(), 1_000_000)
        .await
        .expect("export download readable");
    assert!(bytes.starts_with(b"PK\x03\x04"));
    assert!(String::from_utf8_lossy(&bytes).contains("manifest.json"));

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/archive-shares/{share_id}"),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let shared = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/projects/{target_id}/shared-entries"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(shared["items"].as_array().unwrap().is_empty());
    assert!(
        shared["unavailable"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["entryId"] == entry_id)
    );
}

#[tokio::test]
async fn v05_search_finds_report_and_attachment() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v05-search").await;
    let marker = format!("V05Search{}", Uuid::now_v7().simple());
    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("{marker} Project") }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/attachments",
            Some(&session),
            Some(json!({
                "fileName": format!("{marker}.txt"),
                "mimeType": "text/plain",
                "contentBase64": STANDARD.encode(format!("attachment {marker}").as_bytes()),
                "projectId": project_id,
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;

    let report = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/reports"),
            Some(&session),
            Some(json!({ "reportType": "weekly" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    assert!(report["title"].as_str().unwrap().contains(&marker));

    let search = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/search?q={marker}&types=analysis_report,attachment"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    let entity_types: Vec<&str> = search["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["entityType"].as_str().unwrap())
        .collect();
    assert!(entity_types.contains(&"attachment"), "{search}");
    assert!(entity_types.contains(&"analysis_report"), "{search}");
    for item in search["items"].as_array().unwrap() {
        assert_eq!(item["projectId"], project_id);
        assert_eq!(item["archived"], false);
    }
}

#[tokio::test]
async fn v05_archive_readonly_and_p0_share_rejected() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app_with_mock_ai(pool);
    let session = register(&app, "v05-privacy").await;
    let source = create_project(
        &app,
        &session,
        json!({ "name": format!("V05 Privacy Source {}", Uuid::now_v7()) }),
    )
    .await;
    let source_id = source["id"].as_str().unwrap().to_owned();
    let target = create_project(
        &app,
        &session,
        json!({ "name": format!("V05 Privacy Target {}", Uuid::now_v7()) }),
    )
    .await;
    let target_id = target["id"].as_str().unwrap().to_owned();

    let record = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/records",
            Some(&session),
            Some(json!({
                "totalMinutes": 20,
                "entries": [{
                    "projectId": source_id,
                    "content": "P0 私密学习记录",
                    "minutes": 20,
                    "aiExcluded": true,
                }],
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let p0_entry_id = record["entries"][0]["id"].as_str().unwrap().to_owned();

    expect_error(
        send_json(
            &app,
            "POST",
            "/api/v1/archive-shares",
            Some(&session),
            Some(json!({
                "sourceProjectId": source_id,
                "targetProjectId": target_id,
                "entryIds": [p0_entry_id],
                "aiRead": true,
            })),
        )
        .await,
        StatusCode::BAD_REQUEST,
        "validation_error",
    )
    .await;

    expect_status(
        send_json(
            &app,
            "PATCH",
            &format!("/api/v1/projects/{source_id}"),
            Some(&session),
            Some(json!({ "status": "archived" })),
        )
        .await,
        StatusCode::OK,
    )
    .await;

    expect_error(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{source_id}/kb/documents"),
            Some(&session),
            Some(json!({ "title": "归档写入", "contentMd": "不应写入" })),
        )
        .await,
        StatusCode::CONFLICT,
        "project_archived",
    )
    .await;

    expect_status(
        send_json(
            &app,
            "PATCH",
            &format!("/api/v1/projects/{source_id}"),
            Some(&session),
            Some(json!({ "status": "active" })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{source_id}/kb/documents"),
            Some(&session),
            Some(json!({ "title": "恢复写入", "contentMd": "归档已取消" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
}

#[tokio::test]
async fn v02_plan_item_pin_is_exclusive_and_guards() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "pin").await;
    let project_id_tag = Uuid::now_v7();

    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V02 pin {project_id_tag}") }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let task_a = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Pin A", "estimatedMinutes": 10 }),
    )
    .await;
    let task_a_id = task_a["id"].as_str().unwrap().to_owned();

    let task_b = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Pin B", "dependsOnTaskIds": [task_a_id] }),
    )
    .await;
    let task_b_id = task_b["id"].as_str().unwrap().to_owned();

    let task_c = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Pin C", "estimatedMinutes": 10 }),
    )
    .await;
    let task_c_id = task_c["id"].as_str().unwrap().to_owned();

    let plan_a = create_plan_item(&app, &session, &task_a_id, session.today).await;
    let plan_a_id = plan_a["id"].as_str().unwrap().to_owned();
    let plan_b = create_plan_item(&app, &session, &task_b_id, session.today).await;
    let plan_b_id = plan_b["id"].as_str().unwrap().to_owned();
    let plan_c = create_plan_item(&app, &session, &task_c_id, session.today).await;
    let plan_c_id = plan_c["id"].as_str().unwrap().to_owned();

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_b_id}/pin"),
        Some(&session),
        None,
    )
    .await;
    expect_error(
        response,
        StatusCode::CONFLICT,
        "task_dependencies_incomplete",
    )
    .await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_a_id}/pin"),
        Some(&session),
        None,
    )
    .await;
    let pinned_a = expect_status(response, StatusCode::OK).await;
    assert!(pinned_a["pinnedAt"].is_string());

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", session.today),
        Some(&session),
        None,
    )
    .await;
    let plan = expect_status(response, StatusCode::OK).await;
    assert_eq!(plan["items"][0]["id"], plan_a_id);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_c_id}/pin"),
        Some(&session),
        None,
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", session.today),
        Some(&session),
        None,
    )
    .await;
    let plan = expect_status(response, StatusCode::OK).await;
    assert!(find_by_id(&plan["items"], &plan_a_id)["pinnedAt"].is_null());
    assert!(find_by_id(&plan["items"], &plan_c_id)["pinnedAt"].is_string());
    assert_eq!(plan["items"][0]["id"], plan_c_id);

    let response = send_json(
        &app,
        "DELETE",
        &format!("/api/v1/plan-items/{plan_c_id}/pin"),
        Some(&session),
        None,
    )
    .await;
    let unpinned = expect_status(response, StatusCode::OK).await;
    assert!(unpinned["pinnedAt"].is_null());

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_a_id}/pin"),
        Some(&session),
        None,
    )
    .await;
    expect_status(response, StatusCode::OK).await;
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{plan_a_id}/complete"),
        Some(&session),
        None,
    )
    .await;
    expect_status(response, StatusCode::OK).await;

    let response = send_json(
        &app,
        "GET",
        &format!("/api/v1/plan?date={}", session.today),
        Some(&session),
        None,
    )
    .await;
    let plan = expect_status(response, StatusCode::OK).await;
    let a_done = find_by_id(&plan["items"], &plan_a_id);
    assert_eq!(a_done["status"], "done");
    assert!(a_done["pinnedAt"].is_null());

    let task_overdue = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "Pin overdue" }),
    )
    .await;
    let task_overdue_id = task_overdue["id"].as_str().unwrap().to_owned();
    let yesterday = session.today - Duration::days(1);
    let overdue_item = create_plan_item(&app, &session, &task_overdue_id, yesterday).await;
    let overdue_item_id = overdue_item["id"].as_str().unwrap().to_owned();
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/plan-items/{overdue_item_id}/pin"),
        Some(&session),
        None,
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "plan_item_overdue").await;
}

#[tokio::test]
async fn v03_focus_pause_outcomes_idempotency_and_quick_record() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool.clone());
    let session = register(&app, "focus3").await;

    let project = create_project(
        &app,
        &session,
        json!({ "name": format!("V03 focus {}", Uuid::now_v7()) }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();

    let task_continue = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "继续学习", "estimatedMinutes": 30 }),
    )
    .await;
    let task_continue_id = task_continue["id"].as_str().unwrap().to_owned();

    let task_blocked = create_task(
        &app,
        &session,
        &project_id,
        json!({
            "title": "依赖任务",
            "dependsOnTaskIds": [task_continue_id],
        }),
    )
    .await;
    let task_blocked_id = task_blocked["id"].as_str().unwrap().to_owned();

    let task_done = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "直接完成", "estimatedMinutes": 10 }),
    )
    .await;
    let task_done_id = task_done["id"].as_str().unwrap().to_owned();

    let plan_continue = create_plan_item(&app, &session, &task_continue_id, session.today).await;
    let plan_continue_id = plan_continue["id"].as_str().unwrap().to_owned();
    let plan_done = create_plan_item(&app, &session, &task_done_id, session.today).await;
    let plan_done_id = plan_done["id"].as_str().unwrap().to_owned();

    // Pause, resume, then finish as "continue": the task stays incomplete and
    // the resume point is saved without completing the plan item.
    let response = send_json(
        &app,
        "POST",
        "/api/v1/focus-sessions",
        Some(&session),
        Some(json!({ "taskId": task_continue_id, "mode": "timer" })),
    )
    .await;
    let focus = expect_status(response, StatusCode::CREATED).await;
    let focus_id = focus["id"].as_str().unwrap().to_owned();
    assert!(focus["pausedAt"].is_null());
    assert_eq!(focus["pausedSeconds"], 0);
    assert_eq!(focus["dependenciesMet"], true);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_id}/pause"),
        Some(&session),
        None,
    )
    .await;
    let paused = expect_status(response, StatusCode::OK).await;
    assert!(paused["pausedAt"].is_string());

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_id}/pause"),
        Some(&session),
        None,
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "focus_session_paused").await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_id}/resume"),
        Some(&session),
        None,
    )
    .await;
    let resumed = expect_status(response, StatusCode::OK).await;
    assert!(resumed["pausedAt"].is_null());

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_id}/resume"),
        Some(&session),
        None,
    )
    .await;
    expect_error(response, StatusCode::CONFLICT, "focus_session_not_paused").await;

    let continue_request = format!("continue-{}", Uuid::now_v7());
    let continue_payload = json!({
        "outcome": "continue",
        "requestId": continue_request,
        "stopPoint": "从第 3 节继续",
        "note": "继续学习",
    });
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_id}/complete"),
        Some(&session),
        Some(continue_payload.clone()),
    )
    .await;
    let completed = expect_status(response, StatusCode::OK).await;
    assert_eq!(completed["session"]["status"], "completed");
    assert_eq!(completed["session"]["outcome"], "continue");
    assert_eq!(completed["record"]["entries"][0]["content"], "继续学习");
    assert_eq!(completed["record"]["entries"][0]["projectId"], project_id);
    let continue_record_id = completed["record"]["id"].as_str().unwrap().to_owned();

    // Retrying the same completion request is idempotent and does not create
    // a second record.
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_id}/complete"),
        Some(&session),
        Some(continue_payload),
    )
    .await;
    let retried = expect_status(response, StatusCode::OK).await;
    assert_eq!(retried["record"]["id"], continue_record_id);

    let detail = project_detail(&app, &session, &project_id).await;
    let continue_task = find_by_id(&detail["tasks"], &task_continue_id);
    assert!(continue_task["completedAt"].is_null());
    assert_eq!(continue_task["resumePoint"], "从第 3 节继续");

    let plan = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/plan?date={}", session.today),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(
        find_by_id(&plan["items"], &plan_continue_id)["status"],
        "planned"
    );

    // A blocked task cannot be completed, but a "stuck" outcome records the
    // question and keeps the task incomplete.
    let response = send_json(
        &app,
        "POST",
        "/api/v1/focus-sessions",
        Some(&session),
        Some(json!({ "taskId": task_blocked_id })),
    )
    .await;
    let focus_blocked = expect_status(response, StatusCode::CREATED).await;
    let focus_blocked_id = focus_blocked["id"].as_str().unwrap().to_owned();
    assert_eq!(focus_blocked["dependenciesMet"], false);

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_blocked_id}/complete"),
        Some(&session),
        Some(json!({
            "outcome": "completed",
            "requestId": format!("blocked-{}", Uuid::now_v7()),
            "minutes": 5,
        })),
    )
    .await;
    expect_error(
        response,
        StatusCode::CONFLICT,
        "task_dependencies_incomplete",
    )
    .await;

    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_blocked_id}/complete"),
        Some(&session),
        Some(json!({
            "outcome": "stuck",
            "requestId": format!("stuck-{}", Uuid::now_v7()),
            "question": "为什么这里需要可变借用？",
            "minutes": 5,
        })),
    )
    .await;
    let stuck = expect_status(response, StatusCode::OK).await;
    assert_eq!(stuck["session"]["outcome"], "stuck");
    assert_eq!(
        stuck["record"]["entries"][0]["content"],
        "卡住了：为什么这里需要可变借用？"
    );

    let blocked_detail = project_detail(&app, &session, &project_id).await;
    assert!(find_by_id(&blocked_detail["tasks"], &task_blocked_id)["completedAt"].is_null());
    let question_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM learning_questions WHERE project_id = $1::uuid AND question = $2",
    )
    .bind(&project_id)
    .bind("为什么这里需要可变借用？")
    .fetch_one(&pool)
    .await
    .expect("count learning questions");
    assert_eq!(question_count, 1);

    // Completing focus with the "completed" outcome marks the task done and
    // the matching plan item done.
    let response = send_json(
        &app,
        "POST",
        "/api/v1/focus-sessions",
        Some(&session),
        Some(json!({ "taskId": task_done_id })),
    )
    .await;
    let focus_done = expect_status(response, StatusCode::CREATED).await;
    let focus_done_id = focus_done["id"].as_str().unwrap().to_owned();
    let response = send_json(
        &app,
        "POST",
        &format!("/api/v1/focus-sessions/{focus_done_id}/complete"),
        Some(&session),
        Some(json!({
            "outcome": "completed",
            "requestId": format!("done-{}", Uuid::now_v7()),
            "minutes": 7,
        })),
    )
    .await;
    let done = expect_status(response, StatusCode::OK).await;
    assert_eq!(done["session"]["status"], "completed");
    assert_eq!(done["session"]["outcome"], "completed");
    assert_eq!(done["record"]["totalMinutes"], 7);

    let done_detail = project_detail(&app, &session, &project_id).await;
    let done_task = find_by_id(&done_detail["tasks"], &task_done_id);
    assert!(done_task["completedAt"].is_string());
    assert_eq!(done_task["actualMinutes"], 7);
    let plan = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/plan?date={}", session.today),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(find_by_id(&plan["items"], &plan_done_id)["status"], "done");

    // A quick record with a requestId is idempotent on retry.
    let quick_request = format!("quick-{}", Uuid::now_v7());
    let quick_payload = json!({
        "totalMinutes": 12,
        "requestId": quick_request,
        "entries": [{
            "projectId": project_id,
            "content": "快速记录",
            "minutes": 12,
        }],
    });
    let response = send_json(
        &app,
        "POST",
        "/api/v1/records",
        Some(&session),
        Some(quick_payload.clone()),
    )
    .await;
    let quick = expect_status(response, StatusCode::CREATED).await;
    let quick_id = quick["id"].as_str().unwrap().to_owned();
    let response = send_json(
        &app,
        "POST",
        "/api/v1/records",
        Some(&session),
        Some(quick_payload),
    )
    .await;
    let retried = expect_status(response, StatusCode::CREATED).await;
    assert_eq!(retried["id"], quick_id);

    let record_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM record_sessions WHERE client_request_id = $1")
            .bind(&quick_request)
            .fetch_one(&pool)
            .await
            .expect("count quick records");
    assert_eq!(record_count, 1);
}

#[tokio::test]
async fn v05_project_onboarding_profile_create_update_and_validation() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "project-onboarding").await;

    let project = create_project(
        &app,
        &session,
        json!({
            "name": "Web 产品项目",
            "outcome": "一年内独立交付一个 Web 产品",
            "currentLevel": "能写 React 组件，缺少完整项目经验",
            "weeklyMinutes": 540,
        }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    assert_eq!(project["outcome"], "一年内独立交付一个 Web 产品");
    assert_eq!(project["currentLevel"], "能写 React 组件，缺少完整项目经验");
    assert_eq!(project["weeklyMinutes"], 540);

    let updated = expect_status(
        send_json(
            &app,
            "PATCH",
            &format!("/api/v1/projects/{project_id}"),
            Some(&session),
            Some(json!({
                "outcome": "一年内独立交付两个 Web 产品",
                "currentLevel": "能独立完成一个组件",
                "weeklyMinutes": null,
            })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(updated["outcome"], "一年内独立交付两个 Web 产品");
    assert_eq!(updated["currentLevel"], "能独立完成一个组件");
    assert_eq!(updated["weeklyMinutes"], Value::Null);

    let detail = project_detail(&app, &session, &project_id).await;
    assert_eq!(detail["project"]["outcome"], "一年内独立交付两个 Web 产品");
    assert_eq!(detail["project"]["weeklyMinutes"], Value::Null);

    let invalid = send_json(
        &app,
        "PATCH",
        &format!("/api/v1/projects/{project_id}"),
        Some(&session),
        Some(json!({ "weeklyMinutes": 0 })),
    )
    .await;
    expect_error(invalid, StatusCode::BAD_REQUEST, "validation_error").await;
}

#[tokio::test]
async fn v06_question_materials_attempts_resolve_and_qa_day() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let app = test_app(pool);
    let session = register(&app, "qa-day").await;

    let project = create_project(
        &app,
        &session,
        json!({ "name": "QA Day 项目", "outcome": "验证答疑日流程" }),
    )
    .await;
    let project_id = project["id"].as_str().unwrap().to_owned();
    let task = create_task(
        &app,
        &session,
        &project_id,
        json!({ "title": "实现一个问题页" }),
    )
    .await;
    let task_id = task["id"].as_str().unwrap().to_owned();

    let plan = expect_status(
        send_json(&app, "GET", "/api/v1/plan", Some(&session), None).await,
        StatusCode::OK,
    )
    .await;
    let date = plan["date"].as_str().unwrap().to_owned();
    let plan_item = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/plan-items",
            Some(&session),
            Some(json!({ "taskId": task_id, "plannedFor": date })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let plan_item_id = plan_item["id"].as_str().unwrap().to_owned();

    let document = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/projects/{project_id}/kb/documents"),
            Some(&session),
            Some(json!({
                "title": "清理函数笔记",
                "contentMd": "useEffect 清理函数会在下一次执行前运行。",
                "aiExcluded": false,
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let document_id = document["id"].as_str().unwrap().to_owned();
    expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/kb/documents/{document_id}/publish"),
            Some(&session),
            Some(json!({ "changeNote": "初版" })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;

    let question = expect_status(
        send_json(
            &app,
            "POST",
            "/api/v1/learning-questions",
            Some(&session),
            Some(json!({
                "projectId": project_id,
                "taskId": task_id,
                "question": "为什么清理函数会在每次渲染后执行？",
                "attemptedMethods": "打印了依赖数组",
                "materialRefs": [
                    { "kind": "kb_document", "id": document_id, "location": "第一段" }
                ],
            })),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let question_id = question["id"].as_str().unwrap().to_owned();
    assert_eq!(question["status"], "open");
    assert_eq!(question["materialRefs"][0]["title"], "清理函数笔记");
    assert_eq!(question["materialRefs"][0]["version"], 2);
    assert_eq!(question["materialRefs"][0]["location"], "第一段");

    let plan = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/plan?date={date}"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(plan["qaMode"], false);
    assert_eq!(plan["openQuestionCount"], 1);

    let qa_plan = expect_status(
        send_json(
            &app,
            "PUT",
            "/api/v1/plan/qa-mode",
            Some(&session),
            Some(json!({ "date": date, "enabled": true })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(qa_plan["qaMode"], true);
    assert_eq!(qa_plan["openQuestionCount"], 1);
    assert!(
        qa_plan["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == plan_item_id)
    );
    let restored = expect_status(
        send_json(
            &app,
            "PUT",
            "/api/v1/plan/qa-mode",
            Some(&session),
            Some(json!({ "enabled": false })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(restored["qaMode"], false);
    assert!(
        restored["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == plan_item_id)
    );

    let attempt = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/learning-questions/{question_id}/attempts"),
            Some(&session),
            Some(json!({ "note": "补上依赖并重新测试" })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(attempt["attempts"].as_array().unwrap().len(), 1);

    let materials = expect_status(
        send_json(
            &app,
            "PUT",
            &format!("/api/v1/learning-questions/{question_id}/materials"),
            Some(&session),
            Some(json!({ "refs": [] })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert!(materials["materialRefs"].as_array().unwrap().is_empty());

    let resolved = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/learning-questions/{question_id}/resolve"),
            Some(&session),
            Some(json!({
                "answerExplanation": "清理函数在依赖变化前或卸载时执行。",
                "verificationQuestion": "说明清理函数在什么时机运行。",
                "verificationNote": "我已经能独立复述。",
                "independentlyVerified": true,
            })),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(resolved["status"], "resolved");
    assert!(resolved["resolvedAt"].is_string());

    expect_error(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/learning-questions/{question_id}/resolve"),
            Some(&session),
            Some(json!({ "answerExplanation": "再次解决" })),
        )
        .await,
        StatusCode::CONFLICT,
        "question_already_resolved",
    )
    .await;

    let overview = expect_status(
        send_json(
            &app,
            "GET",
            "/api/v1/learning-questions?status=resolved",
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(overview["evidence"].as_array().unwrap().len(), 1);
    assert_eq!(overview["evidence"][0]["kind"], "independent");
    assert_eq!(overview["evidence"][0]["questionId"], question_id);

    let reopened = expect_status(
        send_json(
            &app,
            "POST",
            &format!("/api/v1/learning-questions/{question_id}/reopen"),
            Some(&session),
            Some(json!({})),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(reopened["status"], "open");
    assert_eq!(reopened["attempts"][0]["note"], "补上依赖并重新测试");
    assert!(reopened["resolvedAt"].is_null());

    let plan_after = expect_status(
        send_json(
            &app,
            "GET",
            &format!("/api/v1/plan?date={date}"),
            Some(&session),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(plan_after["openQuestionCount"], 1);
    assert!(
        plan_after["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == plan_item_id)
    );
}
