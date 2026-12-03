//! 计划活动服务：手工 CRUD、引用校验、冲突检测与状态流转。
//!
//! 计划 ≠ 实际：本服务不写 `learning_sessions`，`completed` 只是计划状态。

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::dto::{
    ActivityQuery, CreateScheduledActivityRequest, ScheduledActivityDto, ScheduledActivityListData,
    ScheduledActivityRow, UpdateScheduledActivityRequest,
};
use super::rules;
use crate::shared::enums::{ScheduleActivityStatus, ScheduleActivityType};
use crate::shared::{AppError, AppResult};

#[derive(Debug, sqlx::FromRow)]
struct ActivityLockRow {
    scheduled_date: NaiveDate,
    starts_at: Option<DateTime<Utc>>,
    ends_at: Option<DateTime<Utc>>,
    planned_minutes: i32,
    status: String,
    task_id: Option<Uuid>,
    review_item_id: Option<Uuid>,
    content_id: Option<Uuid>,
    project_id: Option<Uuid>,
}

pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &ActivityQuery,
) -> AppResult<ScheduledActivityListData> {
    let range = rules::resolve_range(query.from.as_deref(), query.to.as_deref())?;
    let status = query
        .status
        .as_deref()
        .map(rules::parse_status)
        .transpose()?
        .map(|value| value.as_str().to_string());

    let rows = sqlx::query_as::<_, ScheduledActivityRow>(
        "SELECT sa.id, sa.scheduled_date, sa.starts_at, sa.ends_at, sa.planned_minutes, \
                sa.activity_type, sa.task_id, sa.review_item_id, sa.content_id, sa.project_id, \
                COALESCE(lt.title, lc.title, rlc.title) AS title, \
                sa.status, sa.source \
         FROM scheduled_activities sa \
         LEFT JOIN learning_tasks lt ON lt.id = sa.task_id \
         LEFT JOIN learning_contents lc ON lc.id = sa.content_id \
         LEFT JOIN review_items ri ON ri.id = sa.review_item_id \
         LEFT JOIN learning_contents rlc ON rlc.id = ri.content_id \
         WHERE sa.owner_id = $1 AND sa.scheduled_date BETWEEN $2 AND $3 \
           AND ($4::text IS NULL OR sa.status = $4) \
           AND ($5::uuid IS NULL OR sa.project_id = $5) \
         ORDER BY sa.scheduled_date, sa.starts_at NULLS LAST, sa.id",
    )
    .bind(owner_id)
    .bind(range.from)
    .bind(range.to)
    .bind(status.as_deref())
    .bind(query.project_id)
    .fetch_all(&mut *conn)
    .await?;

    let items = rows
        .into_iter()
        .map(row_to_dto)
        .collect::<AppResult<Vec<_>>>()?;
    Ok(ScheduledActivityListData { items })
}

