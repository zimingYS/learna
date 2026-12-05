//! 个人知识库集成测试：多级目录、学习内容挂载、项目关联与资产保留。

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
    assert_eq!(status, StatusCode::OK, "创建项目应成功");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_collection(app: &Router, token: &str, name: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/knowledge-collections",
        Some(token),
        Some(json!({ "name": name, "description": "集成测试" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建知识库应成功");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_node(
    app: &Router,
    token: &str,
    collection_id: &str,
    title: &str,
    kind: &str,
    parent_id: Option<&str>,
) -> String {
    let mut payload = json!({ "title": title, "node_kind": kind });
    if let Some(parent_id) = parent_id {
        payload["parent_id"] = json!(parent_id);
    }
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        &format!("/api/v1/knowledge-collections/{collection_id}/nodes"),
        Some(token),
        Some(payload),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建目录节点应成功: {envelope:?}");
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn knowledge_tree_content_project_link_and_asset_preservation(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "knowledge-flow@example.com").await;
    let project_id = create_project(&app, &token, "知识库集成项目").await;
    let collection_id = create_collection(&app, &token, "408 基础知识").await;

    let folder_id = create_node(&app, &token, &collection_id, "第一章", "folder", None).await;
    let section_id = create_node(
        &app,
        &token,
        &collection_id,
        "1.1 小节",
        "section",
        Some(&folder_id),
    )
    .await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/knowledge-nodes/{section_id}/content"),
        Some(&token),
        Some(json!({
            "title": "Rust 所有权",
            "content_type": "knowledge_point",
            "body": "## 规则"
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "新建并挂载学习文档应成功: {envelope:?}"
    );
    let data = envelope.data.unwrap();
    let content_id = data["content"]["item"]["id"].as_str().unwrap().to_string();
    assert_eq!(data["node"]["content"]["id"], content_id);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/knowledge-collections/{collection_id}/tree"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let tree = envelope.data.unwrap();
    assert_eq!(tree["total"], 2);
    assert_eq!(tree["items"][0]["id"], folder_id);
    assert_eq!(tree["items"][0]["children"][0]["id"], section_id);
    assert_eq!(tree["items"][0]["children"][0]["content"]["id"], content_id);

    // 移动父节点必须拒绝成环
    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/knowledge-nodes/{folder_id}"),
        Some(&token),
        Some(json!({ "parent_id": section_id })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // 学习小节下不能再创建子节点
    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/knowledge-collections/{collection_id}/nodes"),
        Some(&token),
        Some(json!({
            "title": "非法子节点",
            "node_kind": "section",
            "parent_id": section_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // 含子节点的目录不能降级为学习小节
    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/knowledge-nodes/{folder_id}"),
        Some(&token),
        Some(json!({ "node_kind": "section" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // 知识库整体关联项目：内容只被引用，不复制
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::POST,
        &format!("/api/v1/knowledge-collections/{collection_id}/projects"),
        Some(&token),
        Some(json!({ "project_id": project_id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "关联项目应成功: {envelope:?}");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/project-contents?project_id={project_id}&page_size=100"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let project_contents = envelope.data.unwrap();
    assert!(
        project_contents["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["content_id"] == content_id),
        "关联知识库后项目内容应包含该学习内容: {project_contents:?}"
    );

    // 仍有关联时彻底删除知识库被 409 拦住
    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/knowledge-collections/{collection_id}?purge=true"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 解除关联只清理该来源的项目内容
    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/knowledge-collections/{collection_id}/projects/{project_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/project-contents?project_id={project_id}&page_size=100"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !envelope.data.unwrap()["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["content_id"] == content_id),
        "解除知识库关联后项目内容不应再包含该内容"
    );

    // 归档可恢复
    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/knowledge-collections/{collection_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/knowledge-collections?status=archived&q=408",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 1);
    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        &format!("/api/v1/knowledge-collections/{collection_id}"),
        Some(&token),
        Some(json!({ "status": "active" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 彻底删除知识库后，学习内容作为独立资产仍然存在
    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/knowledge-collections/{collection_id}?purge=true"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/learning-contents/{content_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "删除知识库不得删除学习内容资产");
    assert_eq!(envelope.data.unwrap()["id"], content_id);
}
