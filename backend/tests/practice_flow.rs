//! M08 练习集成测试：抽题模式、判分、会话状态、错题副作用与统计隔离。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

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

async fn create_question(app: &Router, token: &str, body: Value) -> Value {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/questions",
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建题目应成功: {envelope:?}");
    envelope.data.unwrap()
}

fn single_choice_body(stem: &str, knowledge_point_ids: Vec<String>) -> Value {
    json!({
        "question_type": "single_choice",
        "stem": stem,
        "answer_payload": {"option_key": "B"},
        "options": [
            {"option_key": "A", "content": "错误项", "is_correct": false},
            {"option_key": "B", "content": "正确项", "is_correct": true}
        ],
        "knowledge_point_ids": knowledge_point_ids
    })
}

async fn start_practice(app: &Router, token: &str, body: Value) -> Value {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "开始练习应成功: {envelope:?}");
    envelope.data.unwrap()
}

async fn submit_answer(
    app: &Router,
    token: &str,
    session_id: &str,
    question_id: &str,
    answer: Value,
) -> (StatusCode, Value) {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/answers"),
        Some(token),
        Some(json!({ "question_id": question_id, "answer": answer })),
    )
    .await;

    (status, envelope.data.unwrap_or(Value::Null))
}

async fn wrong_question_list(app: &Router, token: &str) -> Value {
    let (_, envelope) = send_json::<Value>(
        app,
        Method::GET,
        "/api/v1/wrong-questions?status=all",
        Some(token),
        None,
    )
    .await;
    envelope.data.unwrap()
}

#[sqlx::test]
async fn correct_answer_and_submit_flow(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-correct@example.com").await;

    create_question(&app, &token, single_choice_body("1 + 1 等于几？", vec![])).await;

    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 1 }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    assert_eq!(started["session"]["total_questions"], 1);
    assert_eq!(started["session"]["status"], "in_progress");
    let question = &started["questions"][0];
    let question_id = question["question_id"].as_str().unwrap().to_string();
    assert!(
        question.get("answer_payload").is_none(),
        "练习题目不得下发答案: {question:?}"
    );
    assert!(
        question["options"][0].get("is_correct").is_none(),
        "练习选项不得下发正确性: {question:?}"
    );

    let (status, data) = submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "B" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(data["is_correct"], true);
    assert_eq!(data["score"], 1.0);
    assert_eq!(data["graded_by"], "auto");
    assert_eq!(data["correct_answer"]["option_key"], "B");
    assert_eq!(data["answered_count"], 1);
    assert_eq!(data["correct_count"], 1);

    let (status, _) = submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "B" }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "重复作答应 409");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/practice-sessions/{session_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let result = envelope.data.unwrap();
    assert_eq!(result["answers"][0]["is_correct"], true);
    assert_eq!(result["answers"][0]["correct_answer"]["option_key"], "B");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/submit"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["status"], "completed");

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/submit"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "重复交卷应 409");

    let (status, _) = submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "B" }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "已交卷会话不再接受作答");
}

#[sqlx::test]
async fn wrong_answer_creates_and_accumulates_wrong_state(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-wrong@example.com").await;

    create_question(&app, &token, single_choice_body("错题累计", vec![])).await;

    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 1 }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    let question_id = started["questions"][0]["question_id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, data) = submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "A" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(data["is_correct"], false);

    let wrong = wrong_question_list(&app, &token).await;
    assert_eq!(wrong["total"], 1);
    assert_eq!(wrong["items"][0]["wrong_count"], 1);
    let wrong_id = wrong["items"][0]["id"].as_str().unwrap().to_string();

    // 第二次答错
    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 1 }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    let question_id = started["questions"][0]["question_id"]
        .as_str()
        .unwrap()
        .to_string();
    submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "A" }),
    )
    .await;
    assert_eq!(
        wrong_question_list(&app, &token).await["items"][0]["wrong_count"],
        2
    );

    // 答对只累加连续正确，不自动清除错题
    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 1 }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    let question_id = started["questions"][0]["question_id"]
        .as_str()
        .unwrap()
        .to_string();
    submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "B" }),
    )
    .await;

    let wrong = wrong_question_list(&app, &token).await;
    assert_eq!(wrong["items"][0]["wrong_count"], 2);
    assert_eq!(wrong["items"][0]["consecutive_correct"], 1);
    assert_eq!(wrong["items"][0]["status"], "active");

    // 用户手标 mastered 后，再答错会回退 active 并继续累计
    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/wrong-questions/{wrong_id}"),
        Some(&token),
        Some(json!({ "status": "mastered" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 1 }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    let question_id = started["questions"][0]["question_id"]
        .as_str()
        .unwrap()
        .to_string();
    submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "A" }),
    )
    .await;

    let wrong = wrong_question_list(&app, &token).await;
    assert_eq!(wrong["items"][0]["status"], "active");
    assert_eq!(wrong["items"][0]["wrong_count"], 3);
    assert_eq!(wrong["items"][0]["mastered_at"], Value::Null);
}

