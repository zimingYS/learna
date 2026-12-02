//! M01 用户资料、密码与账号数据权利。
//!
//! 归属校验只认 `users.id = $1`；账号注销是受控物理删除，依赖所有业务表
//! `ON DELETE CASCADE`。导出只读，不写任何业务表。

use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use super::dto::{
    ChangePasswordRequest, DeleteAccountRequest, UpdateProfileRequest, UserExportData,
    UserProfileDto, UserProfileRow,
};
use crate::modules::audit::{self, AuditEvent};
use crate::modules::auth::rules;
use crate::shared::{AppError, AppResult};
use bcrypt::{DEFAULT_COST, hash, verify};

pub async fn profile(pool: &PgPool, user_id: Uuid) -> AppResult<UserProfileDto> {
    let row = sqlx::query_as::<_, UserProfileRow>(
        "SELECT id, email, display_name, created_at, updated_at \
         FROM users WHERE id = $1 AND status = 'active'",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;
    Ok(row.into())
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: Uuid,
    req: UpdateProfileRequest,
) -> AppResult<UserProfileDto> {
    let name = req.display_name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(AppError::Validation(
            "display_name 长度必须在 1–100 之间".to_string(),
        ));
    }

    let row = sqlx::query_as::<_, UserProfileRow>(
        "UPDATE users SET display_name = $1, updated_at = now() \
         WHERE id = $2 AND status = 'active' \
         RETURNING id, email, display_name, created_at, updated_at",
    )
    .bind(name)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))?;
    Ok(row.into())
}

