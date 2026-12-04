//! M02 学习项目的持久化与生命周期编排。
//!
//! 两条贯穿全文件的约定：
//! 1. **归属校验写进 SQL 的 `WHERE`**，不做事先 SELECT 再判断——越权与不存在都得到 404，
//!    调用方无法通过状态码差异探测他人项目是否存在。
//! 2. **状态迁移先判后写**：先用纯函数 `rules::transition` 判定，再带 `status = 当前值`
//!    做条件更新，天然获得乐观并发（并发下第二个请求 `rows_affected = 0` → 409）。

use sqlx::types::chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, QueryBuilder, Transaction};
use uuid::Uuid;

use crate::modules::audit::{self, AuditEvent};
use crate::modules::project::dto::{
    CreateProjectRequest, ExtendDeadlineRequest, ProjectItem, ProjectListData, ProjectQuery,
    ProjectRow, UpdateProjectRequest,
};
use crate::modules::project::event;
use crate::modules::project::rules::{self, ProjectAction};
use crate::shared::{
    AppError, AppResult, DeadlineType, ProjectEventType, ProjectStatus, ProjectType,
};

/// 项目表可返回的全部列（`RETURNING` / `SELECT` 共用，避免字段漂移）
///
/// 以 `format!` 拼进语句后由 `AssertSqlSafe` 放行：拼接内容只有这个常量，
/// 不含任何用户输入，绑定参数仍走 `$n` 占位。
const PROJECT_COLUMNS: &str = r#"
    id, name, description, outcome_title, outcome_description, outcome_target_at, weekly_min_minutes,
    theory_enabled, practice_enabled, project_type, status, importance_level,
    importance_override_until, deadline_type, deadline_at,
    archived_at, reopened_at, created_at, updated_at
"#;

/// 创建项目。初始状态 `draft`，省略字段取 D-19 默认值。
pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    payload: CreateProjectRequest,
) -> AppResult<ProjectItem> {
    let name = rules::ensure_name(&payload.name)?;
    let importance = payload.importance_level.unwrap_or(3);
    rules::ensure_importance(importance)?;

    let project_type = payload.project_type.unwrap_or(ProjectType::Study);
    let deadline_type = payload.deadline_type.unwrap_or(DeadlineType::None);
    rules::ensure_deadline_pair(deadline_type, payload.deadline_at)?;
    let weekly_min_minutes = payload.weekly_min_minutes.unwrap_or(0);
    if !(0..=10080).contains(&weekly_min_minutes) {
        return Err(AppError::Validation(
            "每周最低学习投入必须在 0–10080 分钟之间".to_string(),
        ));
    }
    if let Some(title) = payload.outcome_title.as_deref()
        && title.trim().chars().count() > 300
    {
        return Err(AppError::Validation("项目最终成果标题过长".to_string()));
    }

    let sql = format!(
        r#"
        INSERT INTO learning_projects (
            owner_id, name, description, project_type, status,
            importance_level, importance_override_until, deadline_type, deadline_at,
            outcome_title, outcome_description, outcome_target_at, weekly_min_minutes,
            theory_enabled, practice_enabled
        ) VALUES ($1, $2, $3, $4, 'draft', $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        RETURNING {PROJECT_COLUMNS}
        "#
    );

    let mut tx = pool.begin().await?;

    let row = sqlx::query_as::<_, ProjectRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(&name)
        .bind(&payload.description)
        .bind(project_type.as_str())
        .bind(importance)
        .bind(payload.importance_override_until)
        .bind(deadline_type.as_str())
        .bind(payload.deadline_at)
        .bind(payload.outcome_title)
        .bind(payload.outcome_description)
        .bind(payload.outcome_target_at)
        .bind(weekly_min_minutes)
        .bind(payload.theory_enabled.unwrap_or(true))
        .bind(payload.practice_enabled.unwrap_or(true))
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(format!("insert project: {e}")))?;

    let item = ProjectItem::try_from(row)?;
    event::record(
        &mut tx,
        owner_id,
        item.id,
        ProjectEventType::Created,
        None,
        Some(serde_json::json!({
            "name": &item.name,
            "status": item.status.as_str(),
        })),
        None,
    )
    .await?;
    tx.commit().await?;

    Ok(item)
}

