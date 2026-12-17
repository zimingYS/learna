use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects;
use crate::modules::records;
use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;

use super::model::{
    CompleteFocusRequest, CompleteFocusResponse, CurrentFocusResponse, FocusSession,
    StartFocusRequest,
};
use super::repo::{self, FocusSessionRow};

fn build_session(row: FocusSessionRow) -> FocusSession {
    FocusSession {
        id: row.id,
        task_id: row.task_id,
        task_title: row.task_title,
        project_id: row.project_id,
        project_name: row.project_name,
        mode: row.mode,
        status: row.status,
        started_at: row.started_at,
        ended_at: row.ended_at,
        minutes: row.minutes,
        record_id: row.record_id,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

async fn load_session(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<FocusSession, ServiceError> {
    let row = repo::find_session(pool, user_id, session_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    Ok(build_session(row))
}

pub async fn get_current(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<CurrentFocusResponse, ServiceError> {
    let session = repo::find_running(pool, user_id).await?.map(build_session);
    Ok(CurrentFocusResponse { session })
}

pub async fn start_focus(
    pool: &PgPool,
    user_id: Uuid,
    request: StartFocusRequest,
) -> Result<FocusSession, ServiceError> {
    let task_id = request
        .task_id
        .ok_or_else(|| ServiceError::validation("taskId", "taskId 不能为空"))?;
    let mode = match request.mode.as_deref() {
        None => "timer",
        Some("timer") => "timer",
        Some("pomodoro") => "pomodoro",
        Some(_) => {
            return Err(ServiceError::validation(
                "mode",
                "mode 只能是 timer 或 pomodoro",
            ));
        }
    };

    let task = projects::fetch_task(pool, user_id, task_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if task.completed_at.is_some() {
        return Err(ServiceError::conflict(
            "task_completed",
            "已完成的任务不能开始专注",
        ));
    }
    if repo::find_running(pool, user_id).await?.is_some() {
        return Err(ServiceError::conflict(
            "focus_session_running",
            "已有进行中的专注会话",
        ));
    }

    let now = Utc::now();
    let id = new_id();
    match repo::insert_running(pool, user_id, id, task_id, mode, now, now).await {
        Ok(()) => {}
        Err(error) if is_unique_violation(&error) => {
            return Err(ServiceError::conflict(
                "focus_session_running",
                "已有进行中的专注会话",
            ));
        }
        Err(error) => return Err(ServiceError::Database(error)),
    }
    load_session(pool, user_id, id).await
}

pub async fn complete_focus(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    session_id: Uuid,
    request: CompleteFocusRequest,
) -> Result<CompleteFocusResponse, ServiceError> {
    let session = repo::find_session(pool, user_id, session_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if session.status != "running" {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能再次完成",
        ));
    }
    let now = Utc::now();

    let minutes = match request.minutes {
        Some(minutes) if (1..=1440).contains(&minutes) => minutes,
        Some(_) => {
            return Err(ServiceError::validation(
                "minutes",
                "minutes 必须在 1 到 1440 之间",
            ));
        }
        None => (now - session.started_at).num_minutes().clamp(1, 1440) as i32,
    };

    let content = match request.note {
        Some(note) => note.trim().to_owned(),
        None => String::new(),
    };
    let content = if content.is_empty() {
        format!("专注学习：{}", session.task_title)
    } else if content.chars().count() > 5000 {
        return Err(ServiceError::validation(
            "note",
            "note 不能超过 5000 个字符",
        ));
    } else {
        content
    };

    let mut transaction = pool.begin().await?;
    let current = repo::find_session_for_update_tx(&mut transaction, user_id, session_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if current.status != "running" {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能再次完成",
        ));
    }

    let record_id = records::create_focus_record_tx(
        &mut transaction,
        user_id,
        timezone,
        current.project_id,
        content,
        minutes,
        now,
    )
    .await?;
    let completed = repo::complete_tx(
        &mut transaction,
        user_id,
        session_id,
        record_id,
        now,
        minutes,
        now,
    )
    .await?;
    if !completed {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能再次完成",
        ));
    }
    transaction.commit().await?;

    let session = load_session(pool, user_id, session_id).await?;
    let record = records::get_record(pool, user_id, record_id).await?;
    Ok(CompleteFocusResponse { session, record })
}

pub async fn cancel_focus(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<(), ServiceError> {
    let session = repo::find_session(pool, user_id, session_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if session.status != "running" {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能取消",
        ));
    }

    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let cancelled = repo::cancel_tx(&mut transaction, user_id, session_id, now, now).await?;
    if !cancelled {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能取消",
        ));
    }
    transaction.commit().await?;
    Ok(())
}
