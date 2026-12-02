//! 计划活动与学习记录链接：多对多，链接本身不代表计划完成。
//!
//! 归属通过计划/学习记录两侧的 `owner_id` 推导，表不存 `owner_id`；
//! 计划有项目时要求学习记录的主要项目一致（ADR-035 D-192）。

use sqlx::PgPool;
use uuid::Uuid;

use super::dto::{
    LinkSessionRequest, ScheduledActivitySessionItem, ScheduledActivitySessionListData,
};
use crate::shared::{AppError, AppResult};

/// 列出某计划已关联的学习记录摘要。
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    activity_id: Uuid,
) -> AppResult<ScheduledActivitySessionListData> {
    ensure_activity_owned(pool, owner_id, activity_id).await?;

    let items = sqlx::query_as::<_, ScheduledActivitySessionItem>(
        "SELECT sas.learning_session_id, sas.linked_at, ls.title, ls.started_at, \
                ls.ended_at, ls.duration_minutes, ls.primary_project_id \
         FROM scheduled_activity_sessions sas \
         JOIN learning_sessions ls ON ls.id = sas.learning_session_id \
         WHERE sas.scheduled_activity_id = $1 \
         ORDER BY sas.linked_at, sas.learning_session_id",
    )
    .bind(activity_id)
    .fetch_all(pool)
    .await?;

    Ok(ScheduledActivitySessionListData { items })
}

/// 建立链接：校验两侧归属与项目一致，重复链接返回 409。
pub async fn link(
    pool: &PgPool,
    owner_id: Uuid,
    activity_id: Uuid,
    req: &LinkSessionRequest,
) -> AppResult<ScheduledActivitySessionItem> {
    let activity_project = ensure_activity_owned(pool, owner_id, activity_id).await?;

    let session_project = sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT primary_project_id FROM learning_sessions \
         WHERE id = $1 AND owner_id = $2 AND deleted_at IS NULL",
    )
    .bind(req.learning_session_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("学习活动不存在".to_string()))?;

    // 计划无项目（自由学习）时只要求同一 owner；有项目时主要项目必须一致
    if let Some(project_id) = activity_project
        && session_project != Some(project_id)
    {
        return Err(AppError::Validation(
            "学习记录的主要项目与计划项目不一致".to_string(),
        ));
    }

    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS( \
             SELECT 1 FROM scheduled_activity_sessions \
             WHERE scheduled_activity_id = $1 AND learning_session_id = $2 \
         )",
    )
    .bind(activity_id)
    .bind(req.learning_session_id)
    .fetch_one(pool)
    .await?;

    if exists {
        return Err(AppError::Conflict("该学习记录已关联到此计划".to_string()));
    }

    sqlx::query(
        "INSERT INTO scheduled_activity_sessions (scheduled_activity_id, learning_session_id) \
         VALUES ($1, $2)",
    )
    .bind(activity_id)
    .bind(req.learning_session_id)
    .execute(pool)
    .await?;

    fetch_item(pool, activity_id, req.learning_session_id).await
}

/// 解除链接：只删关联行，保留计划与学习记录。
pub async fn unlink(
    pool: &PgPool,
    owner_id: Uuid,
    activity_id: Uuid,
    session_id: Uuid,
) -> AppResult<()> {
    ensure_activity_owned(pool, owner_id, activity_id).await?;

    let affected = sqlx::query(
        "DELETE FROM scheduled_activity_sessions \
         WHERE scheduled_activity_id = $1 AND learning_session_id = $2",
    )
    .bind(activity_id)
    .bind(session_id)
    .execute(pool)
    .await?
    .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound("计划与学习记录的链接不存在".to_string()));
    }
    Ok(())
}

/// 计划存在且属于当前用户，返回其 `project_id`（可为空）。
async fn ensure_activity_owned(
    pool: &PgPool,
    owner_id: Uuid,
    activity_id: Uuid,
) -> AppResult<Option<Uuid>> {
    sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT project_id FROM scheduled_activities WHERE id = $1 AND owner_id = $2",
    )
    .bind(activity_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("计划活动不存在".to_string()))
}

async fn fetch_item(
    pool: &PgPool,
    activity_id: Uuid,
    session_id: Uuid,
) -> AppResult<ScheduledActivitySessionItem> {
    sqlx::query_as::<_, ScheduledActivitySessionItem>(
        "SELECT sas.learning_session_id, sas.linked_at, ls.title, ls.started_at, \
                ls.ended_at, ls.duration_minutes, ls.primary_project_id \
         FROM scheduled_activity_sessions sas \
         JOIN learning_sessions ls ON ls.id = sas.learning_session_id \
         WHERE sas.scheduled_activity_id = $1 AND sas.learning_session_id = $2",
    )
    .bind(activity_id)
    .bind(session_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Internal("链接写入后读取失败".to_string()))
}
