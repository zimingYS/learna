//! 提案应用：接受时在同一事务内执行目标领域变更。
//!
//! 不调用会自行 `begin()` 的目标模块 service，只复用纯规则与 SQL 条件（ADR-020 D-108）。

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::payload::{self, RoadmapChangePayload, ScheduleAction, ScheduleChangePayload};
use crate::modules::schedule::rules as schedule_rules;
use crate::shared::enums::ScheduleActivityStatus;
use crate::shared::{AppError, AppResult};

#[derive(Debug, sqlx::FromRow)]
struct ActivityLockRow {
    planned_minutes: i32,
    status: String,
}

pub(super) async fn schedule(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    proposal_id: Uuid,
    payload: &ScheduleChangePayload,
) -> AppResult<()> {
    let current = sqlx::query_as::<_, ActivityLockRow>(
        "SELECT planned_minutes, status FROM scheduled_activities \
         WHERE id = $1 AND owner_id = $2 FOR UPDATE",
    )
    .bind(payload.scheduled_activity_id)
    .bind(owner_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::NotFound("计划活动不存在".to_string()))?;

    let current_status = schedule_rules::parse_status(&current.status)?;
    schedule_rules::ensure_editable(current_status)?;

    match payload.action {
        ScheduleAction::Reschedule => {
            let date = payload
                .scheduled_date
                .as_deref()
                .ok_or_else(|| AppError::Validation("reschedule 缺少日期".to_string()))?;
            let date = schedule_rules::parse_date_arg(date)?;
            let starts_at = payload::parse_optional_datetime(payload.starts_at.as_deref())?;
            let ends_at = payload::parse_optional_datetime(payload.ends_at.as_deref())?;
            schedule_rules::validate_interval(starts_at, ends_at)?;
            let planned_minutes = match payload.planned_minutes {
                Some(value) => schedule_rules::parse_minutes(value)?,
                None => current.planned_minutes,
            };

            if starts_at.is_some() && ends_at.is_some() {
                ensure_no_conflict(
                    tx,
                    owner_id,
                    date,
                    starts_at,
                    ends_at,
                    payload.scheduled_activity_id,
                )
                .await?;
            }

            sqlx::query(
                "UPDATE scheduled_activities SET scheduled_date = $1, starts_at = $2, \
                 ends_at = $3, planned_minutes = $4, proposal_id = $5 WHERE id = $6",
            )
            .bind(date)
            .bind(starts_at)
            .bind(ends_at)
            .bind(planned_minutes)
            .bind(proposal_id)
            .bind(payload.scheduled_activity_id)
            .execute(&mut **tx)
            .await?;
        }
        ScheduleAction::ChangeDuration => {
            let minutes = payload
                .planned_minutes
                .ok_or_else(|| AppError::Validation("change_duration 缺少时长".to_string()))?;
            sqlx::query(
                "UPDATE scheduled_activities SET planned_minutes = $1, proposal_id = $2 \
                 WHERE id = $3",
            )
            .bind(minutes)
            .bind(proposal_id)
            .bind(payload.scheduled_activity_id)
            .execute(&mut **tx)
            .await?;
        }
        ScheduleAction::Cancel => {
            schedule_rules::validate_status_transition(
                current_status,
                ScheduleActivityStatus::Cancelled,
            )?;
            sqlx::query(
                "UPDATE scheduled_activities SET status = 'cancelled', proposal_id = $1 \
                 WHERE id = $2",
            )
            .bind(proposal_id)
            .bind(payload.scheduled_activity_id)
            .execute(&mut **tx)
            .await?;
        }
    }

    Ok(())
}

pub(super) async fn roadmap(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    payload: &RoadmapChangePayload,
) -> AppResult<Uuid> {
    let project_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2)",
    )
    .bind(payload.project_id)
    .bind(owner_id)
    .fetch_one(&mut **tx)
    .await?;
    if !project_exists {
        return Err(AppError::NotFound("项目不存在".to_string()));
    }

    if let Some(stage_id) = payload.stage_id {
        let stage_exists: bool = sqlx::query_scalar(
            "SELECT EXISTS( \
                 SELECT 1 FROM stages s JOIN roadmaps r ON r.id = s.roadmap_id \
                 WHERE s.id = $1 AND r.project_id = $2 \
             )",
        )
        .bind(stage_id)
        .bind(payload.project_id)
        .fetch_one(&mut **tx)
        .await?;
        if !stage_exists {
            return Err(AppError::Validation("stage_id 不属于该项目".to_string()));
        }
    }

    let title = crate::modules::roadmap::rules::ensure_title("title", &payload.title, 200)?;
    let priority = payload.priority.unwrap_or(3);

    let task_id: Uuid = sqlx::query_scalar(
        "INSERT INTO learning_tasks \
         (project_id, stage_id, title, description, status, priority, estimated_minutes, created_source) \
         VALUES ($1, $2, $3, $4, 'todo', $5, $6, 'ai') \
         RETURNING id",
    )
    .bind(payload.project_id)
    .bind(payload.stage_id)
    .bind(title)
    .bind(payload.description.as_deref())
    .bind(priority)
    .bind(payload.estimated_minutes)
    .fetch_one(&mut **tx)
    .await?;

    Ok(task_id)
}

async fn ensure_no_conflict(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    scheduled_date: NaiveDate,
    starts_at: Option<DateTime<Utc>>,
    ends_at: Option<DateTime<Utc>>,
    exclude_id: Uuid,
) -> AppResult<()> {
    let (Some(starts_at), Some(ends_at)) = (starts_at, ends_at) else {
        return Ok(());
    };

    let conflicts: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::BIGINT FROM scheduled_activities \
         WHERE owner_id = $1 AND scheduled_date = $2 \
           AND status IN ('proposed', 'scheduled') \
           AND starts_at IS NOT NULL AND ends_at IS NOT NULL \
           AND starts_at < $4 AND ends_at > $3 \
           AND id <> $5",
    )
    .bind(owner_id)
    .bind(scheduled_date)
    .bind(starts_at)
    .bind(ends_at)
    .bind(exclude_id)
    .fetch_one(&mut **tx)
    .await?;

    if conflicts > 0 {
        return Err(AppError::Conflict("该时间段与已有计划活动冲突".to_string()));
    }
    Ok(())
}
