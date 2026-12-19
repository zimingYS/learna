use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::{planning, projects, records};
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
        task_notes: row.task_notes,
        project_id: row.project_id,
        project_name: row.project_name,
        mode: row.mode,
        status: row.status,
        started_at: row.started_at,
        paused_at: row.paused_at,
        paused_seconds: row.paused_seconds,
        elapsed_seconds: row.elapsed_seconds,
        outcome: row.outcome,
        ended_at: row.ended_at,
        minutes: row.minutes,
        record_id: row.record_id,
        dependencies_met: row.dependencies_met,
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

async fn completion_response(
    pool: &PgPool,
    user_id: Uuid,
    row: FocusSessionRow,
) -> Result<CompleteFocusResponse, ServiceError> {
    let record_id = row
        .record_id
        .ok_or_else(|| ServiceError::internal("completed focus session has no record"))?;
    let record = records::get_record(pool, user_id, record_id).await?;
    Ok(CompleteFocusResponse {
        session: build_session(row),
        record,
    })
}

fn normalize_request_id(raw: Option<String>) -> Result<Option<String>, ServiceError> {
    match raw {
        None => Ok(None),
        Some(value) => {
            let value = value.trim().to_owned();
            if value.is_empty() {
                return Err(ServiceError::validation("requestId", "requestId 不能为空"));
            }
            if value.chars().count() > 128 {
                return Err(ServiceError::validation(
                    "requestId",
                    "requestId 不能超过 128 个字符",
                ));
            }
            Ok(Some(value))
        }
    }
}

fn net_elapsed_seconds(
    started_at: DateTime<Utc>,
    paused_at: Option<DateTime<Utc>>,
    paused_seconds: i32,
    now: DateTime<Utc>,
) -> i64 {
    let effective_end = paused_at.unwrap_or(now);
    let wall = (effective_end - started_at).num_seconds().max(0);
    (wall - i64::from(paused_seconds.max(0))).max(0)
}

fn validate_optional_text(
    value: &str,
    field: &'static str,
    label: &'static str,
    max_chars: usize,
) -> Result<(), ServiceError> {
    if value.chars().count() > max_chars {
        return Err(ServiceError::validation(
            field,
            format!("{label}不能超过 {max_chars} 个字符"),
        ));
    }
    Ok(())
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

pub async fn pause_focus(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<FocusSession, ServiceError> {
    let session = repo::find_session(pool, user_id, session_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if session.status != "running" {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能暂停",
        ));
    }
    if session.paused_at.is_some() {
        return Err(ServiceError::conflict(
            "focus_session_paused",
            "专注会话已暂停",
        ));
    }

    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let paused = repo::pause_tx(&mut transaction, user_id, session_id, now).await?;
    if !paused {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话状态已变化，请刷新后重试",
        ));
    }
    transaction.commit().await?;
    load_session(pool, user_id, session_id).await
}

pub async fn resume_focus(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<FocusSession, ServiceError> {
    let session = repo::find_session(pool, user_id, session_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if session.status != "running" {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能继续",
        ));
    }
    if session.paused_at.is_none() {
        return Err(ServiceError::conflict(
            "focus_session_not_paused",
            "专注会话未暂停",
        ));
    }

    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let resumed = repo::resume_tx(&mut transaction, user_id, session_id, now).await?;
    if !resumed {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话状态已变化，请刷新后重试",
        ));
    }
    transaction.commit().await?;
    load_session(pool, user_id, session_id).await
}

