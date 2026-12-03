//! M12 AI 分析集成测试：归属隔离、降级、结构校验、状态端点。
//!
//! ai-service 用本地 axum 桩服务顶替：只有走真实 HTTP 才能验证
//! 「reqwest → 信封反序列化 → 结构校验」这一段，mock 掉 AiClient 就测不到了。

mod support;

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use support::{register_user, send_json, send_raw};

const INTERNAL_TOKEN: &str = "test-internal-token";

// ==================== ai-service 桩 ====================

#[derive(Clone)]
struct StubCtx {
    captured: Arc<Mutex<Vec<CapturedRequest>>>,
    analyze_data: Value,
    analyze_status: StatusCode,
    status_data: Value,
}

#[derive(Debug, Clone)]
struct CapturedRequest {
    payload: Value,
    internal_token: Option<String>,
}

async fn stub_status(State(ctx): State<StubCtx>) -> Json<Value> {
    Json(json!({ "code": "200", "message": "success", "data": ctx.status_data }))
}

async fn stub_analyze(
    State(ctx): State<StubCtx>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    ctx.captured
        .lock()
        .expect("桩锁未中毒")
        .push(CapturedRequest {
            payload,
            internal_token: headers
                .get("x-internal-token")
                .and_then(|value| value.to_str().ok())
                .map(str::to_string),
        });

    if ctx.analyze_status != StatusCode::OK {
        return (
            ctx.analyze_status,
            Json(json!({
                "code": "AI_NOT_CONFIGURED",
                "message": "AI 模型未配置: 需要 LLM_BASE_URL / LLM_API_KEY / LLM_MODEL 三项",
                "data": null
            })),
        )
            .into_response();
    }

    Json(json!({ "code": "200", "message": "success", "data": ctx.analyze_data })).into_response()
}

/// 起一个本地 ai-service 桩，返回 (base_url, 捕获到的请求)
async fn spawn_stub(
    analyze_data: Value,
    status_data: Value,
) -> (String, Arc<Mutex<Vec<CapturedRequest>>>) {
    spawn_stub_with(analyze_data, status_data, StatusCode::OK).await
}

async fn spawn_stub_with(
    analyze_data: Value,
    status_data: Value,
    analyze_status: StatusCode,
) -> (String, Arc<Mutex<Vec<CapturedRequest>>>) {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let ctx = StubCtx {
        captured: Arc::clone(&captured),
        analyze_data,
        analyze_status,
        status_data,
    };

    let app = Router::new()
        .route("/internal/status", get(stub_status))
        .route("/internal/learning/analyze", post(stub_analyze))
        .with_state(ctx);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定随机端口");
    let addr = listener.local_addr().expect("读取本地地址");

    tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });

    (format!("http://{addr}"), captured)
}

fn analysis_data(analysis_type: &str) -> Value {
    json!({
        "analysis_type": analysis_type,
        "headline": "数学推进稳定，408 已停滞一周",
        "findings": [
            {"title": "极限练习", "detail": "完成 45 分钟极限计算", "evidence": ["11-24 数学 45 分钟"]}
        ],
        "problems": [
            {"title": "408 停滞", "detail": "区间内无 408 活动", "severity": "high", "evidence": ["tasks pending"]}
        ],
        "suggestions": [
            {"action": "明天做 408 第二章练习", "rationale": "已停滞一周", "priority": "high", "related": "408"}
        ],
        "data_note": null,
        "model": "deepseek-chat",
        "prompt_tokens": 120,
        "completion_tokens": 80
    })
}

fn ok_status() -> Value {
    json!({ "llm_configured": true, "model": "deepseek-chat" })
}

// ==================== 造数据助手 ====================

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

