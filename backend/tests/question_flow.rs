//! M08 题库集成测试：题型结构、版本化、审核状态机、归档与归属隔离。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use support::{register_user, send_json};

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

fn single_choice_body(stem: &str) -> Value {
    json!({
        "question_type": "single_choice",
        "stem": stem,
        "answer_payload": {"option_key": "B"},
        "options": [
            {"option_key": "A", "content": "错误项 1", "is_correct": false},
            {"option_key": "B", "content": "正确项", "is_correct": true},
            {"option_key": "C", "content": "错误项 2", "is_correct": false}
        ]
    })
}

#[sqlx::test]
async fn single_choice_crud_and_list_hides_answer(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "question-crud@example.com").await;

    let created = create_question(&app, &token, single_choice_body("以下哪个是质数？")).await;
    assert_eq!(created["question_type"], "single_choice");
    assert_eq!(created["review_status"], "approved");
    assert_eq!(created["version_no"], 1);
    assert_eq!(created["answer_payload"]["option_key"], "B");
    assert_eq!(created["options"].as_array().unwrap().len(), 3);

    let question_id = created["id"].as_str().unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/questions/{question_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["stem"], "以下哪个是质数？");

    let (status, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/questions", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["total"], 1);
    let item = &data["items"][0];
    assert_eq!(item["stem"], "以下哪个是质数？");
    assert!(
        item.get("answer_payload").is_none(),
        "列表不得下发答案: {item:?}"
    );
    assert!(item.get("analysis").is_none(), "列表不得下发解析: {item:?}");
}

#[sqlx::test]
async fn answer_payload_mismatch_is_validation_error(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "question-mismatch@example.com").await;

    let mut body = single_choice_body("答案与选项冲突");
    body["answer_payload"]["option_key"] = json!("A");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/questions",
        Some(&token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(envelope.code, "VALIDATION_ERROR");
    assert_eq!(envelope.data, None);
}