pub async fn fetch(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<ScheduledActivityDto> {
    let row = sqlx::query_as::<_, ScheduledActivityRow>(
        "SELECT sa.id, sa.scheduled_date, sa.starts_at, sa.ends_at, sa.planned_minutes, \
                sa.activity_type, sa.task_id, sa.review_item_id, sa.content_id, sa.project_id, \
                COALESCE(lt.title, lc.title, rlc.title) AS title, \
                sa.status, sa.source \
         FROM scheduled_activities sa \
         LEFT JOIN learning_tasks lt ON lt.id = sa.task_id \
         LEFT JOIN learning_contents lc ON lc.id = sa.content_id \
         LEFT JOIN review_items ri ON ri.id = sa.review_item_id \
         LEFT JOIN learning_contents rlc ON rlc.id = ri.content_id \
         WHERE sa.id = $1 AND sa.owner_id = $2",
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| AppError::NotFound("计划活动不存在".to_string()))?;

    row_to_dto(row)
}

pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    req: &CreateScheduledActivityRequest,
) -> AppResult<ScheduledActivityDto> {
    let scheduled_date = rules::parse_date_arg(&req.scheduled_date)?;
    let starts_at = req
        .starts_at
        .as_deref()
        .map(rules::parse_datetime)
        .transpose()?;
    let ends_at = req
        .ends_at
        .as_deref()
        .map(rules::parse_datetime)
        .transpose()?;
    rules::validate_interval(starts_at, ends_at)?;
    let planned_minutes = rules::parse_minutes(req.planned_minutes)?;
    let activity_type = rules::parse_activity_type(&req.activity_type)?;
    rules::validate_reference_shape(activity_type, req.task_id, req.review_item_id)?;

    let mut tx = pool.begin().await?;
    ensure_references_owned(
        &mut tx,
        owner_id,
        activity_type,
        req.task_id,
        req.review_item_id,
        req.content_id,
    )
    .await?;

    let project_id = resolve_project_id(
        &mut tx,
        owner_id,
        req.task_id,
        req.review_item_id,
        req.content_id,
        req.project_id.map(Some),
    )
    .await?;

    if !req.allow_conflict.unwrap_or(false) {
        ensure_no_conflict(&mut tx, owner_id, scheduled_date, starts_at, ends_at, None).await?;
    }

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO scheduled_activities \
         (owner_id, scheduled_date, starts_at, ends_at, planned_minutes, activity_type, \
          task_id, review_item_id, content_id, project_id, status, source) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'scheduled', 'user') \
         RETURNING id",
    )
    .bind(owner_id)
    .bind(scheduled_date)
    .bind(starts_at)
    .bind(ends_at)
    .bind(planned_minutes)
    .bind(activity_type.as_str())
    .bind(req.task_id)
    .bind(req.review_item_id)
    .bind(req.content_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, id).await
}

pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    id: Uuid,
    req: &UpdateScheduledActivityRequest,
) -> AppResult<ScheduledActivityDto> {
    if req.activity_type.is_some()
        || req.task_id.is_some()
        || req.review_item_id.is_some()
        || req.content_id.is_some()
    {
        return Err(AppError::Validation(
            "计划活动的类型与引用不可修改，请删除后重建".to_string(),
        ));
    }
    if req.scheduled_date.is_none()
        && req.starts_at.is_none()
        && req.ends_at.is_none()
        && req.planned_minutes.is_none()
        && req.status.is_none()
        && req.project_id.is_none()
    {
        return Err(AppError::Validation("至少提供一个可更新字段".to_string()));
    }

    let mut tx = pool.begin().await?;
    let current = sqlx::query_as::<_, ActivityLockRow>(
        "SELECT scheduled_date, starts_at, ends_at, planned_minutes, status, \
                task_id, review_item_id, content_id, project_id \
         FROM scheduled_activities WHERE id = $1 AND owner_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("计划活动不存在".to_string()))?;

    let current_status = rules::parse_status(&current.status)?;
    let next_status = match req.status.as_deref() {
        Some(value) => Some(rules::parse_status(value)?),
        None => None,
    };
    let transition = match next_status {
        Some(next) => Some(rules::validate_status_transition(current_status, next)?),
        None => None,
    };
    let status = match (&transition, next_status) {
        (Some(rules::StatusTransition::Apply), Some(next)) => next,
        _ => current_status,
    };

    let has_non_status_change = req.scheduled_date.is_some()
        || req.starts_at.is_some()
        || req.ends_at.is_some()
        || req.planned_minutes.is_some()
        || req.project_id.is_some();
    if has_non_status_change {
        rules::ensure_editable(current_status)?;
    }

    // 引用不可修改，用当前记录的引用校验新项目的一致性
    let project_id = match req.project_id {
        None => current.project_id,
        Some(_) => {
            resolve_project_id(
                &mut tx,
                owner_id,
                current.task_id,
                current.review_item_id,
                current.content_id,
                req.project_id,
            )
            .await?
        }
    };

    let scheduled_date = match req.scheduled_date.as_deref() {
        Some(value) => rules::parse_date_arg(value)?,
        None => current.scheduled_date,
    };
    let starts_at = match &req.starts_at {
        Some(value) => value.as_deref().map(rules::parse_datetime).transpose()?,
        None => current.starts_at,
    };
    let ends_at = match &req.ends_at {
        Some(value) => value.as_deref().map(rules::parse_datetime).transpose()?,
        None => current.ends_at,
    };
    rules::validate_interval(starts_at, ends_at)?;

    let planned_minutes = match req.planned_minutes {
        Some(value) => rules::parse_minutes(value)?,
        None => current.planned_minutes,
    };

    let changed = scheduled_date != current.scheduled_date
        || starts_at != current.starts_at
        || ends_at != current.ends_at
        || planned_minutes != current.planned_minutes
        || status != current_status
        || project_id != current.project_id;
    if !changed {
        tx.commit().await?;
        let mut conn = pool.acquire().await?;
        return fetch(&mut conn, owner_id, id).await;
    }

    if !req.allow_conflict.unwrap_or(false) {
        ensure_no_conflict(
            &mut tx,
            owner_id,
            scheduled_date,
            starts_at,
            ends_at,
            Some(id),
        )
        .await?;
    }

    sqlx::query(
        "UPDATE scheduled_activities SET \
         scheduled_date = $1, starts_at = $2, ends_at = $3, planned_minutes = $4, status = $5, \
         project_id = $6 \
         WHERE id = $7",
    )
    .bind(scheduled_date)
    .bind(starts_at)
    .bind(ends_at)
    .bind(planned_minutes)
    .bind(status.as_str())
    .bind(project_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, id).await
}

pub async fn delete(conn: &mut PgConnection, owner_id: Uuid, id: Uuid) -> AppResult<()> {
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM scheduled_activities WHERE id = $1 AND owner_id = $2",
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?;

    let status = status.ok_or_else(|| AppError::NotFound("计划活动不存在".to_string()))?;
    rules::ensure_deletable(rules::parse_status(&status)?)?;

    sqlx::query("DELETE FROM scheduled_activities WHERE id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

async fn ensure_references_owned(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    activity_type: ScheduleActivityType,
    task_id: Option<Uuid>,
    review_item_id: Option<Uuid>,
    content_id: Option<Uuid>,
) -> AppResult<()> {
    if let Some(task_id) = task_id {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS( \
                 SELECT 1 FROM learning_tasks t \
                 JOIN learning_projects p ON p.id = t.project_id \
                 WHERE t.id = $1 AND t.deleted_at IS NULL AND p.owner_id = $2 \
             )",
        )
        .bind(task_id)
        .bind(owner_id)
        .fetch_one(&mut **tx)
        .await?;
        if !exists {
            return Err(AppError::Validation(
                "关联任务不存在、已删除或不属于当前用户".to_string(),
            ));
        }
    }

    if let Some(review_item_id) = review_item_id {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS( \
                 SELECT 1 FROM review_items \
                 WHERE id = $1 AND owner_id = $2 AND status = 'active' \
             )",
        )
        .bind(review_item_id)
        .bind(owner_id)
        .fetch_one(&mut **tx)
        .await?;
        if !exists {
            return Err(AppError::Validation(
                "关联复习项不存在、非 active 或不属于当前用户".to_string(),
            ));
        }
    }

    if let Some(content_id) = content_id {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM learning_contents WHERE id = $1 AND owner_id = $2)",
        )
        .bind(content_id)
        .bind(owner_id)
        .fetch_one(&mut **tx)
        .await?;
        if !exists {
            return Err(AppError::Validation(
                "关联内容不存在或不属于当前用户".to_string(),
            ));
        }
    }

    let _ = activity_type;
    Ok(())
}