#[sqlx::test]
async fn knowledge_point_mode_only_picks_approved(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-point@example.com").await;

    let content = create_content(&app, &token, "极限").await;
    let other = create_content(&app, &token, "空知识点").await;

    let mut approved = single_choice_body("已审核题", vec![content.clone()]);
    approved["review_status"] = json!("approved");
    create_question(&app, &token, approved).await;

    let mut draft = single_choice_body("未审核题", vec![content.clone()]);
    draft["review_status"] = json!("draft");
    let draft_question = create_question(&app, &token, draft).await;
    let draft_id = draft_question["id"].as_str().unwrap().to_string();

    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "knowledge_point", "content_id": content, "question_count": 10 }),
    )
    .await;
    assert_eq!(started["questions"].as_array().unwrap().len(), 1);
    assert_eq!(started["questions"][0]["stem"], "已审核题");

    // 自定义模式允许未审核题作临时练习
    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "custom", "question_ids": [draft_id] }),
    )
    .await;
    assert_eq!(started["questions"].as_array().unwrap().len(), 1);
    assert_eq!(started["questions"][0]["stem"], "未审核题");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(&token),
        Some(json!({ "mode": "knowledge_point", "content_id": other })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(envelope.code, "VALIDATION_ERROR");
}

#[sqlx::test]
async fn wrong_question_mode_respects_active_state(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-wrong-mode@example.com").await;

    create_question(&app, &token, single_choice_body("错题重练", vec![])).await;

    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 1 }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    let question_id = started["questions"][0]["question_id"]
        .as_str()
        .unwrap()
        .to_string();
    submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "A" }),
    )
    .await;

    let started = start_practice(&app, &token, json!({ "mode": "wrong_question" })).await;
    assert_eq!(started["questions"].as_array().unwrap().len(), 1);

    let wrong = wrong_question_list(&app, &token).await;
    let wrong_id = wrong["items"][0]["id"].as_str().unwrap().to_string();
    send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/wrong-questions/{wrong_id}"),
        Some(&token),
        Some(json!({ "status": "mastered" })),
    )
    .await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(&token),
        Some(json!({ "mode": "wrong_question" })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "无 active 错题应 422"
    );
}

#[sqlx::test]
async fn timed_and_question_set_modes_require_parameters(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-modes@example.com").await;

    create_question(&app, &token, single_choice_body("模式边界", vec![])).await;

    for mode in ["timed", "question_set"] {
        let (status, envelope) = send_json::<Value>(
            &app,
            Method::POST,
            "/api/v1/practice-sessions",
            Some(&token),
            Some(json!({ "mode": mode })),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{mode} 缺参数应 422"
        );
        assert_eq!(envelope.code, "VALIDATION_ERROR");
    }
}

#[sqlx::test]
async fn session_is_owner_scoped(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let owner = register_user(&app, "practice-owner@example.com").await;
    let other = register_user(&app, "practice-other@example.com").await;

    create_question(&app, &owner, single_choice_body("私有练习", vec![])).await;
    let started = start_practice(
        &app,
        &owner,
        json!({ "mode": "random", "question_count": 1 }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    let question_id = started["questions"][0]["question_id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/practice-sessions/{session_id}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = submit_answer(
        &app,
        &other,
        &session_id,
        &question_id,
        json!({ "option_key": "B" }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/submit"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn custom_mode_validates_ids(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-custom@example.com").await;

    create_question(&app, &token, single_choice_body("自定义", vec![])).await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(&token),
        Some(json!({ "mode": "custom", "question_ids": [] })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(&token),
        Some(json!({
            "mode": "custom",
            "question_ids": ["00000000-0000-0000-0000-000000000000"]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn answer_structure_mismatch_is_validation_error(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-shape@example.com").await;

    create_question(&app, &token, single_choice_body("结构校验", vec![])).await;
    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 1 }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    let question_id = started["questions"][0]["question_id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _) = submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "value": true }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

/// 统计隔离：未 approved 题可练、可记录，但不进入 M06 的客观证据计数
#[sqlx::test]
async fn objective_count_only_includes_approved_completed(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-objective@example.com").await;

    let project = create_project(&app, &token, "统计隔离项目").await;
    let content = create_content(&app, &token, "统计隔离知识点").await;
    let project_content = link_content(&app, &token, &project, &content).await;

    let mut draft = single_choice_body("未审核统计题", vec![content.clone()]);
    draft["review_status"] = json!("draft");
    let draft = create_question(&app, &token, draft).await;
    let draft_id = draft["id"].as_str().unwrap().to_string();

    let started = start_practice(
        &app,
        &token,
        json!({
            "mode": "custom",
            "question_ids": [draft_id],
            "project_id": project
        }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    let question_id = started["questions"][0]["question_id"]
        .as_str()
        .unwrap()
        .to_string();
    submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "B" }),
    )
    .await;
    send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/submit"),
        Some(&token),
        None,
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/mastery-assessments/system-evaluations",
        Some(&token),
        Some(json!({ "project_content_id": project_content })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "系统评价应成功: {envelope:?}");
    assert_eq!(
        envelope.data.unwrap()["signals"]["objective_count"],
        0,
        "未审核题不得计入客观证据"
    );

    let approved = create_question(
        &app,
        &token,
        single_choice_body("已审核统计题", vec![content]),
    )
    .await;
    let approved_id = approved["id"].as_str().unwrap().to_string();

    let started = start_practice(
        &app,
        &token,
        json!({
            "mode": "custom",
            "question_ids": [approved_id],
            "project_id": project
        }),
    )
    .await;
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    let question_id = started["questions"][0]["question_id"]
        .as_str()
        .unwrap()
        .to_string();
    submit_answer(
        &app,
        &token,
        &session_id,
        &question_id,
        json!({ "option_key": "B" }),
    )
    .await;
    send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/submit"),
        Some(&token),
        None,
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/mastery-assessments/system-evaluations",
        Some(&token),
        Some(json!({ "project_content_id": project_content })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        envelope.data.unwrap()["signals"]["objective_count"],
        1,
        "已审核题的已交卷练习应计入"
    );
}
