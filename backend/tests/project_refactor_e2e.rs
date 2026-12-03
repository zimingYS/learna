//! 项目中心化重构端到端验收（Phase 5-05 / P7-01 核心链路）。
//!
//! 一条链路串起 ADR-032~035 的项目上下文：项目 → 目标 → 路线/阶段/任务 →
//! 项目内容 → TaskContent → 计划活动（项目上下文）→ 学习活动/证据 →
//! 掌握度 → 复习 → 成果 → 项目级只读视图，并验证跨用户隔离与归档/删除边界。
//!
//! 全部走真实 Router 与真实 PostgreSQL（`sqlx::test` 每例独立库），不 mock 数据库。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use support::{register_user, send_json, send_raw};

async fn post_ok(app: &Router, token: &str, uri: &str, body: Value) -> Value {
    let (status, envelope) =
        send_json::<Value>(app, Method::POST, uri, Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "POST {uri} 应成功: {envelope:?}");
    envelope.data.unwrap_or(Value::Null)
}

async fn put_ok(app: &Router, token: &str, uri: &str, body: Value) -> Value {
    let (status, envelope) =
        send_json::<Value>(app, Method::PUT, uri, Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "PUT {uri} 应成功: {envelope:?}");
    envelope.data.unwrap_or(Value::Null)
}

async fn get_ok(app: &Router, token: &str, uri: &str) -> Value {
    let (status, envelope) = send_json::<Value>(app, Method::GET, uri, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "GET {uri} 应成功: {envelope:?}");
    envelope.data.unwrap_or(Value::Null)
}

async fn create_project(app: &Router, token: &str, name: &str) -> String {
    post_ok(app, token, "/api/v1/projects", json!({ "name": name })).await["id"]
        .as_str()
        .expect("项目 id 应为字符串")
        .to_string()
}

async fn create_content(app: &Router, token: &str, title: &str) -> String {
    let item = post_ok(
        app,
        token,
        "/api/v1/learning-contents",
        json!({ "title": title, "content_type": "knowledge_point" }),
    )
    .await;
    item["item"]["id"]
        .as_str()
        .expect("内容 id 应为字符串")
        .to_string()
}

async fn attach_project_content(
    app: &Router,
    token: &str,
    project_id: &str,
    content_id: &str,
) -> String {
    post_ok(
        app,
        token,
        "/api/v1/project-contents",
        json!({
            "project_id": project_id,
            "content_id": content_id,
            "target_mastery_level": 2
        }),
    )
    .await["id"]
        .as_str()
        .expect("项目内容 id 应为字符串")
        .to_string()
}

async fn create_task(app: &Router, token: &str, project_id: &str, title: &str) -> String {
    post_ok(
        app,
        token,
        &format!("/api/v1/projects/{project_id}/tasks"),
        json!({ "title": title }),
    )
    .await["id"]
        .as_str()
        .expect("任务 id 应为字符串")
        .to_string()
}

