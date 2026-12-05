//! 服务端学习计时器（P0）：开始 / 暂停 / 恢复 / 结束 / 取消。
//!
//! 一个用户只有一个活动计时器；有效时长由服务端根据 started_at、
//! accumulated_seconds、last_resumed_at 计算，暂停时间不计入。

use chrono::{Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::learning_session::dto::{
    CreateSessionRequest, SessionContentInput, SessionTimerFinishRequest, SessionTimerItem,
    SessionTimerRow, SessionTimerRow as TimerRow, SessionTimerStartRequest,
};
use crate::modules::learning_session::service as session_service;
use crate::shared::{AppError, AppResult};

pub async fn current(pool: &PgPool, owner_id: Uuid) -> AppResult<Option<SessionTimerItem>> {
    let Some(row) = fetch_row(pool, owner_id).await? else {
        return Ok(None);
    };
    let contents = fetch_contents(pool, row.id).await?;
    Ok(Some(SessionTimerItem::from_row(row, contents)?))
}

pub async fn start(
    pool: &PgPool,
    owner_id: Uuid,
    payload: SessionTimerStartRequest,
) -> AppResult<SessionTimerItem> {
    if fetch_row(pool, owner_id).await?.is_some() {
        return Err(AppError::Conflict(
            "已有进行中的学习计时器，请先暂停或结束当前会话".to_string(),
        ));
    }
    validate_context(
        pool,
        owner_id,
        payload.primary_project_id,
        payload.stage_id,
        payload.task_id,
    )
    .await?;
    for content_id in &payload.content_ids {
        ensure_content_owned(pool, owner_id, *content_id).await?;
    }

    let activity_type = payload
        .activity_type
        .as_deref()
        .unwrap_or("theory")
        .to_string();
    if !["theory", "practice", "review", "mixed", "other"].contains(&activity_type.as_str()) {
        return Err(AppError::Validation("学习类型不合法".to_string()));
    }

    let row = sqlx::query_as::<_, TimerRow>(
        r#"
        INSERT INTO learning_session_timers
            (owner_id, title, activity_type, primary_project_id, stage_id, task_id, state, started_at, last_resumed_at)
        VALUES ($1, $2, $3, $4, $5, $6, 'running', now(), now())
        RETURNING id, title, activity_type, primary_project_id, stage_id, task_id,
                  state, started_at, accumulated_seconds, last_resumed_at
        "#,
    )
    .bind(owner_id)
    .bind(payload.title.as_deref().map(str::trim).filter(|value| !value.is_empty()))
    .bind(&activity_type)
    .bind(payload.primary_project_id)
    .bind(payload.stage_id)
    .bind(payload.task_id)
    .fetch_one(pool)
    .await?;

    for content_id in &payload.content_ids {
        sqlx::query(
            "INSERT INTO learning_session_timer_contents (timer_id, content_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(row.id)
        .bind(content_id)
        .execute(pool)
        .await?;
    }

    let contents = fetch_contents(pool, row.id).await?;
    SessionTimerItem::from_row(row, contents)
}

pub async fn pause(pool: &PgPool, owner_id: Uuid, timer_id: Uuid) -> AppResult<SessionTimerItem> {
    let row = fetch_row_by_id(pool, owner_id, timer_id).await?;
    if row.state == "running" {
        sqlx::query(
            r#"
            UPDATE learning_session_timers
            SET accumulated_seconds = accumulated_seconds
                    + GREATEST(0, EXTRACT(EPOCH FROM (now() - last_resumed_at)))::bigint,
                state = 'paused',
                last_resumed_at = NULL,
                updated_at = now()
            WHERE id = $1 AND owner_id = $2
            "#,
        )
        .bind(timer_id)
        .bind(owner_id)
        .execute(pool)
        .await?;
    }
    reload(pool, owner_id, timer_id).await
}

pub async fn resume(pool: &PgPool, owner_id: Uuid, timer_id: Uuid) -> AppResult<SessionTimerItem> {
    let row = fetch_row_by_id(pool, owner_id, timer_id).await?;
    if row.state != "running" {
        sqlx::query(
            "UPDATE learning_session_timers SET state = 'running', last_resumed_at = now(), updated_at = now() \
             WHERE id = $1 AND owner_id = $2",
        )
        .bind(timer_id)
        .bind(owner_id)
        .execute(pool)
        .await?;
    }
    reload(pool, owner_id, timer_id).await
}

pub async fn finish(
    pool: &PgPool,
    owner_id: Uuid,
    timer_id: Uuid,
    payload: SessionTimerFinishRequest,
) -> AppResult<crate::modules::learning_session::dto::SessionDetailItem> {
    let row = fetch_row_by_id(pool, owner_id, timer_id).await?;
    let effective_seconds = effective_seconds(&row);
    let duration = payload
        .duration_minutes
        .unwrap_or_else(|| ((effective_seconds as f64) / 60.0).round().max(1.0) as i32);

    let contents = if payload.contents.is_empty() {
        fetch_contents(pool, timer_id)
            .await?
            .into_iter()
            .map(|content_id| SessionContentInput {
                content_id,
                contribution_type: "covered".to_string(),
                note: None,
            })
            .collect()
    } else {
        payload.contents
    };

    let minimum_end = row.started_at + Duration::minutes(duration as i64);
    let ended_at = if Utc::now() < minimum_end {
        minimum_end
    } else {
        Utc::now()
    };
    let create = CreateSessionRequest {
        title: payload.title.flatten().or(row.title),
        activity_type: Some(row.activity_type),
        started_at: row.started_at,
        ended_at,
        duration_minutes: Some(duration),
        primary_project_id: row.primary_project_id,
        stage_id: row.stage_id,
        related_project_ids: Vec::new(),
        contents,
        tasks: payload.tasks,
        summary: payload.summary.flatten(),
        what_done: payload.what_done.flatten(),
        problems: payload.problems.flatten(),
        next_steps: payload.next_steps.flatten(),
        created_source: Some("timer".to_string()),
    };
    let created = session_service::create(pool, owner_id, create).await?;

    sqlx::query("DELETE FROM learning_session_timers WHERE id = $1 AND owner_id = $2")
        .bind(timer_id)
        .bind(owner_id)
        .execute(pool)
        .await?;
    Ok(created)
}

pub async fn cancel(pool: &PgPool, owner_id: Uuid, timer_id: Uuid) -> AppResult<()> {
    let affected =
        sqlx::query("DELETE FROM learning_session_timers WHERE id = $1 AND owner_id = $2")
            .bind(timer_id)
            .bind(owner_id)
            .execute(pool)
            .await?
            .rows_affected();
    if affected == 0 {
        return Err(AppError::NotFound("计时会话不存在".to_string()));
    }
    Ok(())
}

async fn reload(pool: &PgPool, owner_id: Uuid, timer_id: Uuid) -> AppResult<SessionTimerItem> {
    let row = fetch_row_by_id(pool, owner_id, timer_id).await?;
    let contents = fetch_contents(pool, timer_id).await?;
    SessionTimerItem::from_row(row, contents)
}

async fn fetch_row(pool: &PgPool, owner_id: Uuid) -> AppResult<Option<TimerRow>> {
    sqlx::query_as::<_, TimerRow>(
        r#"
        SELECT id, title, activity_type, primary_project_id, stage_id, task_id,
               state, started_at, accumulated_seconds, last_resumed_at
        FROM learning_session_timers WHERE owner_id = $1
        "#,
    )
    .bind(owner_id)
    .fetch_optional(pool)
    .await
    .map_err(Into::into)
}

async fn fetch_row_by_id(pool: &PgPool, owner_id: Uuid, timer_id: Uuid) -> AppResult<TimerRow> {
    fetch_row(pool, owner_id)
        .await?
        .filter(|row| row.id == timer_id)
        .ok_or_else(|| AppError::NotFound("计时会话不存在".to_string()))
}

async fn fetch_contents(pool: &PgPool, timer_id: Uuid) -> AppResult<Vec<Uuid>> {
    sqlx::query_scalar::<_, Uuid>(
        "SELECT content_id FROM learning_session_timer_contents WHERE timer_id = $1 ORDER BY content_id",
    )
    .bind(timer_id)
    .fetch_all(pool)
    .await
    .map_err(Into::into)
}

fn effective_seconds(row: &SessionTimerRow) -> i64 {
    if row.state == "running" {
        let running = row
            .last_resumed_at
            .map(|at| (Utc::now() - at).num_seconds().max(0))
            .unwrap_or(0);
        row.accumulated_seconds as i64 + running
    } else {
        row.accumulated_seconds as i64
    }
}

async fn validate_context(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Option<Uuid>,
    stage_id: Option<Uuid>,
    task_id: Option<Uuid>,
) -> AppResult<()> {
    if let Some(project_id) = project_id {
        ensure_project_owned(pool, owner_id, project_id).await?;
    }
    if let Some(stage_id) = stage_id {
        let exists = sqlx::query_scalar::<_, i32>(
            "SELECT 1 FROM stages s JOIN learning_projects p ON p.id = s.project_id \
             WHERE s.id = $1 AND p.owner_id = $2",
        )
        .bind(stage_id)
        .bind(owner_id)
        .fetch_optional(pool)
        .await?
        .is_some();
        if !exists {
            return Err(AppError::NotFound("阶段不存在".to_string()));
        }
    }
    if let Some(task_id) = task_id {
        let exists = sqlx::query_scalar::<_, i32>(
            "SELECT 1 FROM learning_tasks t JOIN learning_projects p ON p.id = t.project_id \
             WHERE t.id = $1 AND p.owner_id = $2",
        )
        .bind(task_id)
        .bind(owner_id)
        .fetch_optional(pool)
        .await?
        .is_some();
        if !exists {
            return Err(AppError::NotFound("任务不存在".to_string()));
        }
    }
    Ok(())
}

async fn ensure_project_owned(pool: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<()> {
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

async fn ensure_content_owned(pool: &PgPool, owner_id: Uuid, content_id: Uuid) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM learning_contents WHERE id = $1 AND owner_id = $2",
    )
    .bind(content_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .is_some();
    if !exists {
        return Err(AppError::NotFound("学习内容不存在".to_string()));
    }
    Ok(())
}