#[sqlx::test]
async fn subjective_type_is_open_in_phase2(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "question-subjective@example.com").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/questions",
        Some(&token),
        Some(json!({
            "question_type": "essay",
            "stem": "谈谈你对所有权的理解",
            "answer_payload": {
                "reference_answer": "……",
                "scoring_points": ["概念准确", "结合例子"]
            }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "主观题应可创建: {envelope:?}");
    assert_eq!(envelope.data.unwrap()["question_type"], "essay");
}

#[sqlx::test]
async fn update_appends_version_and_keeps_history(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "question-version@example.com").await;

    let mut body = single_choice_body("旧题干");
    body["review_status"] = json!("draft");
    let created = create_question(&app, &token, body).await;
    let question_id = created["id"].as_str().unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/questions/{question_id}"),
        Some(&token),
        Some(json!({ "stem": "新题干" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "修订应成功: {envelope:?}");
    let updated = envelope.data.unwrap();
    assert_eq!(updated["stem"], "新题干");
    assert_eq!(updated["version_no"], 2);

    // 只改难度不产生新版本
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/questions/{question_id}"),
        Some(&token),
        Some(json!({ "difficulty": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["version_no"], 2);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/questions/{question_id}/versions"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let versions = envelope.data.unwrap();
    assert_eq!(versions["total"], 2);
    assert_eq!(versions["items"][0]["version_no"], 2);
    assert_eq!(versions["items"][0]["stem"], "新题干");
    assert_eq!(versions["items"][1]["version_no"], 1);
    assert_eq!(versions["items"][1]["stem"], "旧题干");
}

#[sqlx::test]
async fn review_state_machine_enforces_transitions(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "question-review@example.com").await;

    let mut body = single_choice_body("待审核题");
    body["review_status"] = json!("draft");
    let created = create_question(&app, &token, body).await;
    let question_id = created["id"].as_str().unwrap();

    let path = format!("/api/v1/questions/{question_id}/review");
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &path,
        Some(&token),
        Some(json!({ "action": "submit" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["review_status"], "pending_review");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &path,
        Some(&token),
        Some(json!({ "action": "approve" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["review_status"], "approved");

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &path,
        Some(&token),
        Some(json!({ "action": "approve" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 驳回必须写理由
    let mut body = single_choice_body("另一道待审题");
    body["review_status"] = json!("draft");
    let created = create_question(&app, &token, body).await;
    let question_id = created["id"].as_str().unwrap();
    let path = format!("/api/v1/questions/{question_id}/review");

    send_json::<Value>(
        &app,
        Method::POST,
        &path,
        Some(&token),
        Some(json!({ "action": "submit" })),
    )
    .await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &path,
        Some(&token),
        Some(json!({ "action": "reject" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &path,
        Some(&token),
        Some(json!({ "action": "reject", "reason": "答案依据不足" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["review_status"], "rejected");
}

#[sqlx::test]
async fn archive_hides_question_from_default_list(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "question-archive@example.com").await;

    let created = create_question(&app, &token, single_choice_body("将被归档")).await;
    let question_id = created["id"].as_str().unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/questions/{question_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(envelope.data.unwrap()["archived_at"].is_string());

    let (_, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/questions", Some(&token), None).await;
    assert_eq!(envelope.data.unwrap()["total"], 0);

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/questions?include_archived=true",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["total"], 1);
}

#[sqlx::test]
async fn question_is_owner_scoped(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let owner = register_user(&app, "question-owner@example.com").await;
    let other = register_user(&app, "question-other@example.com").await;

    let created = create_question(&app, &owner, single_choice_body("私有题")).await;
    let question_id = created["id"].as_str().unwrap();

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/questions/{question_id}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/questions/{question_id}"),
        Some(&other),
        Some(json!({ "stem": "越权修订" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/questions/{question_id}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn knowledge_point_link_and_filter(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "question-knowledge@example.com").await;

    let first = create_content(&app, &token, "质数").await;
    let second = create_content(&app, &token, "合数").await;

    let mut body = single_choice_body("7 是质数吗？");
    body["knowledge_point_ids"] = json!([first, second]);
    let created = create_question(&app, &token, body).await;
    let question_id = created["id"].as_str().unwrap();
    assert_eq!(created["knowledge_points"].as_array().unwrap().len(), 2);
    assert_eq!(created["knowledge_points"][0]["is_primary"], true);

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/questions?content_id={second}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["total"], 1);

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/questions?content_id=00000000-0000-0000-0000-000000000000",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["total"], 0);

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/questions/{question_id}/versions"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test]
async fn wrong_question_manual_join_and_status(pool: sqlx::PgPool) {
    let app = support::build_app(pool);
    let owner = register_user(&app, "wrong-owner@example.com").await;
    let other = register_user(&app, "wrong-other@example.com").await;

    let created = create_question(&app, &owner, single_choice_body("手动加入错题")).await;
    let question_id = created["id"].as_str().unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/wrong-questions",
        Some(&owner),
        Some(json!({ "question_id": question_id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "手动加入应成功: {envelope:?}");
    let record = envelope.data.unwrap();
    let record_id = record["id"].as_str().unwrap().to_string();
    assert_eq!(record["status"], "active");
    assert_eq!(record["wrong_count"], 0);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/wrong-questions/{record_id}"),
        Some(&owner),
        Some(json!({ "status": "mastered" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["status"], "mastered");
    assert!(data["mastered_at"].is_string());

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/wrong-questions/{record_id}"),
        Some(&owner),
        Some(json!({ "status": "active" })),
    )
    .await;
    let data = envelope.data.unwrap();
    assert_eq!(data["status"], "active");
    assert_eq!(data["mastered_at"], Value::Null);

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/wrong-questions",
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/wrong-questions",
        Some(&owner),
        Some(json!({ "question_id": "00000000-0000-0000-0000-000000000000" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
