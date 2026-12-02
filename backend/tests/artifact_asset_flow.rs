//! M09 Phase 2 集成测试：附件上传 / 列表 / 下载 / 删除与用户隔离。

mod support;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use support::{register_user, send_json};

async fn create_project(app: &Router, token: &str, name: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/projects",
        Some(token),
        Some(json!({"name": name})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

async fn create_artifact(app: &Router, token: &str, project_id: &str) -> String {
    let (status, envelope) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/artifacts",
        Some(token),
        Some(json!({
            "project_id": project_id,
            "title": "附件成果",
            "artifact_type": "running_result",
            "links": []
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    envelope.data.unwrap()["id"].as_str().unwrap().to_string()
}

fn multipart_body(boundary: &str, filename: &str, mime: &str, data: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        format!("Content-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(format!("Content-Type: {mime}\r\n\r\n").as_bytes());
    body.extend_from_slice(data);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

async fn upload(
    app: &Router,
    token: &str,
    artifact_id: &str,
    filename: &str,
    mime: &str,
    data: &[u8],
) -> (StatusCode, Value) {
    let boundary = "learna-test-boundary";
    let request = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/artifacts/{artifact_id}/attachments"))
        .header("authorization", format!("Bearer {token}"))
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(multipart_body(boundary, filename, mime, data)))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

async fn download(
    app: &Router,
    token: &str,
    artifact_id: &str,
    asset_id: &str,
) -> (StatusCode, Vec<u8>) {
    let request = Request::builder()
        .method(Method::GET)
        .uri(format!(
            "/api/v1/artifacts/{artifact_id}/attachments/{asset_id}/download"
        ))
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, bytes.to_vec())
}

#[sqlx::test]
async fn attachment_upload_list_download_delete(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "asset-flow@example.com").await;
    let project_id = create_project(&app, &token, "附件项目").await;
    let artifact_id = create_artifact(&app, &token, &project_id).await;

    let (status, envelope) = upload(
        &app,
        &token,
        &artifact_id,
        "screenshot.png",
        "image/png",
        b"fake-png-bytes",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "上传应成功: {envelope:?}");
    let asset = envelope["data"].clone();
    let asset_id = asset["id"].as_str().unwrap().to_string();
    assert_eq!(asset["asset_role"], "screenshot");
    assert_eq!(asset["file_name"], "screenshot.png");
    assert_eq!(asset["size_bytes"], 14);

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/artifacts/{artifact_id}/attachments"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["total"], 1);

    let (status, bytes) = download(&app, &token, &artifact_id, &asset_id).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, b"fake-png-bytes");

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        &format!("/api/v1/artifacts/{artifact_id}/attachments/{asset_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = download(&app, &token, &artifact_id, &asset_id).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn attachment_rejects_unsupported_mime(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "asset-mime@example.com").await;
    let project_id = create_project(&app, &token, "附件项目").await;
    let artifact_id = create_artifact(&app, &token, &project_id).await;

    let (status, envelope) = upload(
        &app,
        &token,
        &artifact_id,
        "evil.exe",
        "application/octet-stream",
        b"MZ",
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(envelope["code"], "VALIDATION_ERROR");
}

#[sqlx::test]
async fn attachment_is_owner_scoped(pool: PgPool) {
    let app = support::build_app(pool);
    let alice = register_user(&app, "asset-alice@example.com").await;
    let bob = register_user(&app, "asset-bob@example.com").await;
    let project_id = create_project(&app, &alice, "Alice 项目").await;
    let artifact_id = create_artifact(&app, &alice, &project_id).await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::GET,
        &format!("/api/v1/artifacts/{artifact_id}/attachments"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = upload(&app, &bob, &artifact_id, "a.png", "image/png", b"x").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn attachment_accepts_files_over_axum_default_body_limit(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "asset-large@example.com").await;
    let project_id = create_project(&app, &token, "大附件项目").await;
    let artifact_id = create_artifact(&app, &token, &project_id).await;

    let data = vec![b'x'; 3 * 1024 * 1024];
    let (status, envelope) =
        upload(&app, &token, &artifact_id, "large.png", "image/png", &data).await;
    assert_eq!(status, StatusCode::OK, "3MB 附件应通过: {envelope:?}");
    assert_eq!(envelope["data"]["size_bytes"], data.len() as i64);
}
