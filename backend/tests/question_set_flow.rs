//! M08 Phase 2 集成测试：题组、主观题自评、限时测试与 LearningSession 关联。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use support::{register_user, send_json};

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

fn single_choice_body(stem: &str) -> Value {
    json!({
        "question_type": "single_choice",
        "stem": stem,
        "answer_payload": {"option_key": "A"},
        "options": [
            {"option_key": "A", "content": "正确", "is_correct": true},
            {"option_key": "B", "content": "错误", "is_correct": false}
        ]
    })
}

async fn create_set(app: &Router, token: &str, title: &str, ids: &[String]) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/question-sets",
        Some(token),
        Some(json!({ "title": title, "question_ids": ids })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建题组应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn question_set_crud_and_item_replacement(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "question-set@example.com").await;
    let q1 = create_question(&app, &token, single_choice_body("题目一")).await;
    let q2 = create_question(&app, &token, single_choice_body("题目二")).await;

    let set_id = create_set(&app, &token, "期末模拟卷", &[q1.clone(), q2.clone()]).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/question-sets/{set_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let detail = envelope.data.unwrap();
    assert_eq!(detail["title"], "期末模拟卷");
    assert_eq!(detail["items"].as_array().unwrap().len(), 2);
    assert_eq!(detail["items"][0]["question_id"], q1);
    assert_eq!(detail["items"][0]["sequence_no"], 1);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PUT,
        &format!("/api/v1/question-sets/{set_id}/items"),
        Some(&token),
        Some(json!({ "question_ids": [q2] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let detail = envelope.data.unwrap();
    assert_eq!(detail["items"].as_array().unwrap().len(), 1);
    assert_eq!(detail["items"][0]["question_id"], q2);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/question-sets",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let list = envelope.data.unwrap();
    assert_eq!(list["total"], 1);
    assert_eq!(list["items"][0]["item_count"], 1);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/question-sets/{set_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/question-sets/{set_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn subjective_question_flow_and_self_grading(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "subjective@example.com").await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/questions",
        Some(&token),
        Some(json!({
            "question_type": "short_answer",
            "stem": "解释极限的定义",
            "answer_payload": {"scoring_points": ["提到 ε-δ"]}
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "缺少参考答应 422");

    let question_id = create_question(
        &app,
        &token,
        json!({
            "question_type": "short_answer",
            "stem": "解释极限的定义",
            "answer_payload": {
                "reference_answer": "对任意 ε>0 存在 δ>0……",
                "scoring_points": ["提到 ε", "提到 δ"]
            }
        }),
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(&token),
        Some(json!({
            "mode": "custom",
            "question_ids": [question_id],
            "question_count": 1
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "开始主观题练习应成功: {envelope:?}");
    let started = envelope.data.unwrap();
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    assert_eq!(started["questions"][0]["question_type"], "short_answer");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/answers"),
        Some(&token),
        Some(json!({ "question_id": question_id, "answer": {"text": "ε-δ 定义……"} })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let submitted = envelope.data.unwrap();
    assert_eq!(submitted["requires_self_grading"], true);
    assert_eq!(submitted["score"], Value::Null);
    assert_eq!(submitted["graded_by"], Value::Null);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/answers/{question_id}/grade"),
        Some(&token),
        Some(json!({ "score": 0.7 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "自评应成功: {envelope:?}");
    let graded = envelope.data.unwrap();
    assert_eq!(graded["score"], 0.7);
    assert_eq!(graded["graded_by"], "self");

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
    let answer = result["answers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["question_id"] == question_id)
        .unwrap();
    assert_eq!(answer["score"], 0.7);
    assert_eq!(answer["graded_by"], "self");
    assert_eq!(answer["is_correct"], Value::Null);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/answers"),
        Some(&token),
        Some(json!({ "question_id": question_id, "answer": {"text": "重复提交"} })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn question_set_timed_practice_links_learning_session(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "timed@example.com").await;
    let q1 = create_question(&app, &token, single_choice_body("限时题一")).await;
    let q2 = create_question(&app, &token, single_choice_body("限时题二")).await;
    let set_id = create_set(&app, &token, "限时卷", &[q1, q2]).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/learning-sessions",
        Some(&token),
        Some(json!({
            "title": "限时练习活动",
            "started_at": "2026-12-01T09:00:00+08:00",
            "ended_at": "2026-12-01T10:00:00+08:00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建学习活动应成功: {envelope:?}");
    let learning_session_id = envelope.data.unwrap()["id"].as_str().unwrap().to_string();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(&token),
        Some(json!({
            "mode": "timed",
            "question_set_id": set_id,
            "time_limit_seconds": 60,
            "learning_session_id": learning_session_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "限时题组应可开始: {envelope:?}");
    let started = envelope.data.unwrap();
    let session_id = started["session"]["id"].as_str().unwrap().to_string();
    assert_eq!(started["session"]["question_set_id"], set_id);
    assert_eq!(started["session"]["time_limit_seconds"], 60);
    assert_eq!(
        started["session"]["learning_session_id"],
        learning_session_id
    );
    assert_eq!(started["questions"].as_array().unwrap().len(), 2);

    // 把开始时间推到两分钟前，模拟服务端超时
    sqlx::query(
        "UPDATE practice_sessions SET started_at = now() - interval '2 minutes' WHERE id = $1",
    )
    .bind(Uuid::parse_str(&session_id).unwrap())
    .execute(&pool)
    .await
    .unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/practice-sessions/{session_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["session"]["status"], "abandoned");

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/practice-sessions/{session_id}/submit"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "超时后交卷应 409");
}

#[sqlx::test]
async fn question_set_and_practice_are_owner_scoped(pool: PgPool) {
    let app = support::build_app(pool);
    let alice = register_user(&app, "phase2-alice@example.com").await;
    let bob = register_user(&app, "phase2-bob@example.com").await;
    let question = create_question(&app, &alice, single_choice_body("Alice 题")).await;
    let set_id = create_set(&app, &alice, "Alice 题组", &[question]).await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/question-sets/{set_id}"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/practice-sessions",
        Some(&bob),
        Some(json!({ "mode": "question_set", "question_set_id": set_id })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "越权题组应 404");
}