#[sqlx::test]
async fn project_centered_refactor_end_to_end(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let owner = register_user(&app, "refactor-owner@example.com").await;
    let stranger = register_user(&app, "refactor-stranger@example.com").await;

    // 1. A 创建项目并激活（ADR-032 D-174：项目是唯一上下文来源）
    let project = create_project(&app, &owner, "项目中心化重构").await;
    let activated = post_ok(
        &app,
        &owner,
        &format!("/api/v1/projects/{project}/activate"),
        json!({}),
    )
    .await;
    assert_eq!(activated["status"], "active");

    // 2. A 创建学习目标、路线、阶段与任务
    let goal = post_ok(
        &app,
        &owner,
        &format!("/api/v1/projects/{project}/goals"),
        json!({ "title": "贯通项目上下文" }),
    )
    .await;
    assert_eq!(goal["status"], "active", "新目标应为 active");

    let roadmap = post_ok(
        &app,
        &owner,
        &format!("/api/v1/projects/{project}/roadmaps"),
        json!({ "change_summary": "初版路线" }),
    )
    .await;
    let roadmap_id = roadmap["id"].as_str().expect("路线 id").to_string();
    let stage = post_ok(
        &app,
        &owner,
        &format!("/api/v1/projects/{project}/roadmaps/{roadmap_id}/stages"),
        json!({ "name": "第一阶段" }),
    )
    .await;
    assert_eq!(stage["status"], "pending");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{project}/roadmaps/{roadmap_id}/confirm"),
        Some(&owner),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "确认路线应成功: {envelope:?}");
    assert_eq!(envelope.data.unwrap()["status"], "active");

    let task = create_task(&app, &owner, &project, "阅读项目中心化内容").await;

    // 3. A 创建学习内容并加入项目（project-contents）
    let content = create_content(&app, &owner, "项目中心化领域模型").await;
    let project_content = attach_project_content(&app, &owner, &project, &content).await;
    let link = get_ok(
        &app,
        &owner,
        &format!("/api/v1/project-contents/{project_content}"),
    )
    .await;
    assert_eq!(link["content_id"], content);
    assert_eq!(link["target_mastery_level"], 2);
    assert_eq!(link["current_status"], "not_started");

    // 4. 通过 TaskContent API 把内容关联到任务（ADR-033）
    let task_content = post_ok(
        &app,
        &owner,
        &format!("/api/v1/projects/{project}/tasks/{task}/contents"),
        json!({ "project_content_id": project_content, "relation_type": "required", "sequence_no": 1 }),
    )
    .await;
    assert_eq!(task_content["project_content_id"], project_content);
    assert_eq!(task_content["content_id"], content);
    let task_contents = get_ok(
        &app,
        &owner,
        &format!("/api/v1/projects/{project}/tasks/{task}/contents"),
    )
    .await;
    assert_eq!(task_contents["total"], 1);

    // 5. 创建计划活动：一条只给 task_id（服务端自动推导项目），
    //    一条显式同时给 task_id + project_id（必须一致，ADR-034 D-186）
    let auto_activity = post_ok(
        &app,
        &owner,
        "/api/v1/scheduled-activities",
        json!({
            "scheduled_date": "2026-12-05",
            "planned_minutes": 45,
            "activity_type": "task",
            "task_id": task
        }),
    )
    .await;
    assert_eq!(
        auto_activity["project_id"], project,
        "未显式传 project_id 时应由任务推导"
    );
    let auto_activity_id = auto_activity["id"].as_str().expect("活动 id").to_string();

    let explicit_activity = post_ok(
        &app,
        &owner,
        "/api/v1/scheduled-activities",
        json!({
            "scheduled_date": "2026-12-05",
            "planned_minutes": 30,
            "activity_type": "task",
            "task_id": task,
            "project_id": project
        }),
    )
    .await;
    assert_eq!(
        explicit_activity["project_id"], project,
        "显式 project_id 应与任务所属项目一致"
    );

    // 6. 创建 LearningSession，主要项目 + 内容 + 任务一次提交（ADR-034/035 事实侧）
    let session = post_ok(
        &app,
        &owner,
        "/api/v1/learning-sessions",
        json!({
            "title": "项目中心化学习",
            "started_at": "2026-12-05T09:00:00+08:00",
            "ended_at": "2026-12-05T10:00:00+08:00",
            "primary_project_id": project,
            "contents": [{"content_id": content, "contribution_type": "primary"}],
            "tasks": [{"task_id": task, "contribution_minutes": 60}]
        }),
    )
    .await;
    let session_id = session["id"].as_str().expect("学习活动 id").to_string();
    assert_eq!(session["primary_project_id"], project);
    assert_eq!(session["duration_minutes"], 60);
    let session_detail = get_ok(
        &app,
        &owner,
        &format!("/api/v1/learning-sessions/{session_id}"),
    )
    .await;
    assert_eq!(session_detail["contents"][0]["content_id"], content);
    assert_eq!(session_detail["tasks"][0]["task_id"], task);

    // 7. 计划活动与实际学习建立显式链接；链接不自动完成计划（ADR-035 D-193）
    let link_session = post_ok(
        &app,
        &owner,
        &format!("/api/v1/scheduled-activities/{auto_activity_id}/sessions"),
        json!({ "learning_session_id": session_id }),
    )
    .await;
    assert_eq!(link_session["primary_project_id"], project);
    let activity_after_link = get_ok(
        &app,
        &owner,
        &format!("/api/v1/scheduled-activities/{auto_activity_id}"),
    )
    .await;
    assert_eq!(
        activity_after_link["status"], "scheduled",
        "关联学习记录不得自动完成计划"
    );

    // 8. 创建学习证据，挂在真实学习活动上
    let evidence = post_ok(
        &app,
        &owner,
        "/api/v1/evidence",
        json!({
            "session_id": session_id,
            "evidence_type": "note",
            "title": "项目中心化学习笔记",
            "description": "记录项目内容、任务与学习活动的关联过程"
        }),
    )
    .await;
    assert_eq!(evidence["session_id"], session_id);

    // 9. 自评并确认（自评即用户自己的认定），再尝试系统评价
    let assessment = post_ok(
        &app,
        &owner,
        "/api/v1/mastery-assessments",
        json!({ "project_content_id": project_content, "self_level": 3 }),
    )
    .await;
    assert_eq!(assessment["self_level"], 3);
    assert_eq!(assessment["recognized_level"], 3);
    assert!(assessment["confirmed_at"].is_string(), "自评即确认");

    let state = get_ok(
        &app,
        &owner,
        &format!("/api/v1/project-contents/{project_content}"),
    )
    .await;
    assert_eq!(state["current_status"], "achieved", "认定达到目标即达标");

    // 系统评价依赖证据扫描；证据不足时仍返回 200（assessment 可为空），
    // 因此这里只断言调用成功，不伪造等级。
    let system_eval = post_ok(
        &app,
        &owner,
        "/api/v1/mastery-assessments/system-evaluations",
        json!({ "project_content_id": project_content }),
    )
    .await;
    assert!(
        system_eval["evidence_adequacy"].is_string(),
        "系统评价应返回证据充分程度"
    );

    // 10. 创建项目内容复习队列项并提交一次复习
    let review = post_ok(
        &app,
        &owner,
        "/api/v1/reviews",
        json!({ "project_content_id": project_content }),
    )
    .await;
    let review_id = review["id"].as_str().expect("复习项 id").to_string();
    assert_eq!(review["scope_type"], "project_content");
    assert_eq!(review["project_content_id"], project_content);
    assert_eq!(review["content_id"], content);

    let record = post_ok(
        &app,
        &owner,
        &format!("/api/v1/reviews/{review_id}/records"),
        json!({ "performance": "good", "user_feedback": "首次复习良好" }),
    )
    .await;
    assert_eq!(record["performance"], "good");
    let records = get_ok(
        &app,
        &owner,
        &format!("/api/v1/reviews/{review_id}/records"),
    )
    .await;
    assert_eq!(records["total"], 1);

    // 11. 创建实践成果并关联内容
    let artifact = post_ok(
        &app,
        &owner,
        "/api/v1/artifacts",
        json!({
            "project_id": project,
            "title": "项目中心化重构成果",
            "artifact_type": "code_project",
            "links": [
                {"link_type": "git_repo", "url": "https://github.com/demo/project-centered-refactor"}
            ]
        }),
    )
    .await;
    let artifact_id = artifact["id"].as_str().expect("成果 id").to_string();
    let artifact_contents = put_ok(
        &app,
        &owner,
        &format!("/api/v1/artifacts/{artifact_id}/contents"),
        json!({ "items": [{"content_id": content, "contribution": "primary"}] }),
    )
    .await;
    assert_eq!(artifact_contents["total"], 1);

    // 12. 项目级只读视图：内容 / 复习 / 活动 / 成果 / 分析都能看到
    let project_contents = get_ok(
        &app,
        &owner,
        &format!("/api/v1/project-contents?project_id={project}"),
    )
    .await;
    assert_eq!(project_contents["total"], 1);
    assert_eq!(project_contents["items"][0]["content_id"], content);

    let project_reviews = get_ok(
        &app,
        &owner,
        &format!("/api/v1/reviews?project_id={project}"),
    )
    .await;
    assert_eq!(project_reviews["total"], 1);
    assert_eq!(
        project_reviews["items"][0]["project_content_id"],
        project_content
    );

    let project_activities = get_ok(
        &app,
        &owner,
        &format!("/api/v1/scheduled-activities?from=2026-12-05&to=2026-12-05&project_id={project}"),
    )
    .await;
    let activity_items = project_activities["items"].as_array().expect("活动列表");
    assert_eq!(activity_items.len(), 2, "两条计划都带同一项目上下文");
    assert!(
        activity_items
            .iter()
            .all(|item| item["project_id"] == project),
        "项目过滤结果必须全部属于该项目"
    );

    let project_artifacts = get_ok(
        &app,
        &owner,
        &format!("/api/v1/artifacts?project_id={project}"),
    )
    .await;
    assert_eq!(project_artifacts["total"], 1);
    assert_eq!(project_artifacts["items"][0]["content_count"], 1);

    let analysis = get_ok(
        &app,
        &owner,
        &format!("/api/v1/analytics/projects/{project}?from=2026-12-01&to=2026-12-31"),
    )
    .await;
    assert_eq!(analysis["project"]["id"], project);
    assert_eq!(analysis["project"]["status"], "active");
    assert_eq!(analysis["summary"]["session_count"], 1);
    assert_eq!(analysis["summary"]["total_minutes"], 60);
    assert!(analysis["task_stats"]["total"].as_i64().unwrap() >= 1);
    assert!(analysis["stage_stats"]["total"].as_i64().unwrap() >= 1);

    let content_analysis = get_ok(
        &app,
        &owner,
        &format!("/api/v1/analytics/contents?project_id={project}"),
    )
    .await;
    assert!(
        content_analysis["summary"]["content_count"]
            .as_i64()
            .unwrap()
            >= 1
    );
    assert!(
        content_analysis["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["content_id"] == content)
    );

    // 13. 用户 B 访问 A 的项目资源：一律 404 或空结果，不泄漏存在性
    for uri in [
        format!("/api/v1/projects/{project}"),
        format!("/api/v1/project-contents?project_id={project}"),
        format!("/api/v1/analytics/projects/{project}"),
        format!("/api/v1/learning-sessions/{session_id}"),
        format!("/api/v1/reviews/{review_id}"),
        format!("/api/v1/artifacts/{artifact_id}"),
    ] {
        let (status, _) = send_json::<Value>(&app, Method::GET, &uri, Some(&stranger), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "越权 GET {uri} 应 404");
    }

    // 列表型端点按 owner 过滤，返回空而不是 404（不泄漏、也不误报）
    for uri in [
        format!("/api/v1/reviews?project_id={project}"),
        format!("/api/v1/artifacts?project_id={project}"),
        format!("/api/v1/scheduled-activities?from=2026-12-05&to=2026-12-05&project_id={project}"),
    ] {
        let data = get_ok(&app, &stranger, &uri).await;
        let total = data["total"]
            .as_i64()
            .or_else(|| data["items"].as_array().map(|items| items.len() as i64))
            .expect("列表应带 total 或 items");
        assert_eq!(total, 0, "他人项目 {uri} 不应返回数据");
    }

    // 14. 删除计划只删链接、不删学习记录（ADR-035 D-194）
    let (status, envelope) = send_raw(
        &app,
        Method::DELETE,
        &format!("/api/v1/scheduled-activities/{auto_activity_id}"),
        Some(&owner),
        None,
    )
    .await;
    assert!(
        status == StatusCode::OK || status == StatusCode::NO_CONTENT,
        "删除计划应成功: {status} {envelope:?}"
    );
    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/learning-sessions/{session_id}"),
        Some(&owner),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "删除计划不得删除学习记录");

    // 15. 归档项目后历史数据仍可读（ADR-032 D-175/D-178：归档 ≠ 删除）
    let archived = post_ok(
        &app,
        &owner,
        &format!("/api/v1/projects/{project}/archive"),
        json!({}),
    )
    .await;
    assert_eq!(archived["status"], "archived");
    assert!(archived["archived_at"].is_string());

    let historical_contents = get_ok(
        &app,
        &owner,
        &format!("/api/v1/project-contents?project_id={project}"),
    )
    .await;
    assert_eq!(historical_contents["total"], 1, "归档后项目内容仍可读");

    let historical_tasks = get_ok(&app, &owner, &format!("/api/v1/projects/{project}/tasks")).await;
    assert_eq!(historical_tasks["total"], 1, "归档后任务仍可读");

    let historical_analysis = get_ok(
        &app,
        &owner,
        &format!("/api/v1/analytics/projects/{project}?from=2026-12-01&to=2026-12-31"),
    )
    .await;
    assert_eq!(historical_analysis["project"]["status"], "archived");
    assert_eq!(historical_analysis["summary"]["session_count"], 1);
}
