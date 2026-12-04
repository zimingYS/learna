//! 项目最终成果（ProjectOutcome）服务。
//!
//! 不变量：
//! 1. 成果属于项目且项目属于当前用户；越权与不存在统一 404。
//! 2. 第一条 `status=active` 且 `sort_order` 最小的成果同步到
//!    `learning_projects.outcome_*`，供项目列表/概览兼容读取。
//! 3. 所有写操作在事务内完成，避免成果与兼容字段不一致。

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::project::outcome_dto::{
    CreateProjectOutcomeRequest, ProjectOutcomeItem, ProjectOutcomeListData, ProjectOutcomeRow,
    UpdateProjectOutcomeRequest,
};
use crate::shared::{AppError, AppResult};

const OUTCOME_COLUMNS: &str = r#"
    id, project_id, title, description, target_at, outcome_type, metadata,
    sort_order, status, created_at, updated_at
"#;

const OUTCOME_TYPES: &[&str] = &["admission", "score", "skill", "certificate", "custom"];

async fn ensure_project(pool: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .is_some();

    if !exists {
        return Err(AppError::NotFound("项目不存在".to_string()));
    }
    Ok(())
}

async fn fetch_row(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    outcome_id: Uuid,
) -> AppResult<ProjectOutcomeRow> {
    let sql = format!(
        r#"
        SELECT {OUTCOME_COLUMNS}
        FROM project_outcomes o
        WHERE o.id = $1
          AND o.project_id = $2
          AND EXISTS (
              SELECT 1 FROM learning_projects p
              WHERE p.id = o.project_id AND p.owner_id = $3
          )
        "#
    );

    sqlx::query_as::<_, ProjectOutcomeRow>(sqlx::AssertSqlSafe(sql))
        .bind(outcome_id)
        .bind(project_id)
        .bind(owner_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("项目最终成果不存在".to_string()))
}

fn ensure_title(value: &str) -> AppResult<String> {
    let title = value.trim();
    if title.is_empty() || title.chars().count() > 300 {
        return Err(AppError::Validation(
            "成果名称长度需在 1–300 个字符之间".to_string(),
        ));
    }
    Ok(title.to_string())
}

fn ensure_outcome_type(value: &str) -> AppResult<()> {
    if !OUTCOME_TYPES.contains(&value) {
        return Err(AppError::Validation("outcome_type 取值不合法".to_string()));
    }
    Ok(())
}

fn ensure_status(value: &str) -> AppResult<()> {
    if !matches!(value, "active" | "archived") {
        return Err(AppError::Validation(
            "成果状态只能为 active 或 archived".to_string(),
        ));
    }
    Ok(())
}