/// 项目列表。默认排除 `archived`（D-15），排序固定 `updated_at DESC, id DESC`。
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    query: &ProjectQuery,
    limit: i64,
    offset: i64,
) -> AppResult<ProjectListData> {
    let status_filter = query.status.map(|s| s.as_str().to_string());
    let include_archived = query.include_archived.unwrap_or(false);

    let sql = format!(
        r#"
        SELECT {PROJECT_COLUMNS}
        FROM learning_projects
        WHERE owner_id = $1
          AND ($2::text IS NULL OR status = $2)
          -- 「默认排除归档」只在未指定 status 时生效：显式 status=archived 必须查得到
          AND ($2::text IS NOT NULL OR $3::bool OR status <> 'archived')
        ORDER BY updated_at DESC, id DESC
        LIMIT $4 OFFSET $5
        "#
    );

    let rows = sqlx::query_as::<_, ProjectRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(&status_filter)
        .bind(include_archived)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let total = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM learning_projects
        WHERE owner_id = $1
          AND ($2::text IS NULL OR status = $2)
          AND ($2::text IS NOT NULL OR $3::bool OR status <> 'archived')
        "#,
    )
    .bind(owner_id)
    .bind(&status_filter)
    .bind(include_archived)
    .fetch_one(pool)
    .await?;

    let items = rows
        .into_iter()
        .map(ProjectItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;

    Ok(ProjectListData { items, total })
}