pub async fn complete_focus(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    session_id: Uuid,
    request: CompleteFocusRequest,
) -> Result<CompleteFocusResponse, ServiceError> {
    let request_id = normalize_request_id(request.request_id)?;
    let outcome = request.outcome.unwrap_or_else(|| "note_only".to_owned());
    if !matches!(
        outcome.as_str(),
        "completed" | "continue" | "stuck" | "note_only"
    ) {
        return Err(ServiceError::validation(
            "outcome",
            "outcome 只能是 completed、continue、stuck 或 note_only",
        ));
    }

    let stop_point = request.stop_point.unwrap_or_default().trim().to_owned();
    let question = request.question.unwrap_or_default().trim().to_owned();
    if outcome == "continue" && stop_point.is_empty() {
        return Err(ServiceError::validation(
            "stopPoint",
            "请填写下次继续的起点",
        ));
    }
    validate_optional_text(&stop_point, "stopPoint", "续学点", 1000)?;
    if outcome == "stuck" && question.is_empty() {
        return Err(ServiceError::validation("question", "请写下卡住的问题"));
    }
    validate_optional_text(&question, "question", "问题", 2000)?;

    let note = request.note.unwrap_or_default().trim().to_owned();
    validate_optional_text(&note, "note", "记录说明", 5000)?;

    let selected_project_id = if outcome == "note_only" {
        match request.project_id {
            Some(project_id) => {
                projects::ensure_project_writable(pool, user_id, project_id).await?;
                Some(project_id)
            }
            None => None,
        }
    } else {
        None
    };

    if let Some(request_id) = request_id.as_deref()
        && let Some(existing) = repo::find_by_completion_request(pool, user_id, request_id).await?
    {
        if existing.id != session_id {
            return Err(ServiceError::conflict(
                "focus_request_conflict",
                "requestId 已用于其他专注会话",
            ));
        }
        return completion_response(pool, user_id, existing).await;
    }

    let session = repo::find_session(pool, user_id, session_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if session.status != "running" {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能再次完成",
        ));
    }
    if outcome == "completed"
        && !planning::task_dependencies_met(pool, user_id, session.task_id).await?
    {
        return Err(ServiceError::conflict(
            "task_dependencies_incomplete",
            "前置任务尚未完成，不能完成该任务",
        ));
    }

    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let current = repo::find_session_for_update_tx(&mut transaction, user_id, session_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if current.status != "running" {
        let same_request = request_id.is_some() && current.completion_request_id == request_id;
        drop(transaction);
        if same_request {
            return completion_response(pool, user_id, current).await;
        }
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能再次完成",
        ));
    }

    let elapsed_seconds = net_elapsed_seconds(
        current.started_at,
        current.paused_at,
        current.paused_seconds,
        now,
    )
    .min(i64::from(i32::MAX)) as i32;
    let minutes = match request.minutes {
        Some(minutes) if (1..=1440).contains(&minutes) => minutes,
        Some(_) => {
            return Err(ServiceError::validation(
                "minutes",
                "minutes 必须在 1 到 1440 之间",
            ));
        }
        None => ((i64::from(elapsed_seconds) + 59) / 60).clamp(1, 1440) as i32,
    };
    let content = if note.is_empty() {
        match outcome.as_str() {
            "completed" => format!("完成了：{}", current.task_title),
            "continue" => format!("下次继续：{stop_point}"),
            "stuck" => format!("卡住了：{question}"),
            _ => format!("专注学习：{}", current.task_title),
        }
    } else {
        note
    };

    let record_project_id = selected_project_id.unwrap_or(current.project_id);
    let record_id = records::create_focus_record_tx(
        &mut transaction,
        user_id,
        timezone,
        record_project_id,
        content,
        minutes,
        request_id.as_deref(),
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
        elapsed_seconds,
        &outcome,
        request_id.as_deref(),
        now,
    )
    .await?;
    if !completed {
        return Err(ServiceError::conflict(
            "focus_session_not_running",
            "专注会话已结束，不能再次完成",
        ));
    }

    match outcome.as_str() {
        "completed" => {
            let task_completed =
                projects::complete_task_in_tx(&mut transaction, user_id, current.task_id, now)
                    .await?;
            if !task_completed {
                return Err(ServiceError::internal(
                    "task disappeared while completing focus",
                ));
            }
            planning::complete_planned_for_task_tx(&mut transaction, user_id, current.task_id, now)
                .await?;
        }
        "continue" => {
            let updated = projects::set_task_resume_point_tx(
                &mut transaction,
                user_id,
                current.task_id,
                &stop_point,
                now,
            )
            .await?;
            if !updated {
                return Err(ServiceError::internal(
                    "task disappeared while saving resume point",
                ));
            }
        }
        "stuck" => {
            repo::insert_learning_question_tx(
                &mut transaction,
                new_id(),
                user_id,
                current.project_id,
                current.task_id,
                session_id,
                &question,
                now,
            )
            .await?;
        }
        _ => {}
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