/// 同步兼容字段：第一条 active 成果写入 learning_projects.outcome_*。
async fn sync_legacy(tx: &mut Transaction<'_, Postgres>, project_id: Uuid) -> AppResult<()> {
    let primary = sqlx::query_as::<
        _,
        (
            String,
            Option<String>,
            Option<sqlx::types::chrono::DateTime<sqlx::types::chrono::Utc>>,
        ),
    >(
        r#"
        SELECT title, description, target_at
        FROM project_outcomes
        WHERE project_id = $1 AND status = 'active'
        ORDER BY sort_order ASC, created_at ASC, id ASC
        LIMIT 1
        "#,
    )
    .bind(project_id)
    .fetch_optional(&mut **tx)
    .await?;

    let (title, description, target_at) = match primary {
        Some(row) => (Some(row.0), row.1, row.2),
        None => (None, None, None),
    };

    sqlx::query(
        r#"
        UPDATE learning_projects
        SET outcome_title = $2,
            outcome_description = $3,
            outcome_target_at = $4,
            updated_at = now()
        WHERE id = $1
        "#,
    )
    .bind(project_id)
    .bind(title)
    .bind(description)
    .bind(target_at)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

/// 列出项目全部最终成果
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<ProjectOutcomeListData> {
    ensure_project(pool, owner_id, project_id).await?;

    let sql = format!(
        r#"
        SELECT {OUTCOME_COLUMNS}
        FROM project_outcomes
        WHERE project_id = $1
        ORDER BY sort_order ASC, created_at ASC, id ASC
        "#
    );

    let rows = sqlx::query_as::<_, ProjectOutcomeRow>(sqlx::AssertSqlSafe(sql))
        .bind(project_id)
        .fetch_all(pool)
        .await?;

    Ok(ProjectOutcomeListData {
        items: rows.into_iter().map(ProjectOutcomeItem::from).collect(),
    })
}

/// 创建成果并同步兼容字段
pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    payload: CreateProjectOutcomeRequest,
) -> AppResult<ProjectOutcomeItem> {
    ensure_project(pool, owner_id, project_id).await?;

    let title = ensure_title(&payload.title)?;
    let outcome_type = payload.outcome_type.unwrap_or_else(|| "custom".to_string());
    ensure_outcome_type(&outcome_type)?;

    let mut tx = pool.begin().await?;

    let sort_order = match payload.sort_order {
        Some(value) => value,
        None => sqlx::query_scalar::<_, i32>(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM project_outcomes WHERE project_id = $1",
        )
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await?,
    };

    let sql = format!(
        r#"
        INSERT INTO project_outcomes (
            project_id, title, description, target_at, outcome_type, metadata, sort_order
        ) VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING {OUTCOME_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, ProjectOutcomeRow>(sqlx::AssertSqlSafe(sql))
        .bind(project_id)
        .bind(title)
        .bind(payload.description)
        .bind(payload.target_at)
        .bind(outcome_type)
        .bind(payload.metadata)
        .bind(sort_order)
        .fetch_one(&mut *tx)
        .await?;

    sync_legacy(&mut tx, project_id).await?;
    tx.commit().await?;

    Ok(ProjectOutcomeItem::from(row))
}

/// 更新成果并同步兼容字段
pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    outcome_id: Uuid,
    payload: UpdateProjectOutcomeRequest,
) -> AppResult<ProjectOutcomeItem> {
    let current = fetch_row(pool, owner_id, project_id, outcome_id).await?;

    let title = match payload.title {
        Some(value) => ensure_title(&value)?,
        None => current.title.clone(),
    };

    let outcome_type = payload
        .outcome_type
        .unwrap_or_else(|| current.outcome_type.clone());
    ensure_outcome_type(&outcome_type)?;

    let status = payload.status.unwrap_or_else(|| current.status.clone());
    ensure_status(&status)?;

    let description = match payload.description {
        Some(value) => value,
        None => current.description.clone(),
    };
    let target_at = match payload.target_at {
        Some(value) => value,
        None => current.target_at,
    };
    let metadata = match payload.metadata {
        Some(value) => value,
        None => current.metadata.clone(),
    };
    let sort_order = payload.sort_order.unwrap_or(current.sort_order);

    let mut tx = pool.begin().await?;

    let sql = format!(
        r#"
        UPDATE project_outcomes
        SET title = $2,
            description = $3,
            target_at = $4,
            outcome_type = $5,
            metadata = $6,
            sort_order = $7,
            status = $8,
            updated_at = now()
        WHERE id = $1 AND project_id = $9
        RETURNING {OUTCOME_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, ProjectOutcomeRow>(sqlx::AssertSqlSafe(sql))
        .bind(outcome_id)
        .bind(title)
        .bind(description)
        .bind(target_at)
        .bind(outcome_type)
        .bind(metadata)
        .bind(sort_order)
        .bind(status)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await?;

    sync_legacy(&mut tx, project_id).await?;
    tx.commit().await?;

    Ok(ProjectOutcomeItem::from(row))
}

/// 删除成果并同步兼容字段
pub async fn delete(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    outcome_id: Uuid,
) -> AppResult<()> {
    fetch_row(pool, owner_id, project_id, outcome_id).await?;

    let mut tx = pool.begin().await?;

    sqlx::query("DELETE FROM project_outcomes WHERE id = $1 AND project_id = $2")
        .bind(outcome_id)
        .bind(project_id)
        .execute(&mut *tx)
        .await?;

    sync_legacy(&mut tx, project_id).await?;
    tx.commit().await?;

    Ok(())
}