pub async fn change_password(
    pool: &PgPool,
    user_id: Uuid,
    req: ChangePasswordRequest,
) -> AppResult<()> {
    rules::validate_password(&req.new_password)?;
    if req.current_password == req.new_password {
        return Err(AppError::Validation("新密码不能与当前密码相同".to_string()));
    }

    let current_hash = fetch_password_hash(pool, user_id).await?;
    let valid = verify_password(req.current_password, current_hash).await?;
    if !valid {
        return Err(AppError::Unauthorized("invalid credentials".to_string()));
    }

    let new_hash = hash_password(req.new_password).await?;
    sqlx::query("UPDATE users SET password_hash = $1, updated_at = now() WHERE id = $2")
        .bind(new_hash)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_account(
    pool: &PgPool,
    user_id: Uuid,
    req: DeleteAccountRequest,
    request_id: &str,
) -> AppResult<()> {
    let (email, current_hash) = fetch_credentials(pool, user_id).await?;
    if req.confirm_email.trim() != email {
        return Err(AppError::Validation(
            "confirm_email 必须与账号邮箱一致".to_string(),
        ));
    }

    let valid = verify_password(req.password, current_hash).await?;
    if !valid {
        return Err(AppError::Unauthorized("invalid credentials".to_string()));
    }

    let mut tx = pool.begin().await?;
    // deleting 只作事务内标记；所有业务表通过 owner_id CASCADE 清理。
    sqlx::query("UPDATE users SET status = 'deleting', updated_at = now() WHERE id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

    // actor_id / target_id 只存裸 UUID，审计行在 users 删除后仍保留。
    audit::record(
        &mut tx,
        AuditEvent {
            actor_id: user_id,
            action: audit::ACTION_ACCOUNT_DELETE,
            target_type: "user",
            target_id: Some(user_id),
            metadata: serde_json::json!({}),
            request_id,
        },
    )
    .await?;

    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    tracing::warn!(user_id = %user_id, "用户注销（账号及其业务数据已物理删除）");
    Ok(())
}

pub async fn export(pool: &PgPool, user_id: Uuid) -> AppResult<UserExportData> {
    let user = profile(pool, user_id).await?;
    Ok(UserExportData {
        exported_at: Utc::now(),
        user,
        projects: rows_json(
            pool,
            "SELECT * FROM learning_projects WHERE owner_id = $1",
            user_id,
        )
        .await?,
        project_goals: rows_json(
            pool,
            "SELECT g.* FROM project_goals g JOIN learning_projects p ON p.id = g.project_id \
             WHERE p.owner_id = $1",
            user_id,
        )
        .await?,
        roadmaps: rows_json(
            pool,
            "SELECT r.* FROM roadmaps r JOIN learning_projects p ON p.id = r.project_id \
             WHERE p.owner_id = $1",
            user_id,
        )
        .await?,
        stages: rows_json(
            pool,
            "SELECT s.* FROM stages s JOIN roadmaps r ON r.id = s.roadmap_id \
             JOIN learning_projects p ON p.id = r.project_id WHERE p.owner_id = $1",
            user_id,
        )
        .await?,
        milestones: rows_json(
            pool,
            "SELECT m.* FROM milestones m JOIN stages s ON s.id = m.stage_id \
             JOIN roadmaps r ON r.id = s.roadmap_id \
             JOIN learning_projects p ON p.id = r.project_id WHERE p.owner_id = $1",
            user_id,
        )
        .await?,
        tasks: rows_json(
            pool,
            "SELECT * FROM learning_tasks WHERE project_id IN \
             (SELECT id FROM learning_projects WHERE owner_id = $1)",
            user_id,
        )
        .await?,
        contents: rows_json(
            pool,
            "SELECT * FROM learning_contents WHERE owner_id = $1",
            user_id,
        )
        .await?,
        project_contents: rows_json(
            pool,
            "SELECT pc.* FROM project_contents pc \
             JOIN learning_projects p ON p.id = pc.project_id WHERE p.owner_id = $1",
            user_id,
        )
        .await?,
        sessions: rows_json(
            pool,
            "SELECT * FROM learning_sessions WHERE owner_id = $1",
            user_id,
        )
        .await?,
        evidence: rows_json(
            pool,
            "SELECT * FROM learning_evidence WHERE owner_id = $1",
            user_id,
        )
        .await?,
        mastery_assessments: rows_json(
            pool,
            "SELECT * FROM mastery_assessments WHERE owner_id = $1",
            user_id,
        )
        .await?,
        overall_mastery: rows_json(
            pool,
            "SELECT * FROM overall_mastery WHERE owner_id = $1",
            user_id,
        )
        .await?,
        review_items: rows_json(
            pool,
            "SELECT * FROM review_items WHERE owner_id = $1",
            user_id,
        )
        .await?,
        questions: rows_json(pool, "SELECT * FROM questions WHERE owner_id = $1", user_id).await?,
        practice_sessions: rows_json(
            pool,
            "SELECT * FROM practice_sessions WHERE owner_id = $1",
            user_id,
        )
        .await?,
        artifacts: rows_json(pool, "SELECT * FROM artifacts WHERE owner_id = $1", user_id).await?,
        life_records: life_records_json(pool, user_id).await?,
        proposals: rows_json(
            pool,
            "SELECT * FROM change_proposals WHERE owner_id = $1",
            user_id,
        )
        .await?,
    })
}

async fn fetch_password_hash(pool: &PgPool, user_id: Uuid) -> AppResult<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT password_hash FROM users WHERE id = $1 AND status = 'active'",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))
}

async fn fetch_credentials(pool: &PgPool, user_id: Uuid) -> AppResult<(String, String)> {
    sqlx::query_as::<_, (String, String)>(
        "SELECT email, password_hash FROM users WHERE id = $1 AND status = 'active'",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("用户不存在".to_string()))
}

async fn verify_password(password: String, password_hash: String) -> AppResult<bool> {
    tokio::task::spawn_blocking(move || verify(password, &password_hash))
        .await
        .map_err(|e| AppError::Internal(format!("password verify task: {e}")))?
        .map_err(|e| AppError::Hash(format!("verify failed: {e}")))
}

async fn hash_password(password: String) -> AppResult<String> {
    tokio::task::spawn_blocking(move || hash(password, DEFAULT_COST))
        .await
        .map_err(|e| AppError::Internal(format!("password hash task: {e}")))?
        .map_err(|e| AppError::Internal(format!("password hash: {e}")))
}

async fn rows_json(
    pool: &PgPool,
    sql: &'static str,
    user_id: Uuid,
) -> AppResult<serde_json::Value> {
    let wrapped = format!("SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json) FROM ({sql}) t");
    sqlx::query_scalar::<_, serde_json::Value>(sqlx::AssertSqlSafe(wrapped))
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::Internal(format!("export query failed: {e}")))
}

/// 生活记录分属四张结构不同的表，不能 UNION，按类别聚合成一个对象。
async fn life_records_json(pool: &PgPool, user_id: Uuid) -> AppResult<serde_json::Value> {
    const SQL: &str = "SELECT json_build_object( \
         'sleep', COALESCE((SELECT json_agg(row_to_json(t)) FROM sleep_records t \
             WHERE t.owner_id = $1), '[]'::json), \
         'exercise', COALESCE((SELECT json_agg(row_to_json(t)) FROM exercise_records t \
             WHERE t.owner_id = $1), '[]'::json), \
         'meal', COALESCE((SELECT json_agg(row_to_json(t)) FROM meal_records t \
             WHERE t.owner_id = $1), '[]'::json), \
         'body', COALESCE((SELECT json_agg(row_to_json(t)) FROM body_measurements t \
             WHERE t.owner_id = $1), '[]'::json))";
    sqlx::query_scalar::<_, serde_json::Value>(SQL)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::Internal(format!("export life records failed: {e}")))
}
