//! 项目创建与初始化后端能力集成测试：
//! 多最终成果、目标完成定义、任务→阶段目标关联。

mod support;

use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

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

async fn create_roadmap(app: &Router, token: &str, pid: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/roadmaps"),
        Some(token),
        Some(json!({ "source": "user" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建路线应成功");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_stage(app: &Router, token: &str, pid: &str, rid: &str, name: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/roadmaps/{rid}/stages"),
        Some(token),
        Some(json!({ "name": name })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建阶段应成功");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_goal(app: &Router, token: &str, pid: &str, body: Value) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/goals"),
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建目标应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn project_outcomes_support_multiple_and_sync_legacy_fields(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "outcomes@example.com").await;
    let pid = create_project(&app, &token, "28考研").await;

    let (status, first) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/outcomes"),
        Some(&token),
        Some(json!({
            "title": "考取目标院校计算机相关专业硕士",
            "outcome_type": "admission",
            "metadata": { "year": 2028, "school": "待确定" }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建第一个成果应成功: {first:?}");
    let first = first.data.unwrap();
    let first_id = first["id"].as_str().unwrap().to_string();
    assert_eq!(first["title"], "考取目标院校计算机相关专业硕士");

    let (status, second) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/outcomes"),
        Some(&token),
        Some(json!({ "title": "初试达到 380 分", "outcome_type": "score" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建第二个成果应成功: {second:?}");

    let (status, list) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{pid}/outcomes"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = list.data.unwrap()["items"].as_array().cloned().unwrap();
    assert_eq!(items.len(), 2, "项目应有两个最终成果");

    // 兼容字段：第一条成果同步到项目 outcome_title
    let (_, project) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{pid}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(
        project.data.unwrap()["outcome_title"],
        "考取目标院校计算机相关专业硕士"
    );

    // 更新第一条
    let (status, updated) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/projects/{pid}/outcomes/{first_id}"),
        Some(&token),
        Some(json!({ "title": "考取 A 校计算机专硕" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated.data.unwrap()["title"], "考取 A 校计算机专硕");

    // 删除第一条后，兼容字段应同步为第二条
    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/projects/{pid}/outcomes/{first_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (_, project) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{pid}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(project.data.unwrap()["outcome_title"], "初试达到 380 分");
}

#[sqlx::test]
async fn goal_target_definition_is_validated_and_returned(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "goal-definition@example.com").await;
    let pid = create_project(&app, &token, "目标定义").await;
    let rid = create_roadmap(&app, &token, &pid).await;
    let stage_id = create_stage(&app, &token, &pid, &rid, "基础阶段").await;

    let definition = json!({
        "expected_result": "系统掌握高等数学基础",
        "completion_criteria": ["完成知识学习", "完成练习", "通过阶段测试"],
        "evidence_required": true
    });
    let gid = create_goal(
        &app,
        &token,
        &pid,
        json!({
            "title": "建立高等数学知识体系",
            "stage_id": stage_id,
            "goal_type": "performance",
            "target_definition": definition
        }),
    )
    .await;

    let (status, goal) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{pid}/goals/{gid}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let data = goal.data.unwrap();
    assert_eq!(
        data["target_definition"]["expected_result"],
        "系统掌握高等数学基础"
    );
    assert_eq!(
        data["target_definition"]["completion_criteria"]
            .as_array()
            .unwrap()
            .len(),
        3
    );

    // 未知字段拒绝，避免拼写错误静默丢失
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/goals"),
        Some(&token),
        Some(json!({
            "title": "非法定义",
            "stage_id": stage_id,
            "target_definition": { "unknown_field": true }
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "未知字段应 422: {envelope:?}"
    );

    // 完成条件必须是字符串数组
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/goals"),
        Some(&token),
        Some(json!({
            "title": "非法完成条件",
            "stage_id": stage_id,
            "target_definition": { "completion_criteria": [1, 2] }
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "非字符串完成条件应 422: {envelope:?}"
    );
}

#[sqlx::test]
async fn task_goal_link_is_validated_and_filterable(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "task-goal@example.com").await;
    let pid = create_project(&app, &token, "任务目标").await;
    let rid = create_roadmap(&app, &token, &pid).await;
    let stage_a = create_stage(&app, &token, &pid, &rid, "阶段 A").await;
    let stage_b = create_stage(&app, &token, &pid, &rid, "阶段 B").await;

    let goal_id = create_goal(
        &app,
        &token,
        &pid,
        json!({ "title": "阶段 A 目标", "stage_id": stage_a }),
    )
    .await;

    // 创建任务：显式 stage + goal
    let (status, task) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/tasks"),
        Some(&token),
        Some(json!({
            "title": "学习极限基本概念",
            "stage_id": stage_a,
            "goal_id": goal_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建任务应成功: {task:?}");
    let task_data = task.data.unwrap();
    assert_eq!(task_data["goal_id"], goal_id);
    let task_id = task_data["id"].as_str().unwrap().to_string();

    // 按 goal_id 过滤
    let (status, list) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{pid}/tasks?page=1&page_size=50&goal_id={goal_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = list.data.unwrap()["items"].as_array().cloned().unwrap();
    assert!(items.iter().any(|item| item["id"] == task_id));

    // 缺省 stage 时从目标继承阶段
    let (status, inherited) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/tasks"),
        Some(&token),
        Some(json!({ "title": "继承阶段任务", "goal_id": goal_id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "缺省阶段应成功: {inherited:?}");
    assert_eq!(inherited.data.unwrap()["stage_id"], stage_a);

    // 阶段与目标不一致 → 422
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/tasks"),
        Some(&token),
        Some(json!({
            "title": "跨阶段任务",
            "stage_id": stage_b,
            "goal_id": goal_id
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "阶段不一致应 422: {envelope:?}"
    );

    // 可清空 goal_id
    let (status, cleared) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/projects/{pid}/tasks/{task_id}"),
        Some(&token),
        Some(json!({ "goal_id": null })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(cleared.data.unwrap()["goal_id"].is_null());
}

#[sqlx::test]
async fn stage_plan_fields_and_milestone_goal_link(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "stage-plan@example.com").await;
    let pid = create_project(&app, &token, "阶段计划").await;
    let rid = create_roadmap(&app, &token, &pid).await;
    let stage_a = create_stage(&app, &token, &pid, &rid, "阶段 A").await;
    let stage_b = create_stage(&app, &token, &pid, &rid, "阶段 B").await;

    let (status, stage) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/roadmaps/{rid}/stages"),
        Some(&token),
        Some(json!({
            "name": "带日期的阶段",
            "planned_start_at": "2026-09-01T00:00:00Z",
            "planned_end_at": "2026-10-01T00:00:00Z",
            "planned_duration_minutes": 43200,
            "completion_rule": {"draft": "完成基础学习"}
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建带计划的阶段应成功: {stage:?}");
    let stage_data = stage.data.unwrap();
    assert_eq!(stage_data["planned_duration_minutes"], 43200);
    let plan_stage_id = stage_data["id"].as_str().unwrap().to_string();

    let (status, updated) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/projects/{pid}/roadmaps/{rid}/stages/{plan_stage_id}"),
        Some(&token),
        Some(json!({"planned_duration_minutes": 120, "completion_rule": {"draft": "更新"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated.data.unwrap()["planned_duration_minutes"], 120);

    let goal_id = create_goal(
        &app,
        &token,
        &pid,
        json!({"title": "阶段目标", "stage_id": stage_a}),
    )
    .await;

    let (status, milestone) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/milestones"),
        Some(&token),
        Some(json!({"stage_id": stage_a, "goal_id": goal_id, "title": "关键里程碑"})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "里程碑关联目标应成功: {milestone:?}"
    );
    assert_eq!(milestone.data.unwrap()["goal_id"], goal_id);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/milestones"),
        Some(&token),
        Some(json!({"stage_id": stage_b, "goal_id": goal_id, "title": "跨阶段里程碑"})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "跨阶段里程碑应 422"
    );
}

#[sqlx::test]
async fn goal_contents_link_and_unlink_global_content(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "goal-content@example.com").await;
    let pid = create_project(&app, &token, "目标内容").await;
    let rid = create_roadmap(&app, &token, &pid).await;
    let stage_id = create_stage(&app, &token, &pid, &rid, "阶段").await;
    let goal_id = create_goal(
        &app,
        &token,
        &pid,
        json!({"title": "目标", "stage_id": stage_id}),
    )
    .await;

    let (status, content) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/learning-contents",
        Some(&token),
        Some(json!({"title": "函数与极限", "content_type": "knowledge_point"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建学习内容应成功: {content:?}");
    let content_id = content.data.unwrap()["item"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, linked) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/projects/{pid}/goals/{goal_id}/contents"),
        Some(&token),
        Some(json!({"content_id": content_id})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "关联目标内容应成功: {linked:?}");
    assert_eq!(linked.data.unwrap()["title"], "函数与极限");

    let (status, list) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{pid}/goals/{goal_id}/contents"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.data.unwrap()["items"].as_array().unwrap().len(), 1);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/projects/{pid}/goals/{goal_id}/contents/{content_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (_, list) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{pid}/goals/{goal_id}/contents"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(list.data.unwrap()["items"].as_array().unwrap().len(), 0);
}

#[sqlx::test]
async fn setup_progress_persists_per_project(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "setup-progress@example.com").await;
    let pid = create_project(&app, &token, "初始化进度").await;

    let (status, initial) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{pid}/setup-progress"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let initial = initial.data.unwrap();
    assert_eq!(initial["current_step"], "outcome");
    assert!(initial["updated_at"].is_null());

    let (status, saved) = send_json::<Value>(
        &app,
        Method::PUT,
        &format!("/api/v1/projects/{pid}/setup-progress"),
        Some(&token),
        Some(json!({
            "current_step": "stage-goals",
            "completed_steps": ["outcome", "planning"],
            "skipped_steps": []
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "保存初始化进度应成功: {saved:?}");
    assert_eq!(saved.data.unwrap()["current_step"], "stage-goals");

    let (_, reread) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/projects/{pid}/setup-progress"),
        Some(&token),
        None,
    )
    .await;
    let reread = reread.data.unwrap();
    assert_eq!(reread["current_step"], "stage-goals");
    assert_eq!(reread["completed_steps"].as_array().unwrap().len(), 2);
}