async fn ensure_no_conflict(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    scheduled_date: NaiveDate,
    starts_at: Option<DateTime<Utc>>,
    ends_at: Option<DateTime<Utc>>,
    exclude_id: Option<Uuid>,
) -> AppResult<()> {
    let (Some(starts_at), Some(ends_at)) = (starts_at, ends_at) else {
        return Ok(());
    };

    let conflicts: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM scheduled_activities \
         WHERE owner_id = $1 AND scheduled_date = $2 \
           AND status IN ('proposed', 'scheduled') \
           AND starts_at IS NOT NULL AND ends_at IS NOT NULL \
           AND starts_at < $4 AND ends_at > $3 \
           AND ($5::uuid IS NULL OR id <> $5)",
    )
    .bind(owner_id)
    .bind(scheduled_date)
    .bind(starts_at)
    .bind(ends_at)
    .bind(exclude_id)
    .fetch_one(&mut **tx)
    .await?;

    if conflicts > 0 {
        return Err(AppError::Conflict(
            "该时间段与已有计划活动冲突；如确认覆盖，请传 allow_conflict=true".to_string(),
        ));
    }
    Ok(())
}

fn row_to_dto(row: ScheduledActivityRow) -> AppResult<ScheduledActivityDto> {
    Ok(ScheduledActivityDto {
        id: row.id,
        scheduled_date: row.scheduled_date,
        starts_at: row.starts_at,
        ends_at: row.ends_at,
        planned_minutes: row.planned_minutes,
        activity_type: ScheduleActivityType::parse(&row.activity_type)?,
        task_id: row.task_id,
        review_item_id: row.review_item_id,
        content_id: row.content_id,
        project_id: row.project_id,
        title: row.title,
        status: ScheduleActivityStatus::parse(&row.status)?,
        source: row.source,
    })
}
/// 解析并校验计划活动的项目上下文。
///
/// - 显式 `project_id` 必须属于当前用户；
/// - 关联任务时项目必须等于 `task.project_id`，未显式传时由任务推导；
/// - 关联复习项时项目必须等于其 `project_content.project_id`；
/// - 仅内容 / 自由学习且显式传项目时，内容必须已关联到该项目；
/// - 自由学习允许无项目。
///
/// `explicit` 为 `None` 表示未提供（保留推导），`Some(None)` 表示显式清空。
async fn resolve_project_id(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    task_id: Option<Uuid>,
    review_item_id: Option<Uuid>,
    content_id: Option<Uuid>,
    explicit: Option<Option<Uuid>>,
) -> AppResult<Option<Uuid>> {
    let has_explicit = explicit.is_some();
    let explicit_value = explicit.flatten();

    if let Some(project_id) = explicit_value {
        let owned: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2)",
        )
        .bind(project_id)
        .bind(owner_id)
        .fetch_one(&mut **tx)
        .await?;
        if !owned {
            return Err(AppError::Validation(
                "项目不存在或不属于当前用户".to_string(),
            ));
        }
    }

    let resolved = if let Some(task_id) = task_id {
        let task_project: Uuid =
            sqlx::query_scalar("SELECT project_id FROM learning_tasks WHERE id = $1")
                .bind(task_id)
                .fetch_optional(&mut **tx)
                .await?
                .ok_or_else(|| AppError::Validation("关联任务不存在或已删除".to_string()))?;
        if has_explicit && explicit_value != Some(task_project) {
            return Err(AppError::Validation(
                "project_id 与任务所属项目不一致".to_string(),
            ));
        }
        Some(task_project)
    } else if let Some(review_item_id) = review_item_id {
        let review_project: Option<Uuid> = sqlx::query_scalar(
            "SELECT pc.project_id FROM review_items ri \
             LEFT JOIN project_contents pc ON pc.id = ri.project_content_id \
             WHERE ri.id = $1",
        )
        .bind(review_item_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AppError::Validation("关联复习项不存在".to_string()))?;
        if has_explicit && explicit_value != review_project {
            return Err(AppError::Validation(
                "project_id 与复习项所属项目不一致".to_string(),
            ));
        }
        review_project
    } else {
        explicit_value
    };

    if let (Some(content_id), Some(project_id)) = (content_id, explicit_value) {
        let linked: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM project_contents WHERE project_id = $1 AND content_id = $2)",
        )
        .bind(project_id)
        .bind(content_id)
        .fetch_one(&mut **tx)
        .await?;
        if !linked {
            return Err(AppError::Validation("内容未关联到指定项目".to_string()));
        }
    }

    Ok(resolved)
}
