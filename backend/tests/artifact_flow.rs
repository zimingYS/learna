//! M09 实践成果集成测试：创建/更新/删除、链接校验、技能点关联与归属隔离。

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
    assert_eq!(status, StatusCode::OK, "创建项目应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_content(app: &Router, token: &str, title: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/learning-contents",
        Some(token),
        Some(json!({ "content_type": "skill_point", "title": title })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建技能点应成功: {envelope:?}");
    envelope.data.unwrap()["item"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn create_artifact(
    app: &Router,
    token: &str,
    project_id: &str,
    title: &str,
    artifact_type: &str,
) -> Value {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/artifacts",
        Some(token),
        Some(json!({
            "project_id": project_id,
            "title": title,
            "artifact_type": artifact_type,
            "links": [
                {"link_type": "git_repo", "url": "https://github.com/demo/repo", "title": "仓库"}
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建成果应成功: {envelope:?}");
    envelope.data.unwrap()
}

#[sqlx::test]
async fn create_and_fetch_artifact_with_links(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "artifact-create@example.com").await;
    let project = create_project(&app, &token, "实践项目").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/artifacts",
        Some(&token),
        Some(json!({
            "project_id": project,
            "title": "Rust 学习仓库",
            "description": "第 1–8 章代码与笔记",
            "artifact_type": "code_project",
            "links": [
                {"link_type": "git_repo", "url": "https://github.com/demo/rust-notes", "title": "仓库地址"},
                {"link_type": "demo", "url": "http://example.com/demo", "title": null}
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建成果应成功: {envelope:?}");
    let created = envelope.data.unwrap();
    assert_eq!(created["title"], "Rust 学习仓库");
    assert_eq!(created["artifact_type"], "code_project");
    assert_eq!(created["links"].as_array().unwrap().len(), 2);
    assert_eq!(created["contents"].as_array().unwrap().len(), 0);

    let artifact_id = created["id"].as_str().unwrap();
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/artifacts/{artifact_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["description"], "第 1–8 章代码与笔记");

    let (status, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/artifacts", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    let list = envelope.data.unwrap();
    assert_eq!(list["total"], 1);
    assert_eq!(list["items"][0]["link_count"], 2);
    assert_eq!(list["items"][0]["content_count"], 0);
}

#[sqlx::test]
async fn artifact_type_and_link_validation(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "artifact-validation@example.com").await;
    let project = create_project(&app, &token, "校验项目").await;

    let invalid_type = json!({
        "project_id": project,
        "title": "非法类型",
        "artifact_type": "unknown_type",
        "links": [{"link_type": "other", "url": "https://example.com/a"}]
    });
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/artifacts",
        Some(&token),
        Some(invalid_type),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let empty_links = json!({
        "project_id": project,
        "title": "无链接",
        "artifact_type": "writing",
        "links": []
    });
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/artifacts",
        Some(&token),
        Some(empty_links),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "Phase 2 允许无外链成果（附件可后传）: {envelope:?}"
    );

    for url in ["git@github.com:demo/repo.git", "ssh://github.com/demo/repo"] {
        let body = json!({
            "project_id": project,
            "title": "非法链接",
            "artifact_type": "code_project",
            "links": [{"link_type": "git_repo", "url": url}]
        });
        let (status, envelope) = send_json::<Value>(
            &app,
            Method::POST,
            "/api/v1/artifacts",
            Some(&token),
            Some(body),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{url} 应 422");
        assert_eq!(envelope.code, "VALIDATION_ERROR");
    }

    let missing_project = json!({
        "project_id": Uuid::new_v4(),
        "title": "项目不存在",
        "artifact_type": "other",
        "links": [{"link_type": "other", "url": "https://example.com/x"}]
    });
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/artifacts",
        Some(&token),
        Some(missing_project),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn update_replaces_links_and_rejects_readonly(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "artifact-update@example.com").await;
    let project = create_project(&app, &token, "更新项目").await;
    let artifact = create_artifact(&app, &token, &project, "旧标题", "code_project").await;
    let artifact_id = artifact["id"].as_str().unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/artifacts/{artifact_id}"),
        Some(&token),
        Some(json!({
            "title": "新标题",
            "links": [{"link_type": "pull_request", "url": "https://github.com/demo/repo/pull/1", "title": "PR"}]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "更新应成功: {envelope:?}");
    let updated = envelope.data.unwrap();
    assert_eq!(updated["title"], "新标题");
    assert_eq!(updated["links"].as_array().unwrap().len(), 1);
    assert_eq!(updated["links"][0]["link_type"], "pull_request");

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/artifacts/{artifact_id}"),
        Some(&token),
        Some(json!({ "project_id": Uuid::new_v4() })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "project_id 不可修改"
    );
}

#[sqlx::test]
async fn contents_replace_and_clear(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "artifact-contents@example.com").await;
    let other = register_user(&app, "artifact-contents-other@example.com").await;
    let project = create_project(&app, &token, "技能项目").await;
    let content1 = create_content(&app, &token, "Rust 所有权").await;
    let content2 = create_content(&app, &token, "生命周期").await;
    let artifact = create_artifact(&app, &token, &project, "技能成果", "design_work").await;
    let artifact_id = artifact["id"].as_str().unwrap();

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PUT,
        &format!("/api/v1/artifacts/{artifact_id}/contents"),
        Some(&token),
        Some(json!({
            "items": [
                {"content_id": content1, "contribution": "primary"},
                {"content_id": content2, "contribution": "supporting"}
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "替换技能点应成功: {envelope:?}");
    assert_eq!(envelope.data.unwrap()["total"], 2);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/artifacts/{artifact_id}/contents"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["items"].as_array().unwrap().len(), 2);

    // 空数组清空
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PUT,
        &format!("/api/v1/artifacts/{artifact_id}/contents"),
        Some(&token),
        Some(json!({ "items": [] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 0);

    // 重复 content_id → 422
    let (status, _) = send_json::<Value>(
        &app,
        Method::PUT,
        &format!("/api/v1/artifacts/{artifact_id}/contents"),
        Some(&token),
        Some(json!({
            "items": [
                {"content_id": content1, "contribution": "primary"},
                {"content_id": content1, "contribution": "supporting"}
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // 跨用户技能点 → 422
    let foreign_content = create_content(&app, &other, "他人的技能点").await;
    let (status, _) = send_json::<Value>(
        &app,
        Method::PUT,
        &format!("/api/v1/artifacts/{artifact_id}/contents"),
        Some(&token),
        Some(json!({
            "items": [{"content_id": foreign_content, "contribution": "primary"}]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn delete_cascades_links_and_relations(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let token = register_user(&app, "artifact-delete@example.com").await;
    let project = create_project(&app, &token, "删除项目").await;
    let content = create_content(&app, &token, "删除技能").await;
    let artifact = create_artifact(&app, &token, &project, "待删除成果", "other").await;
    let artifact_id = artifact["id"].as_str().unwrap().to_string();

    send_json::<Value>(
        &app,
        Method::PUT,
        &format!("/api/v1/artifacts/{artifact_id}/contents"),
        Some(&token),
        Some(json!({ "items": [{"content_id": content, "contribution": "primary"}] })),
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/artifacts/{artifact_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data, None);

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/artifacts/{artifact_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let artifact_uuid = Uuid::parse_str(&artifact_id).unwrap();
    let links: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM artifact_links WHERE artifact_id = $1")
            .bind(artifact_uuid)
            .fetch_one(&pool)
            .await
            .unwrap();
    let relations: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM artifact_content_relations WHERE artifact_id = $1",
    )
    .bind(artifact_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(links, 0);
    assert_eq!(relations, 0);
}

#[sqlx::test]
async fn artifact_is_owner_scoped(pool: PgPool) {
    let app = support::build_app(pool);
    let owner = register_user(&app, "artifact-owner@example.com").await;
    let other = register_user(&app, "artifact-other@example.com").await;
    let project = create_project(&app, &owner, "私有项目").await;
    let artifact = create_artifact(&app, &owner, &project, "私有成果", "writing").await;
    let artifact_id = artifact["id"].as_str().unwrap();

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/artifacts/{artifact_id}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/artifacts/{artifact_id}"),
        Some(&other),
        Some(json!({ "title": "越权" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/artifacts/{artifact_id}"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/artifacts/{artifact_id}/contents"),
        Some(&other),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn filters_by_project_type_and_content(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "artifact-filter@example.com").await;
    let project_a = create_project(&app, &token, "项目 A").await;
    let project_b = create_project(&app, &token, "项目 B").await;
    let content = create_content(&app, &token, "筛选技能").await;

    let first = create_artifact(&app, &token, &project_a, "代码成果", "code_project").await;
    create_artifact(&app, &token, &project_b, "写作成果", "writing").await;

    let first_id = first["id"].as_str().unwrap();
    send_json::<Value>(
        &app,
        Method::PUT,
        &format!("/api/v1/artifacts/{first_id}/contents"),
        Some(&token),
        Some(json!({ "items": [{"content_id": content, "contribution": "primary"}] })),
    )
    .await;

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/artifacts?project_id={project_b}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["total"], 1);

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/artifacts?artifact_type=code_project",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["total"], 1);

    let (_, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/artifacts?content_id={content}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(envelope.data.unwrap()["total"], 1);
}