async fn create_content(app: &Router, token: &str, title: &str) {
    let (status, _) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/learning-contents",
        Some(token),
        Some(json!({ "content_type": "knowledge_point", "title": title })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建内容应成功");
}

async fn create_session(
    app: &Router,
    token: &str,
    project_id: Option<&str>,
    title: &str,
    summary: &str,
) -> String {
    let now = chrono::Utc::now();
    let start = (now - chrono::Duration::minutes(90)).to_rfc3339();
    let end = (now - chrono::Duration::minutes(15)).to_rfc3339();

    let mut body = json!({
        "title": title,
        "activity_type": "practice",
        "started_at": start,
        "ended_at": end,
        "summary": summary,
        "problems": "第 3 题卡住"
    });

    if let Some(project_id) = project_id {
        body["primary_project_id"] = json!(project_id);
    }

    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/learning-sessions",
        Some(token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建活动应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_evidence(app: &Router, token: &str, title: &str) {
    let (status, _) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/evidence",
        Some(token),
        Some(json!({
            "evidence_type": "note",
            "title": title,
            "description": "3 题计算错误，问题在等价无穷小替换"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建证据应成功");
}

async fn analyze(app: &Router, token: &str, body: Value) -> (StatusCode, Value) {
    send_raw(
        app,
        Method::POST,
        "/api/v1/ai/analysis",
        Some(token),
        Some(body),
    )
    .await
}

async fn get_json(app: &Router, token: Option<&str>, uri: &str) -> (StatusCode, Value) {
    send_raw(app, Method::GET, uri, token, None).await
}

// ==================== 用例 ====================

#[sqlx::test]
async fn analyze_only_sends_current_user_data(pool: PgPool) {
    let (base_url, captured) = spawn_stub(analysis_data("session_summary"), ok_status()).await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));

    let owner = register_user(&app, "ai-owner@example.com").await;
    let other = register_user(&app, "ai-other@example.com").await;

    let project_id = create_project(&app, &owner, "考研数学").await;
    create_content(&app, &owner, "数列的极限").await;
    create_session(&app, &owner, Some(&project_id), "极限练习", "完成 20 题").await;
    create_evidence(&app, &owner, "错题摘录").await;

    // 另一个用户的完整数据集：任何一个字段出现在提示词里都算越权
    create_project(&app, &other, "别人的项目").await;
    create_content(&app, &other, "别人的内容").await;
    create_session(&app, &other, None, "别人的活动", "别人的记录").await;

    let (status, _) = analyze(&app, &owner, json!({ "analysis_type": "session_summary" })).await;
    assert_eq!(status, StatusCode::OK);

    let captured = captured.lock().expect("桩锁未中毒");
    assert_eq!(captured.len(), 1, "应恰好调用一次模型");
    let payload = &captured[0].payload;

    assert_eq!(captured[0].internal_token.as_deref(), Some(INTERNAL_TOKEN));

    let text = payload.to_string();
    assert!(text.contains("考研数学"), "本人项目名应进入上下文");
    assert!(text.contains("数列的极限"), "本人内容应进入上下文");
    assert!(text.contains("极限练习"), "本人活动应进入上下文");
    assert!(text.contains("错题摘录"), "本人证据应进入上下文");
    assert!(!text.contains("别人的项目"), "他人项目名不得进入上下文");
    assert!(!text.contains("别人的内容"), "他人内容不得进入上下文");
    assert!(!text.contains("别人的记录"), "他人活动不得进入上下文");
}

#[sqlx::test]
async fn foreign_project_filter_returns_not_found(pool: PgPool) {
    let (base_url, captured) = spawn_stub(analysis_data("session_summary"), ok_status()).await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));

    let owner = register_user(&app, "ai-filter-owner@example.com").await;
    let other = register_user(&app, "ai-filter-other@example.com").await;

    create_session(&app, &owner, None, "自己的活动", "记录").await;
    let foreign_project = create_project(&app, &other, "别人的项目").await;

    let (status, body) = analyze(
        &app,
        &owner,
        json!({ "analysis_type": "session_summary", "project_id": foreign_project }),
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "NOT_FOUND");
    assert!(
        captured.lock().expect("桩锁未中毒").is_empty(),
        "越权请求不应触达模型"
    );
}

#[sqlx::test]
async fn empty_data_is_rejected_without_calling_model(pool: PgPool) {
    let (base_url, captured) = spawn_stub(analysis_data("session_summary"), ok_status()).await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-empty@example.com").await;

    let (status, body) = analyze(&app, &token, json!({ "analysis_type": "session_summary" })).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("没有可分析的数据")
    );
    assert!(
        captured.lock().expect("桩锁未中毒").is_empty(),
        "空数据不该白烧一次模型调用"
    );
}

#[sqlx::test]
async fn ai_unreachable_returns_502_but_core_endpoints_keep_working(pool: PgPool) {
    // 127.0.0.1:9 是 discard 端口，正常无监听 → 连接被拒
    let app = support::build_app_with_ai(pool, "http://127.0.0.1:9", Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-down@example.com").await;
    create_session(&app, &token, None, "活动", "记录").await;

    let (status, body) = analyze(&app, &token, json!({ "analysis_type": "session_summary" })).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["code"], "UPSTREAM_ERROR");

    // PRD §14.3：AI 挂掉不得影响核心功能
    let (projects_status, _) = get_json(&app, Some(&token), "/api/v1/projects").await;
    assert_eq!(projects_status, StatusCode::OK);

    let (sessions_status, _) = get_json(&app, Some(&token), "/api/v1/learning-sessions").await;
    assert_eq!(sessions_status, StatusCode::OK);
}

#[sqlx::test]
async fn model_not_configured_maps_to_503_not_502(pool: PgPool) {
    // 上游「能力未就绪」必须与「网关故障」区分：前者查配置，后者查网络。
    // 若一律 502，运维会去翻网关日志，而真正原因是一行缺失的 LLM_* 配置。
    let (base_url, _) = spawn_stub_with(
        Value::Null,
        json!({ "llm_configured": false, "model": null }),
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-not-configured@example.com").await;
    create_session(&app, &token, None, "活动", "记录").await;

    let (status, body) = analyze(&app, &token, json!({ "analysis_type": "session_summary" })).await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "SERVICE_UNAVAILABLE");
    assert!(body["message"].as_str().unwrap().contains("LLM_BASE_URL"));

    // 核心端点不受影响
    let (projects_status, _) = get_json(&app, Some(&token), "/api/v1/projects").await;
    assert_eq!(projects_status, StatusCode::OK);
}

#[sqlx::test]
async fn ai_output_with_extra_field_is_rejected(pool: PgPool) {
    let mut broken = analysis_data("session_summary");
    broken["confidence"] = json!(0.92);

    let (base_url, _) = spawn_stub(broken, ok_status()).await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-extra@example.com").await;
    create_session(&app, &token, None, "活动", "记录").await;

    let (status, body) = analyze(&app, &token, json!({ "analysis_type": "session_summary" })).await;

    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["code"], "UPSTREAM_ERROR");
}

