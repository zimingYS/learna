//! M06 掌握度评价集成测试：首次认定、只追加历史、状态联动、归属隔离与证据守卫。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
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
    assert_eq!(status, StatusCode::OK, "创建项目应成功");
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
    assert_eq!(status, StatusCode::OK, "创建内容应成功");
    envelope.data.unwrap()["item"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

/// 把内容加入项目；`target` 为 `None` 时不传目标等级（＝未设目标）
async fn link_content(
    app: &Router,
    token: &str,
    project_id: &str,
    content_id: &str,
    target: Option<i16>,
) -> Value {
    let mut body = json!({ "project_id": project_id, "content_id": content_id });
    if let Some(target) = target {
        body["target_mastery_level"] = json!(target);
    }

    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/project-contents",
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "加入项目应成功: {envelope:?}");
    envelope.data.unwrap()
}

async fn assess(app: &Router, token: &str, body: Value) -> (StatusCode, Value) {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/mastery-assessments",
        Some(token),
        Some(body),
    )
    .await;

    (status, envelope.data.unwrap_or(Value::Null))
}

/// 自评一次（成功路径）
async fn assess_ok(app: &Router, token: &str, project_content_id: &str, level: i16) -> Value {
    let (status, data) = assess(
        app,
        token,
        json!({ "project_content_id": project_content_id, "self_level": level }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "自评应成功: {data:?}");
    data
}

async fn content_state(app: &Router, token: &str, project_content_id: &str) -> Value {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::GET,
        &format!("/api/v1/project-contents/{project_content_id}"),
        Some(token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    envelope.data.unwrap()
}

async fn user_id(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .expect("测试用户应存在")
}

/// 首次评价：认定等级采用自评，系统等级为空，且该行本身就是一次「已确认」的认定
#[sqlx::test]
async fn first_assessment_adopts_self_level(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-first@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "数列的极限").await;
    let link = link_content(&app, &token, &project, &content, Some(4)).await;
    let link_id = link["id"].as_str().unwrap();

    let assessment = assess_ok(&app, &token, link_id, 3).await;

    assert_eq!(assessment["self_level"], 3);
    assert_eq!(
        assessment["system_level"],
        Value::Null,
        "阶段一没有系统评价"
    );
    assert_eq!(
        assessment["recognized_level"], 3,
        "首次认定采用自评（PRD §7.2）"
    );
    assert_eq!(assessment["assessment_method"], "self_report");
    assert_eq!(
        assessment["disagreement_status"],
        Value::Null,
        "没有系统评价即未比较，不能写成 none"
    );
    assert!(
        assessment["confirmed_at"].is_string(),
        "自评即用户自己的认定"
    );
}

#[sqlx::test]
async fn reaching_target_marks_content_achieved(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-achieve@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "等价无穷小").await;
    let link_id = link_content(&app, &token, &project, &content, Some(3)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    assess_ok(&app, &token, &link_id, 3).await;

    let state = content_state(&app, &token, &link_id).await;
    assert_eq!(state["current_status"], "achieved", "认定达到目标即达标");
    assert!(state["achieved_at"].is_string(), "达标时间必须写入");
}

#[sqlx::test]
async fn below_target_keeps_status_unchanged(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-below@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "中值定理").await;
    let link_id = link_content(&app, &token, &project, &content, Some(4)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    assess_ok(&app, &token, &link_id, 3).await;

    let state = content_state(&app, &token, &link_id).await;
    assert_eq!(state["current_status"], "not_started");
    assert_eq!(state["achieved_at"], Value::Null);
}

/// 未设目标掌握等级：任何自评都不自动达标，只有用户显式宣告才行（M06 §6）
#[sqlx::test]
async fn no_target_never_infers_achievement(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-notarget@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "夹逼准则").await;
    let link = link_content(&app, &token, &project, &content, None).await;
    let link_id = link["id"].as_str().unwrap();

    assert_eq!(
        link["target_mastery_level"],
        Value::Null,
        "不传目标时必须是 null，而不是 L0"
    );

    assess_ok(&app, &token, link_id, 4).await;
    let state = content_state(&app, &token, link_id).await;
    assert_eq!(state["current_status"], "not_started", "无目标不得推断达标");

    let (status, data) = assess(
        &app,
        &token,
        json!({
            "project_content_id": link_id,
            "self_level": 4,
            "declare_achieved": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "显式宣告应成功: {data:?}");

    let state = content_state(&app, &token, link_id).await;
    assert_eq!(state["current_status"], "achieved");
}

#[sqlx::test]
async fn explicit_achievement_is_rejected_when_target_exists(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-declare@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "洛必达法则").await;
    let link_id = link_content(&app, &token, &project, &content, Some(4)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _) = assess(
        &app,
        &token,
        json!({
            "project_content_id": link_id,
            "self_level": 2,
            "declare_achieved": true
        }),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "设了目标就不能绕过等级直接置达标"
    );
}

/// 再评一次是追加而不是覆盖：旧行原样保留，最新一行才是当前认定
#[sqlx::test]
async fn reassessment_appends_history(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-history@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "定积分").await;
    let link_id = link_content(&app, &token, &project, &content, Some(4)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    let first = assess_ok(&app, &token, &link_id, 1).await;
    let second = assess_ok(&app, &token, &link_id, 3).await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/mastery-assessments?project_content_id={link_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    let items = data["items"].as_array().unwrap();

    assert_eq!(data["total"], 2, "两次评价两条历史");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["id"], second["id"], "最新一条排在最前");
    assert_eq!(items[1]["id"], first["id"], "旧行不被覆盖");
    assert_eq!(items[1]["recognized_level"], 1, "历史行的等级保持原值");
}

#[sqlx::test]
async fn history_filters_by_content_and_project(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-filter@example.com").await;

    let math = create_project(&app, &token, "考研数学").await;
    let english = create_project(&app, &token, "考研英语").await;
    let limit_content = create_content(&app, &token, "极限").await;
    let words = create_content(&app, &token, "长难句").await;

    let math_link = link_content(&app, &token, &math, &limit_content, Some(3)).await;
    let math_words = link_content(&app, &token, &math, &words, Some(3)).await;
    let english_link = link_content(&app, &token, &english, &limit_content, Some(3)).await;

    for (link, level) in [
        (math_link["id"].as_str().unwrap(), 2),
        (math_words["id"].as_str().unwrap(), 1),
        (english_link["id"].as_str().unwrap(), 4),
    ] {
        assess_ok(&app, &token, link, level).await;
    }

    let count = |data: &Value| data["total"].as_i64().unwrap();

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/mastery-assessments?project_id={math}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(
        count(envelope.data.as_ref().unwrap()),
        2,
        "按项目只看该项目两条"
    );

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/mastery-assessments?content_id={limit_content}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(
        count(envelope.data.as_ref().unwrap()),
        2,
        "同一内容在两个项目里的评价互不覆盖，按内容应看到两条"
    );

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!(
            "/api/v1/mastery-assessments?project_content_id={}",
            math_link["id"].as_str().unwrap()
        ),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(count(envelope.data.as_ref().unwrap()), 1);
}

#[sqlx::test]
async fn reason_and_evidence_are_recorded_and_returned(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-evidence@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "泰勒展开").await;
    let link_id = link_content(&app, &token, &project, &content, Some(4)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/evidence",
        Some(&token),
        Some(json!({
            "evidence_type": "test_result",
            "title": "单元测",
            "description": "20 题错 3 题"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let evidence_id = envelope.data.unwrap()["id"].as_str().unwrap().to_string();

    let (status, data) = assess(
        &app,
        &token,
        json!({
            "project_content_id": link_id,
            "self_level": 2,
            "assessment_reason": "  能套公式，但换元后经常漏项  ",
            "evidence_ids": [evidence_id]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{data:?}");
    assert_eq!(assessment_reason(&data), "能套公式，但换元后经常漏项");
    assert_eq!(data["evidence"].as_array().unwrap().len(), 1);

    let id = data["id"].as_str().unwrap();
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/mastery-assessments/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let detail = envelope.data.unwrap();
    assert_eq!(detail["evidence"][0]["title"], "单元测");
}

fn assessment_reason(data: &Value) -> &str {
    data["assessment_reason"].as_str().unwrap_or_default()
}

#[sqlx::test]
async fn foreign_content_and_evidence_are_not_reachable(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let owner = register_user(&app, "mastery-owner@example.com").await;
    let other = register_user(&app, "mastery-other@example.com").await;

    let project = create_project(&app, &owner, "考研数学").await;
    let content = create_content(&app, &owner, "反常积分").await;
    let link_id = link_content(&app, &owner, &project, &content, Some(3)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _) = assess(
        &app,
        &other,
        json!({ "project_content_id": link_id, "self_level": 3 }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "他人关联不可评价");

    let assessment = assess_ok(&app, &owner, &link_id, 2).await;
    let id = assessment["id"].as_str().unwrap();
    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/mastery-assessments/{id}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "他人评价不可读");

    // 他人的证据不能被挂到自己的评价上
    let (_, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/evidence",
        Some(&other),
        Some(json!({ "evidence_type": "note", "description": "他人的笔记" })),
    )
    .await;
    let foreign_evidence = envelope.data.unwrap()["id"].as_str().unwrap().to_string();

    let (status, _) = assess(
        &app,
        &owner,
        json!({
            "project_content_id": link_id,
            "self_level": 3,
            "evidence_ids": [foreign_evidence]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "他人证据不可引用");
}

#[sqlx::test]
async fn level_and_write_protected_fields_are_guarded(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-guard@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "无穷级数").await;
    let link_id = link_content(&app, &token, &project, &content, Some(3)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _) = assess(
        &app,
        &token,
        json!({ "project_content_id": link_id, "self_level": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "等级越界");

    // 系统评价不可由客户端提交：要的是统一信封的 422，而不是 axum 的纯文本拒绝
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/mastery-assessments",
        Some(&token),
        Some(json!({
            "project_content_id": link_id,
            "self_level": 2,
            "system_level": 4
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(envelope.code, "VALIDATION_ERROR");
    assert!(
        envelope.message.contains("system_level"),
        "错误信息应点名字段: {}",
        envelope.message
    );
}

/// 阶段一没有系统评价，因此任何真实行都不能被「确认」
#[sqlx::test]
async fn confirm_requires_a_system_assessment(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-confirm-none@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "二重积分").await;
    let link_id = link_content(&app, &token, &project, &content, Some(3)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    let assessment = assess_ok(&app, &token, &link_id, 2).await;
    let id = assessment["id"].as_str().unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/mastery-assessments/{id}/confirm"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(envelope.message.contains("系统评价"));
}

/// 确认系统评价：追加认定行、原建议行标记已消费、重复确认 409
#[sqlx::test]
async fn confirm_appends_recognized_row_and_marks_source(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-confirm@example.com").await;
    let owner_id = user_id(&pool, "mastery-confirm@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "向量代数").await;
    let link_id = link_content(&app, &token, &project, &content, Some(3)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    assess_ok(&app, &token, &link_id, 1).await;

    // 阶段二才会由算法写入系统评价行；这里直接造出那一刻的状态来验证确认流程
    let system_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO mastery_assessments (
            id, owner_id, project_content_id, self_level, system_level,
            recognized_level, assessment_reason, assessment_method
        ) VALUES ($1, $2, $3, 1, 4, 1, '算法建议 L4', 'rule:v1')
        "#,
    )
    .bind(system_id)
    .bind(owner_id)
    .bind(link_id.parse::<Uuid>().unwrap())
    .execute(&pool)
    .await
    .expect("插入系统评价行");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/mastery-assessments/{system_id}/confirm"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{envelope:?}");
    let confirmed = envelope.data.unwrap();

    assert_eq!(confirmed["recognized_level"], 4, "确认后认定等级采用系统值");
    assert_eq!(confirmed["system_level"], 4);
    assert_eq!(confirmed["assessment_method"], "user_confirm");
    assert!(confirmed["confirmed_at"].is_string());
    assert_eq!(
        confirmed["self_level"], 1,
        "用户自评不被系统评价覆盖，分歧如实保留"
    );
    assert_eq!(
        confirmed["assessment_reason"], "算法建议 L4",
        "理由随认定行延续"
    );

    let state = content_state(&app, &token, &link_id).await;
    assert_eq!(
        state["current_status"], "achieved",
        "认定达到目标即联动达标"
    );

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/mastery-assessments/{system_id}/confirm"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "同一条建议不能重复确认");
}

/// 认定回落到目标以下时退回 learning，但 `achieved_at` 保留为「曾经达成」的事实
#[sqlx::test]
async fn falling_below_target_reverts_to_learning(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-revert@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "无穷小比较").await;
    let link_id = link_content(&app, &token, &project, &content, Some(2)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    assess_ok(&app, &token, &link_id, 3).await;
    let achieved = content_state(&app, &token, &link_id).await;
    assert_eq!(achieved["current_status"], "achieved");
    let achieved_at = achieved["achieved_at"].as_str().unwrap().to_string();

    assess_ok(&app, &token, &link_id, 1).await;
    let reverted = content_state(&app, &token, &link_id).await;

    assert_eq!(
        reverted["current_status"], "learning",
        "认定低于目标应退出达成"
    );
    assert_eq!(
        reverted["achieved_at"], achieved_at,
        "曾经达成是事实，不被抹掉（ERD §5.4 CHECK 注释）"
    );
}

/// 用户显式放弃的内容，不被后续评价的自动判定翻回来
#[sqlx::test]
async fn waived_is_not_overwritten(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-waived@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "差分方程").await;
    let link_id = link_content(&app, &token, &project, &content, Some(1)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/project-contents/{link_id}"),
        Some(&token),
        Some(json!({ "current_status": "waived" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    assess_ok(&app, &token, &link_id, 4).await;

    let state = content_state(&app, &token, &link_id).await;
    assert_eq!(state["current_status"], "waived", "用户放弃是显式意志");
}

#[sqlx::test]
async fn unauthenticated_requests_are_rejected(pool: PgPool) {
    let app = support::build_app(pool);
    let (status, _) =
        send_json::<Value>(&app, Method::GET, "/api/v1/mastery-assessments", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// 目标等级可以被清除（三态 PATCH 的 null 分支），清除后不再自动达标
#[sqlx::test]
async fn target_level_can_be_cleared(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "mastery-target@example.com").await;

    let project = create_project(&app, &token, "考研数学").await;
    let content = create_content(&app, &token, "连续与间断").await;
    let link_id = link_content(&app, &token, &project, &content, Some(2)).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/project-contents/{link_id}"),
        Some(&token),
        Some(json!({ "target_mastery_level": null })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        envelope.data.unwrap()["target_mastery_level"],
        Value::Null,
        "显式 null 应清除目标"
    );

    assess_ok(&app, &token, &link_id, 4).await;
    let state = content_state(&app, &token, &link_id).await;
    assert_eq!(state["current_status"], "not_started", "无目标不推断达标");
}