/// 项目详情
pub async fn detail(pool: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<ProjectItem> {
    let row = fetch_row(pool, owner_id, project_id).await?;
    ProjectItem::try_from(row)
}

async fn fetch_row(pool: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<ProjectRow> {
    let sql = format!(
        r#"
        SELECT {PROJECT_COLUMNS}
        FROM learning_projects
        WHERE id = $1 AND owner_id = $2
        "#
    );

    sqlx::query_as::<_, ProjectRow>(sqlx::AssertSqlSafe(sql))
        .bind(project_id)
        .bind(owner_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))
}

/// 事务内锁定项目行；写操作与事件必须共用同一把锁。
async fn fetch_row_locked(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<ProjectRow> {
    let sql = format!(
        r#"
        SELECT {PROJECT_COLUMNS}
        FROM learning_projects
        WHERE id = $1 AND owner_id = $2
        FOR UPDATE
        "#
    );

    sqlx::query_as::<_, ProjectRow>(sqlx::AssertSqlSafe(sql))
        .bind(project_id)
        .bind(owner_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))
}

async fn fetch_status_locked(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<ProjectStatus> {
    let status = sqlx::query_scalar::<_, String>(
        "SELECT status FROM learning_projects WHERE id = $1 AND owner_id = $2 FOR UPDATE",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;

    ProjectStatus::parse(&status)
}

/// 归属校验：不存在与越权都返回 404。
pub async fn ensure_owned<'e, E>(executor: E, owner_id: Uuid, project_id: Uuid) -> AppResult<()>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2)",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_one(executor)
    .await?;

    if exists {
        Ok(())
    } else {
        Err(AppError::NotFound("项目不存在".to_string()))
    }
}

/// 部分更新（ADR-002 三态）。状态与 `owner_id` 不在可更新字段内。
///
/// `deadline_type = fixed` 的项目不允许经此端点改期，须走 `extend_deadline`（D-04）。
pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    payload: UpdateProjectRequest,
) -> AppResult<ProjectItem> {
    let mut tx = pool.begin().await?;
    let current = fetch_row_locked(&mut tx, owner_id, project_id).await?;
    let current_deadline_type = DeadlineType::parse(&current.deadline_type)?;

    // 合并后的最终值，用于校验 deadline 组合而不只看单个字段
    let next_deadline_type = payload.deadline_type.unwrap_or(current_deadline_type);
    let next_deadline_at = match payload.deadline_at {
        Some(value) => value,
        None => current.deadline_at,
    };

    if current_deadline_type == DeadlineType::Fixed
        && (payload.deadline_at.is_some() || payload.deadline_type.is_some())
    {
        return Err(AppError::Validation(
            "fixed 项目的截止日期只能通过 POST /projects/{id}/extend-deadline 修改".to_string(),
        ));
    }

    // 只在两字段之一被触及，或类型变化时校验组合
    if payload.deadline_type.is_some() || payload.deadline_at.is_some() {
        rules::ensure_deadline_pair(next_deadline_type, next_deadline_at)?;
    }

    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new("UPDATE learning_projects SET ");
    let mut separated = builder.separated(", ");
    let mut touched = false;

    if let Some(name) = payload.name {
        let name = rules::ensure_name(&name)?;
        separated.push("name = ").push_bind_unseparated(name);
        touched = true;
    }

    if let Some(description) = payload.description {
        separated
            .push("description = ")
            .push_bind_unseparated(description);
        touched = true;
    }

    if let Some(project_type) = payload.project_type {
        separated
            .push("project_type = ")
            .push_bind_unseparated(project_type.as_str().to_string());
        touched = true;
    }

    if let Some(importance) = payload.importance_level {
        rules::ensure_importance(importance)?;
        separated
            .push("importance_level = ")
            .push_bind_unseparated(importance);
        touched = true;
    }

    if let Some(override_until) = payload.importance_override_until {
        separated
            .push("importance_override_until = ")
            .push_bind_unseparated(override_until);
        touched = true;
    }

    if let Some(deadline_type) = payload.deadline_type {
        separated
            .push("deadline_type = ")
            .push_bind_unseparated(deadline_type.as_str().to_string());
        touched = true;
    }

    if let Some(deadline_at) = payload.deadline_at {
        separated
            .push("deadline_at = ")
            .push_bind_unseparated(deadline_at);
        touched = true;
    }

    if let Some(outcome_title) = payload.outcome_title {
        if let Some(title) = outcome_title.as_deref()
            && title.trim().chars().count() > 300
        {
            return Err(AppError::Validation("项目最终成果标题过长".to_string()));
        }
        separated
            .push("outcome_title = ")
            .push_bind_unseparated(outcome_title);
        touched = true;
    }

    if let Some(outcome_description) = payload.outcome_description {
        separated
            .push("outcome_description = ")
            .push_bind_unseparated(outcome_description);
        touched = true;
    }

    if let Some(outcome_target_at) = payload.outcome_target_at {
        separated
            .push("outcome_target_at = ")
            .push_bind_unseparated(outcome_target_at);
        touched = true;
    }

    if let Some(weekly) = payload.weekly_min_minutes {
        if !(0..=10080).contains(&weekly) {
            return Err(AppError::Validation(
                "每周最低学习投入必须在 0–10080 分钟之间".to_string(),
            ));
        }
        separated
            .push("weekly_min_minutes = ")
            .push_bind_unseparated(weekly);
        touched = true;
    }

    if let Some(theory_enabled) = payload.theory_enabled {
        separated
            .push("theory_enabled = ")
            .push_bind_unseparated(theory_enabled);
        touched = true;
    }

    if let Some(practice_enabled) = payload.practice_enabled {
        separated
            .push("practice_enabled = ")
            .push_bind_unseparated(practice_enabled);
        touched = true;
    }

    if !touched {
        return Err(AppError::Validation("没有可更新的字段".to_string()));
    }

    separated.push_unseparated(", updated_at = now()");

    builder
        .push(" WHERE id = ")
        .push_bind(project_id)
        .push(" AND owner_id = ")
        .push_bind(owner_id)
        .push(format!(" RETURNING {PROJECT_COLUMNS}"));

    let row = builder
        .build_query_as::<ProjectRow>()
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;

    let item = ProjectItem::try_from(row)?;

    let importance_changed = current.importance_level != item.importance_level
        || current.importance_override_until != item.importance_override_until;
    let deadline_changed = current.deadline_type != item.deadline_type.as_str()
        || current.deadline_at != item.deadline_at;

    if importance_changed {
        event::record(
            &mut tx,
            owner_id,
            project_id,
            ProjectEventType::ImportanceChanged,
            Some(serde_json::json!({
                "importance_level": current.importance_level,
                "importance_override_until": current.importance_override_until,
            })),
            Some(serde_json::json!({
                "importance_level": item.importance_level,
                "importance_override_until": item.importance_override_until,
            })),
            None,
        )
        .await?;
    }

    if deadline_changed {
        event::record(
            &mut tx,
            owner_id,
            project_id,
            ProjectEventType::DeadlineChanged,
            Some(serde_json::json!({
                "deadline_type": current.deadline_type,
                "deadline_at": current.deadline_at,
            })),
            Some(serde_json::json!({
                "deadline_type": item.deadline_type.as_str(),
                "deadline_at": item.deadline_at,
            })),
            None,
        )
        .await?;
    }

    tx.commit().await?;

    Ok(item)
}

/// 生命周期动作的统一入口。
pub async fn apply_action(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    action: ProjectAction,
) -> AppResult<ProjectItem> {
    let mut tx = pool.begin().await?;
    let current = fetch_status_locked(&mut tx, owner_id, project_id).await?;

    let target = rules::transition(current, action).ok_or_else(|| {
        AppError::Conflict(format!(
            "项目当前状态 {} 不支持 {} 操作",
            current.as_str(),
            action.as_str()
        ))
    })?;

    let write_archived_at = rules::writes_archived_at(action);
    let reopen = rules::writes_reopened_at(action);

    let sql = format!(
        r#"
        UPDATE learning_projects
        SET status = $1,
            archived_at = CASE WHEN $2 THEN now() WHEN $3 THEN NULL ELSE archived_at END,
            reopened_at = CASE WHEN $3 THEN now() ELSE reopened_at END,
            updated_at = now()
        WHERE id = $4 AND owner_id = $5 AND status = $6
        RETURNING {PROJECT_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, ProjectRow>(sqlx::AssertSqlSafe(sql))
        .bind(target.as_str())
        .bind(write_archived_at)
        .bind(reopen)
        .bind(project_id)
        .bind(owner_id)
        .bind(current.as_str())
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::Conflict("项目状态已被并发修改，请重试".to_string()))?;

    let item = ProjectItem::try_from(row)?;
    let event_type = match action {
        ProjectAction::Archive => ProjectEventType::Archived,
        ProjectAction::Reopen => ProjectEventType::Reopened,
        _ => ProjectEventType::StatusChanged,
    };
    event::record(
        &mut tx,
        owner_id,
        project_id,
        event_type,
        Some(serde_json::json!({"status": current.as_str()})),
        Some(serde_json::json!({"status": target.as_str()})),
        Some(action.as_str()),
    )
    .await?;

    tx.commit().await?;

    Ok(item)
}

/// 修改 `fixed` 截止日期（D-04）。
///
/// v1 无审计表，`reason` 以结构化 WARN 日志落盘（ERD §8.1 step 9 的降级形态）。
pub async fn extend_deadline(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    payload: ExtendDeadlineRequest,
    request_id: &str,
) -> AppResult<ProjectItem> {
    let mut tx = pool.begin().await?;
    let current = fetch_row_locked(&mut tx, owner_id, project_id).await?;

    if DeadlineType::parse(&current.deadline_type)? != DeadlineType::Fixed {
        return Err(AppError::Validation(
            "仅 deadline_type=fixed 的项目可走改期流程；其余类型请用 PATCH".to_string(),
        ));
    }

    if payload.reason.trim().is_empty() {
        return Err(AppError::Validation("reason 不能为空".to_string()));
    }

    if let Some(old) = current.deadline_at
        && payload.new_deadline_at <= old
    {
        return Err(AppError::Validation(
            "new_deadline_at 必须晚于当前截止日期".to_string(),
        ));
    }

    let sql = format!(
        r#"
        UPDATE learning_projects
        SET deadline_at = $1, updated_at = now()
        WHERE id = $2 AND owner_id = $3
        RETURNING {PROJECT_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, ProjectRow>(sqlx::AssertSqlSafe(sql))
        .bind(payload.new_deadline_at)
        .bind(project_id)
        .bind(owner_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;

    let item = ProjectItem::try_from(row)?;
    event::record(
        &mut tx,
        owner_id,
        project_id,
        ProjectEventType::DeadlineChanged,
        Some(serde_json::json!({
            "deadline_type": current.deadline_type,
            "deadline_at": current.deadline_at,
        })),
        Some(serde_json::json!({
            "deadline_type": item.deadline_type.as_str(),
            "deadline_at": item.deadline_at,
        })),
        Some(payload.reason.as_str()),
    )
    .await?;

    audit::record(
        &mut tx,
        AuditEvent {
            actor_id: owner_id,
            action: audit::ACTION_PROJECT_EXTEND_DEADLINE,
            target_type: "project",
            target_id: Some(project_id),
            metadata: serde_json::json!({
                "old_deadline_at": current.deadline_at,
                "new_deadline_at": item.deadline_at,
                "reason": payload.reason.as_str(),
            }),
            request_id,
        },
    )
    .await?;

    tx.commit().await?;

    tracing::warn!(
        project_id = %project_id,
        owner_id = %owner_id,
        old_deadline_at = ?current.deadline_at,
        new_deadline_at = ?payload.new_deadline_at,
        reason = payload.reason.as_str(),
        "fixed 截止日期改期"
    );

    Ok(item)
}

/// 供其他模块复用的时间戳类型别名，避免各处重复引入 chrono
pub type Timestamp = DateTime<Utc>;