#[sqlx::test]
async fn analysis_type_echo_mismatch_is_rejected(pool: PgPool) {
    // 桩故意回错类型：防止端点错配时用户拿到别的结论却以为是自己要的
    let (base_url, _) = spawn_stub(analysis_data("content_analysis"), ok_status()).await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-mismatch@example.com").await;
    create_session(&app, &token, None, "活动", "记录").await;

    let (status, body) = analyze(&app, &token, json!({ "analysis_type": "session_summary" })).await;

    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(body["message"].as_str().unwrap().contains("不一致"));
}

#[sqlx::test]
async fn unsupported_analysis_type_and_bad_period_are_422(pool: PgPool) {
    let (base_url, _) = spawn_stub(analysis_data("session_summary"), ok_status()).await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-invalid@example.com").await;
    create_session(&app, &token, None, "活动", "记录").await;

    let (status, body) = analyze(&app, &token, json!({ "analysis_type": "write_essay" })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("session_summary")
    );

    let (status, body) = analyze(
        &app,
        &token,
        json!({ "analysis_type": "session_summary", "period_days": 400 }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["message"].as_str().unwrap().contains("365"));
}

#[sqlx::test]
async fn response_carries_context_summary_and_generated_at(pool: PgPool) {
    let (base_url, _) = spawn_stub(analysis_data("next_steps"), ok_status()).await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-context@example.com").await;

    let project_id = create_project(&app, &token, "408").await;
    create_session(&app, &token, Some(&project_id), "线性表", "完成链表练习").await;
    create_evidence(&app, &token, "练习题结果").await;

    let (status, body) = analyze(&app, &token, json!({ "analysis_type": "next_steps" })).await;
    assert_eq!(status, StatusCode::OK);

    let data = &body["data"];
    assert_eq!(data["analysis_type"], "next_steps");
    assert_eq!(data["headline"], "数学推进稳定，408 已停滞一周");
    assert_eq!(data["model"], "deepseek-chat");
    assert!(data["generated_at"].as_str().unwrap().contains('T'));

    let context = &data["context"];
    assert_eq!(context["period_days"], 30);
    assert_eq!(context["session_count"], 1);
    assert!(context["total_minutes"].as_i64().unwrap() > 0);
    assert_eq!(context["content_count"], 0);
    assert_eq!(context["evidence_count"], 1);
    assert_eq!(context["truncated"], false);
    assert!(context["project_id"].is_null());

    // 建议必须原样带回，前端才有可展示的结构
    assert_eq!(data["suggestions"][0]["priority"], "high");
    assert_eq!(data["problems"][0]["severity"], "high");
}

#[sqlx::test]
async fn soft_deleted_session_is_excluded_from_context(pool: PgPool) {
    let (base_url, captured) = spawn_stub(analysis_data("session_summary"), ok_status()).await;
    let app = support::build_app_with_ai(pool, &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-softdelete@example.com").await;

    let session_id = create_session(&app, &token, None, "被删掉的活动", "不该出现在上下文").await;
    // 留一条内容，避免空数据校验提前拦掉这次分析
    create_content(&app, &token, "保留的内容").await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/learning-sessions/{session_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = analyze(&app, &token, json!({ "analysis_type": "session_summary" })).await;
    assert_eq!(status, StatusCode::OK);

    let captured = captured.lock().expect("桩锁未中毒");
    let text = captured[0].payload.to_string();

    assert!(text.contains("保留的内容"));
    assert!(!text.contains("被删掉的活动"), "软删活动不得进入上下文");
    assert!(!text.contains("不该出现在上下文"));
}

#[sqlx::test]
async fn status_reflects_configuration_and_downgrades_gracefully(pool: PgPool) {
    let (base_url, _) = spawn_stub(analysis_data("session_summary"), ok_status()).await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-status@example.com").await;

    let (status, body) = get_json(&app, Some(&token), "/api/v1/ai/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["available"], true);
    assert_eq!(body["data"]["model"], "deepseek-chat");
    assert!(body["data"]["reason"].is_null());

    // 模型未配置：状态端点仍 200，但要给出可展示的原因
    let (unconfigured_url, _) = spawn_stub(
        analysis_data("session_summary"),
        json!({ "llm_configured": false, "model": null }),
    )
    .await;
    let app = support::build_app_with_ai(pool.clone(), &unconfigured_url, Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-status-off@example.com").await;

    let (status, body) = get_json(&app, Some(&token), "/api/v1/ai/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["available"], false);
    assert!(
        body["data"]["reason"]
            .as_str()
            .unwrap()
            .contains("模型未配置")
    );

    // ai-service 不可达：同样 200，而不是把 502 抛给前端导致整页报错
    let app = support::build_app_with_ai(pool, "http://127.0.0.1:9", Some(INTERNAL_TOKEN));
    let token = register_user(&app, "ai-status-down@example.com").await;

    let (status, body) = get_json(&app, Some(&token), "/api/v1/ai/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["available"], false);
    assert!(body["data"]["reason"].as_str().unwrap().contains("不可用"));
}

#[sqlx::test]
async fn unauthenticated_requests_are_rejected(pool: PgPool) {
    let app = support::build_app(pool);

    let (status, body) = send_raw(
        &app,
        Method::POST,
        "/api/v1/ai/analysis",
        None,
        Some(json!({ "analysis_type": "session_summary" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body["request_id"].as_str().is_some_and(|id| !id.is_empty()));

    let (status, _) = get_json(&app, None, "/api/v1/ai/status").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
/// 为项目种一条覆盖目标/路线/阶段/任务/内容/活动/掌握/复习/成果的完整上下文。
/// 直接写库是为了让每个维度的字符串都可被唯一识别，泄漏断言才不会被同名数据混淆。
async fn seed_project_context(pool: &PgPool, owner_id: Uuid, project_id: Uuid, label: &str) {
    sqlx::query(
        "INSERT INTO project_goals (project_id, title, goal_type) VALUES ($1, $2, 'outcome')",
    )
    .bind(project_id)
    .bind(format!("{label}目标"))
    .execute(pool)
    .await
    .expect("插入项目目标");

    let roadmap_id: Uuid = sqlx::query_scalar(
        "INSERT INTO roadmaps (project_id, version, status, source, change_summary) \
         VALUES ($1, 1, 'active', 'user', $2) RETURNING id",
    )
    .bind(project_id)
    .bind(format!("{label}路线摘要"))
    .fetch_one(pool)
    .await
    .expect("插入路线");

    sqlx::query(
        "INSERT INTO stages (roadmap_id, name, description, sequence_no, status) \
         VALUES ($1, $2, $3, 1, 'active')",
    )
    .bind(roadmap_id)
    .bind(format!("{label}阶段"))
    .bind(format!("{label}阶段描述"))
    .execute(pool)
    .await
    .expect("插入阶段");

    let content_id: Uuid = sqlx::query_scalar(
        "INSERT INTO learning_contents (owner_id, content_type, title) \
         VALUES ($1, 'knowledge_point', $2) RETURNING id",
    )
    .bind(owner_id)
    .bind(format!("{label}内容"))
    .fetch_one(pool)
    .await
    .expect("插入内容");

    let project_content_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project_contents (project_id, content_id, target_mastery_level, current_status) \
         VALUES ($1, $2, 4, 'learning') RETURNING id",
    )
    .bind(project_id)
    .bind(content_id)
    .fetch_one(pool)
    .await
    .expect("插入项目内容");

    sqlx::query(
        "INSERT INTO mastery_assessments \
         (owner_id, project_content_id, recognized_level, assessment_method) \
         VALUES ($1, $2, 3, $3)",
    )
    .bind(owner_id)
    .bind(project_content_id)
    .bind(format!("{label}掌握方法"))
    .execute(pool)
    .await
    .expect("插入掌握评价");

    sqlx::query(
        "INSERT INTO review_items \
         (owner_id, project_content_id, content_id, scope_type, review_type, status, \
          next_review_at, algorithm_version) \
         VALUES ($1, $2, $3, 'project_content', 'spaced_repetition', 'active', \
                 now() + interval '2 days', 'v1')",
    )
    .bind(owner_id)
    .bind(project_content_id)
    .bind(content_id)
    .execute(pool)
    .await
    .expect("插入复习项");

    sqlx::query(
        "INSERT INTO artifacts (owner_id, project_id, title, artifact_type, description) \
         VALUES ($1, $2, $3, 'writing', $4)",
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(format!("{label}成果"))
    .bind(format!("{label}成果说明"))
    .execute(pool)
    .await
    .expect("插入成果");

    sqlx::query(
        "INSERT INTO learning_tasks (project_id, title, status, priority) \
         VALUES ($1, $2, 'todo', 3)",
    )
    .bind(project_id)
    .bind(format!("{label}任务"))
    .execute(pool)
    .await
    .expect("插入任务");

    let session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO learning_sessions \
         (owner_id, primary_project_id, title, activity_type, started_at, ended_at, \
          duration_minutes, summary) \
         VALUES ($1, $2, $3, 'practice', now() - interval '90 minutes', \
                 now() - interval '15 minutes', 45, $4) RETURNING id",
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(format!("{label}活动"))
    .bind(format!("{label}活动记录"))
    .fetch_one(pool)
    .await
    .expect("插入活动");

    sqlx::query(
        "INSERT INTO learning_evidence \
         (owner_id, session_id, evidence_type, title, description) \
         VALUES ($1, $2, 'note', $3, $4)",
    )
    .bind(owner_id)
    .bind(session_id)
    .bind(format!("{label}证据"))
    .bind(format!("{label}证据说明"))
    .execute(pool)
    .await
    .expect("插入证据");
}

#[sqlx::test]
async fn project_context_only_contains_requested_project(pool: PgPool) {
    let (base_url, captured) = spawn_stub(analysis_data("next_steps"), ok_status()).await;
    let app = support::build_app_with_ai(pool.clone(), &base_url, Some(INTERNAL_TOKEN));

    let owner = register_user(&app, "ai-project-scope@example.com").await;
    let other = register_user(&app, "ai-project-scope-other@example.com").await;

    let project_a = create_project(&app, &owner, "项目A").await;
    let project_b = create_project(&app, &owner, "项目B").await;
    let project_c = create_project(&app, &other, "项目C").await;

    let owner_id: Uuid = sqlx::query_scalar("SELECT owner_id FROM learning_projects WHERE id = $1")
        .bind(Uuid::parse_str(&project_a).expect("项目 ID 应为 UUID"))
        .fetch_one(&pool)
        .await
        .expect("读取项目 A 的 owner");
    let other_id: Uuid = sqlx::query_scalar("SELECT owner_id FROM learning_projects WHERE id = $1")
        .bind(Uuid::parse_str(&project_c).expect("项目 ID 应为 UUID"))
        .fetch_one(&pool)
        .await
        .expect("读取项目 C 的 owner");

    seed_project_context(
        &pool,
        owner_id,
        Uuid::parse_str(&project_a).expect("项目 ID 应为 UUID"),
        "A",
    )
    .await;
    seed_project_context(
        &pool,
        owner_id,
        Uuid::parse_str(&project_b).expect("项目 ID 应为 UUID"),
        "B",
    )
    .await;
    seed_project_context(
        &pool,
        other_id,
        Uuid::parse_str(&project_c).expect("项目 ID 应为 UUID"),
        "C",
    )
    .await;

    let (status, body) = analyze(
        &app,
        &owner,
        json!({ "analysis_type": "next_steps", "project_id": project_a }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "项目分析应成功: {body:?}");

    let captured = captured.lock().expect("桩锁未中毒");
    assert_eq!(captured.len(), 1);
    let payload = &captured[0].payload;
    let project = &payload["context"]["project"];

    assert_eq!(project["name"], "项目A");
    assert_eq!(project["goals"][0]["title"], "A目标");
    assert_eq!(project["roadmap"]["change_summary"], "A路线摘要");
    assert_eq!(project["stages"][0]["name"], "A阶段");
    assert_eq!(project["mastery"][0]["assessment_method"], "A掌握方法");
    assert_eq!(project["reviews"][0]["content_title"], "A内容");
    assert_eq!(project["artifacts"][0]["title"], "A成果");

    let text = payload.to_string();
    for expected in [
        "A目标",
        "A路线摘要",
        "A阶段",
        "A掌握方法",
        "A成果",
        "A任务",
        "A内容",
        "A活动",
        "A证据",
    ] {
        assert!(text.contains(expected), "项目 A 的 {expected} 应进入上下文");
    }

    // 同 owner 的其他项目与另一用户的项目都不得出现；证据也按 session 归属过滤
    for leaked in [
        "B目标",
        "B路线摘要",
        "B阶段",
        "B掌握方法",
        "B成果",
        "B任务",
        "B内容",
        "B活动",
        "B证据",
        "C目标",
        "C成果",
        "C证据",
    ] {
        assert!(!text.contains(leaked), "不得跨项目/跨用户泄漏 {leaked}");
    }
}
