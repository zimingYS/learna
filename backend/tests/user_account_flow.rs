//! M01 Phase 2 集成测试：用户资料、改密、数据导出与账号注销。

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
        Some(json!({"name": name})),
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
        Some(json!({"title": title, "content_type": "knowledge_point"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "创建内容应成功: {envelope:?}");
    envelope.data.unwrap()["item"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn login(app: &Router, email: &str, password: &str) -> StatusCode {
    let (status, _) = send_json::<Value>(
        app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        Some(json!({"email": email, "password": password})),
    )
    .await;
    status
}

#[sqlx::test]
async fn profile_read_update_and_isolated(pool: PgPool) {
    let app = support::build_app(pool);
    let alice = register_user(&app, "account-alice@example.com").await;
    let bob = register_user(&app, "account-bob@example.com").await;

    let (status, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/users/me", Some(&alice), None).await;
    assert_eq!(status, StatusCode::OK);
    let data = envelope.data.unwrap();
    assert_eq!(data["email"], "account-alice@example.com");
    assert_eq!(data["display_name"], "测试用户");
    assert!(data.get("password_hash").is_none(), "不得序列化凭据");

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::PATCH,
        "/api/v1/users/me",
        Some(&alice),
        Some(json!({"display_name": "  新昵称  "})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["display_name"], "新昵称");

    let (status, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/users/me", Some(&alice), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["display_name"], "新昵称");

    // 同一端点永远返回调用者本人，不能通过参数读到别人的资料
    let (status, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/users/me", Some(&bob), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(envelope.data.unwrap()["email"], "account-bob@example.com");

    let (status, _) = send_json::<Value>(
        &app,
        Method::PATCH,
        "/api/v1/users/me",
        Some(&alice),
        Some(json!({"display_name": "   "})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _) = send_json::<Value>(&app, Method::GET, "/api/v1/users/me", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn password_change_invalidates_old_credentials(pool: PgPool) {
    let app = support::build_app(pool);
    let token = register_user(&app, "account-password@example.com").await;

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/users/me/password",
        Some(&token),
        Some(json!({"current_password": "wrong-password", "new_password": "n3wPassw0rd"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/users/me/password",
        Some(&token),
        Some(json!({"current_password": "passw0rd", "new_password": "short"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/users/me/password",
        Some(&token),
        Some(json!({"current_password": "passw0rd", "new_password": "passw0rd"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _) = send_json::<Value>(
        &app,
        Method::POST,
        "/api/v1/users/me/password",
        Some(&token),
        Some(json!({"current_password": "passw0rd", "new_password": "n3wPassw0rd"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    assert_eq!(
        login(&app, "account-password@example.com", "passw0rd").await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        login(&app, "account-password@example.com", "n3wPassw0rd").await,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn export_contains_only_own_data(pool: PgPool) {
    let app = support::build_app(pool);
    let alice = register_user(&app, "account-export-alice@example.com").await;
    let bob = register_user(&app, "account-export-bob@example.com").await;

    create_project(&app, &alice, "Alice 项目").await;
    create_content(&app, &alice, "Alice 内容").await;
    create_project(&app, &bob, "Bob 项目").await;

    let (status, envelope) = send_json::<Value>(
        &app,
        Method::GET,
        "/api/v1/users/me/export",
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "导出应成功: {envelope:?}");
    let data = envelope.data.unwrap();
    assert_eq!(data["user"]["email"], "account-export-alice@example.com");
    assert!(data["exported_at"].is_string());

    let projects = data["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["name"], "Alice 项目");
    assert_eq!(data["contents"].as_array().unwrap().len(), 1);

    // 导出范围之外的分类也要有稳定形状（空数组 / 类别对象），不能是 null
    assert!(data["sessions"].as_array().unwrap().is_empty());
    assert!(data["questions"].as_array().unwrap().is_empty());
    assert!(data["life_records"]["sleep"].as_array().unwrap().is_empty());
    assert!(
        data["life_records"]["exercise"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(data["life_records"]["meal"].as_array().unwrap().is_empty());
    assert!(data["life_records"]["body"].as_array().unwrap().is_empty());
}

#[sqlx::test]
async fn delete_account_removes_user_and_data(pool: PgPool) {
    let app = support::build_app(pool.clone());
    let alice_email = "account-delete-alice@example.com";
    let alice = register_user(&app, alice_email).await;
    let bob = register_user(&app, "account-delete-bob@example.com").await;
    let alice_project = create_project(&app, &alice, "Alice 待删除项目").await;
    create_project(&app, &bob, "Bob 保留项目").await;

    let (_, envelope) =
        send_json::<Value>(&app, Method::GET, "/api/v1/users/me", Some(&alice), None).await;
    let alice_id = envelope.data.unwrap()["id"].as_str().unwrap().to_string();
    let alice_uuid = Uuid::parse_str(&alice_id).unwrap();

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        "/api/v1/users/me",
        Some(&alice),
        Some(json!({"password": "passw0rd", "confirm_email": "wrong@example.com"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        "/api/v1/users/me",
        Some(&alice),
        Some(json!({"password": "wrong-password", "confirm_email": alice_email})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = send_json::<Value>(
        &app,
        Method::DELETE,
        "/api/v1/users/me",
        Some(&alice),
        Some(json!({"password": "passw0rd", "confirm_email": alice_email})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    assert_eq!(
        login(&app, alice_email, "passw0rd").await,
        StatusCode::UNAUTHORIZED,
        "注销后不得再登录"
    );
    assert_eq!(
        login(&app, "account-delete-bob@example.com", "passw0rd").await,
        StatusCode::OK
    );

    let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE id = $1")
        .bind(alice_uuid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(users, 0);

    let audit_actions: Vec<String> =
        sqlx::query_scalar("SELECT action FROM audit_events WHERE actor_id = $1")
            .bind(alice_uuid)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(
        audit_actions
            .iter()
            .any(|action| action == "account.delete"),
        "注销必须在同一事务内保留审计行"
    );

    let projects: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM learning_projects WHERE id = $1::uuid")
            .bind(&alice_project)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(projects, 0, "注销必须级联删除业务数据");

    let (status, _) =
        send_json::<Value>(&app, Method::GET, "/api/v1/users/me", Some(&bob), None).await;
    assert_eq!(status, StatusCode::OK);
}
