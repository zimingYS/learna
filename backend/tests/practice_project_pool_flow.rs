//! 项目练习题池过滤测试：随机 / 知识点模式按项目内容集合过滤，显式模式保持语义。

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

async fn link_content(app: &Router, token: &str, project_id: &str, content_id: &str) {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/project-contents",
        Some(token),
        Some(json!({ "project_id": project_id, "content_id": content_id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "加入项目应成功: {envelope:?}");
}

async fn create_question(app: &Router, token: &str, body: Value) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/questions",
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建题目应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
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

async fn create_set_in_project(
    app: &Router,
    token: &str,
    title: &str,
    question_ids: &[String],
    project_id: Option<&str>,
) -> String {
    let mut body = json!({ "title": title, "question_ids": question_ids });
    if let Some(project_id) = project_id {
        body["project_id"] = json!(project_id);
    }
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/question-sets",
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建题组应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn project_random_pool_only_contains_linked_contents(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-project-pool@example.com").await;

    let project_a = create_project(&app, &token, "项目 A").await;
    let project_b = create_project(&app, &token, "项目 B").await;
    let content_a = create_content(&app, &token, "项目 A 知识点").await;
    let content_b = create_content(&app, &token, "项目 B 知识点").await;
    let content_other = create_content(&app, &token, "未关联知识点").await;
    link_content(&app, &token, &project_a, &content_a).await;
    link_content(&app, &token, &project_b, &content_b).await;

    create_question(
        &app,
        &token,
        single_choice_body("项目 A 题", vec![content_a.clone()]),
    )
    .await;
    create_question(
        &app,
        &token,
        single_choice_body("项目 B 题", vec![content_b.clone()]),
    )
    .await;
    create_question(
        &app,
        &token,
        single_choice_body("非项目题", vec![content_other]),
    )
    .await;

    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 10, "project_id": project_a }),
    )
    .await;
    let questions = started["questions"].as_array().unwrap();
    assert_eq!(questions.len(), 1, "项目 A 只能抽到自己的题");
    assert_eq!(questions[0]["stem"], "项目 A 题");

    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 10, "project_id": project_b }),
    )
    .await;
    let questions = started["questions"].as_array().unwrap();
    assert_eq!(questions.len(), 1, "项目 B 只能抽到自己的题");
    assert_eq!(questions[0]["stem"], "项目 B 题");

    // 非项目内容题目不会进入任何项目题池
    assert!(
        questions
            .iter()
            .all(|question| question["stem"] != "非项目题"),
        "非项目题不应进入项目题池: {questions:?}"
    );

    // project_id 为空时保持全局随机
    let started = start_practice(
        &app,
        &token,
        json!({ "mode": "random", "question_count": 10 }),
    )
    .await;
    let questions = started["questions"].as_array().unwrap();
    assert_eq!(questions.len(), 3, "全局随机应可抽到全部已审核题");
    let stems: Vec<&str> = questions
        .iter()
        .map(|question| question["stem"].as_str().unwrap())
        .collect();
    assert!(stems.contains(&"项目 A 题"));
    assert!(stems.contains(&"项目 B 题"));
    assert!(stems.contains(&"非项目题"));
}

#[sqlx::test]
async fn project_knowledge_point_requires_linked_content(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-project-point@example.com").await;

    let project = create_project(&app, &token, "知识点项目").await;
    let linked = create_content(&app, &token, "已关联知识点").await;
    let other = create_content(&app, &token, "未关联知识点").await;
    link_content(&app, &token, &project, &linked).await;

    create_question(
        &app,
        &token,
        single_choice_body("已关联题", vec![linked.clone()]),
    )
    .await;
    create_question(
        &app,
        &token,
        single_choice_body("未关联题", vec![other.clone()]),
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(&token),
        Some(json!({
            "mode": "knowledge_point",
            "content_id": other,
            "project_id": project,
            "question_count": 10
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "未关联内容应被拒绝"
    );
    assert_eq!(envelope.code, "VALIDATION_ERROR");

    let started = start_practice(
        &app,
        &token,
        json!({
            "mode": "knowledge_point",
            "content_id": linked,
            "project_id": project,
            "question_count": 10
        }),
    )
    .await;
    assert_eq!(started["questions"].as_array().unwrap().len(), 1);
    assert_eq!(started["questions"][0]["stem"], "已关联题");
}

#[sqlx::test]
async fn project_question_set_must_belong_to_project(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "practice-project-set@example.com").await;

    let project_a = create_project(&app, &token, "题组项目 A").await;
    let project_b = create_project(&app, &token, "题组项目 B").await;

    let question_id = create_question(&app, &token, single_choice_body("题组题", vec![])).await;
    let set_a = create_set_in_project(
        &app,
        &token,
        "项目 A 题组",
        std::slice::from_ref(&question_id),
        Some(&project_a),
    )
    .await;

    let started = start_practice(
        &app,
        &token,
        json!({
            "mode": "question_set",
            "question_set_id": set_a,
            "project_id": project_a
        }),
    )
    .await;
    assert_eq!(started["questions"].as_array().unwrap().len(), 1);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(&token),
        Some(json!({
            "mode": "question_set",
            "question_set_id": set_a,
            "project_id": project_b
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "跨项目题组应被拒绝"
    );
    assert_eq!(envelope.code, "VALIDATION_ERROR");

    // 不指定项目时题组仍是显式来源
    start_practice(
        &app,
        &token,
        json!({ "mode": "question_set", "question_set_id": set_a }),
    )
    .await;

    // custom 保持显式题目语义，不按项目内容过滤
    start_practice(
        &app,
        &token,
        json!({
            "mode": "custom",
            "question_ids": [question_id],
            "project_id": project_b
        }),
    )
    .await;
}
