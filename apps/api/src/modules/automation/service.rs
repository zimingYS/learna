use chrono::{DateTime, Datelike, Duration, NaiveDate, Timelike, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::shared::clock::{current_learning_date, learning_date_in_timezone};
use crate::shared::error::ServiceError;
use crate::shared::id::new_id;
use crate::shared::parse::parse_learning_date;

use super::model::{
    CreateVacationRequest, MarkAllResult, Notification, NotificationList, ReminderSettings,
    UpdateReminderSettingsRequest, UpdateVacationRequest, Vacation, VacationList,
};

#[derive(Debug, FromRow)]
struct ReminderRow {
    daily_brief_enabled: bool,
    daily_brief_time: String,
    task_reminders_enabled: bool,
    task_reminder_lead_minutes: i32,
    deadline_t24: bool,
    deadline_t2: bool,
    quiet_start: String,
    quiet_end: String,
    hard_deadline_during_quiet: bool,
    hard_deadline_during_vacation: bool,
}

impl From<ReminderRow> for ReminderSettings {
    fn from(row: ReminderRow) -> Self {
        Self {
            daily_brief_enabled: row.daily_brief_enabled,
            daily_brief_time: row.daily_brief_time,
            task_reminders_enabled: row.task_reminders_enabled,
            task_reminder_lead_minutes: row.task_reminder_lead_minutes,
            deadline_t24: row.deadline_t24,
            deadline_t2: row.deadline_t2,
            quiet_start: row.quiet_start,
            quiet_end: row.quiet_end,
            hard_deadline_during_quiet: row.hard_deadline_during_quiet,
            hard_deadline_during_vacation: row.hard_deadline_during_vacation,
        }
    }
}

fn parse_hm(raw: &str, field: &str) -> Result<i32, ServiceError> {
    let bytes = raw.as_bytes();
    if bytes.len() != 5 || bytes[2] != b':' {
        return Err(ServiceError::validation(field, "时间格式须为 HH:MM"));
    }
    let Ok(hour) = raw[0..2].parse::<i32>() else {
        return Err(ServiceError::validation(field, "时间格式须为 HH:MM"));
    };
    let Ok(minute) = raw[3..5].parse::<i32>() else {
        return Err(ServiceError::validation(field, "时间格式须为 HH:MM"));
    };
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) {
        return Err(ServiceError::validation(field, "时间超出范围"));
    }
    Ok(hour * 60 + minute)
}

fn validate_settings(settings: &ReminderSettings) -> Result<(), ServiceError> {
    parse_hm(&settings.daily_brief_time, "dailyBriefTime")?;
    parse_hm(&settings.quiet_start, "quietStart")?;
    parse_hm(&settings.quiet_end, "quietEnd")?;
    if !(0..=1440).contains(&settings.task_reminder_lead_minutes) {
        return Err(ServiceError::validation(
            "taskReminderLeadMinutes",
            "提前分钟数须在 0–1440 之间",
        ));
    }
    Ok(())
}

fn quiet_now(local_minutes: i32, start: &str, end: &str) -> bool {
    let (Ok(start), Ok(end)) = (parse_hm(start, "quietStart"), parse_hm(end, "quietEnd")) else {
        return false;
    };
    if start == end {
        return false;
    }
    if start < end {
        local_minutes >= start && local_minutes < end
    } else {
        local_minutes >= start || local_minutes < end
    }
}

fn validate_note(note: Option<&str>) -> Result<Option<String>, ServiceError> {
    let Some(raw) = note else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.chars().count() > 200 {
        return Err(ServiceError::validation("note", "备注不能超过 200 个字符"));
    }
    Ok(if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    })
}

pub async fn get_reminder_settings(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<ReminderSettings, ServiceError> {
    let row = sqlx::query_as::<_, ReminderRow>(
        "SELECT daily_brief_enabled, daily_brief_time, task_reminders_enabled, \
                task_reminder_lead_minutes, deadline_t24, deadline_t2, quiet_start, quiet_end, \
                hard_deadline_during_quiet, hard_deadline_during_vacation \
         FROM reminder_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(ReminderSettings::from).unwrap_or_default())
}

pub async fn update_reminder_settings(
    pool: &PgPool,
    user_id: Uuid,
    request: UpdateReminderSettingsRequest,
) -> Result<ReminderSettings, ServiceError> {
    let current = get_reminder_settings(pool, user_id).await?;
    let next = ReminderSettings {
        daily_brief_enabled: request
            .daily_brief_enabled
            .unwrap_or(current.daily_brief_enabled),
        daily_brief_time: request.daily_brief_time.unwrap_or(current.daily_brief_time),
        task_reminders_enabled: request
            .task_reminders_enabled
            .unwrap_or(current.task_reminders_enabled),
        task_reminder_lead_minutes: request
            .task_reminder_lead_minutes
            .unwrap_or(current.task_reminder_lead_minutes),
        deadline_t24: request.deadline_t24.unwrap_or(current.deadline_t24),
        deadline_t2: request.deadline_t2.unwrap_or(current.deadline_t2),
        quiet_start: request.quiet_start.unwrap_or(current.quiet_start),
        quiet_end: request.quiet_end.unwrap_or(current.quiet_end),
        hard_deadline_during_quiet: request
            .hard_deadline_during_quiet
            .unwrap_or(current.hard_deadline_during_quiet),
        hard_deadline_during_vacation: request
            .hard_deadline_during_vacation
            .unwrap_or(current.hard_deadline_during_vacation),
    };
    validate_settings(&next)?;
    sqlx::query(
        "INSERT INTO reminder_settings \
         (user_id, daily_brief_enabled, daily_brief_time, task_reminders_enabled, \
          task_reminder_lead_minutes, deadline_t24, deadline_t2, quiet_start, quiet_end, \
          hard_deadline_during_quiet, hard_deadline_during_vacation, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, now()) \
         ON CONFLICT (user_id) DO UPDATE SET \
          daily_brief_enabled = $2, daily_brief_time = $3, task_reminders_enabled = $4, \
          task_reminder_lead_minutes = $5, deadline_t24 = $6, deadline_t2 = $7, \
          quiet_start = $8, quiet_end = $9, hard_deadline_during_quiet = $10, \
          hard_deadline_during_vacation = $11, updated_at = now()",
    )
    .bind(user_id)
    .bind(next.daily_brief_enabled)
    .bind(&next.daily_brief_time)
    .bind(next.task_reminders_enabled)
    .bind(next.task_reminder_lead_minutes)
    .bind(next.deadline_t24)
    .bind(next.deadline_t2)
    .bind(&next.quiet_start)
    .bind(&next.quiet_end)
    .bind(next.hard_deadline_during_quiet)
    .bind(next.hard_deadline_during_vacation)
    .execute(pool)
    .await?;
    Ok(next)
}

pub async fn list_vacations(pool: &PgPool, user_id: Uuid) -> Result<VacationList, ServiceError> {
    let items = sqlx::query_as::<_, Vacation>(
        "SELECT id, start_date, end_date, note, created_at, updated_at \
         FROM vacations WHERE user_id = $1 ORDER BY start_date DESC, id DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(VacationList { items })
}

pub async fn create_vacation(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    request: CreateVacationRequest,
) -> Result<Vacation, ServiceError> {
    let now = Utc::now();
    let today_text = current_learning_date(timezone, now)
        .map_err(|error| ServiceError::internal(error.to_string()))?;
    let today = parse_learning_date(&today_text, "date")?;
    let start_date = request.start_date.unwrap_or(today);
    if let Some(end_date) = request.end_date
        && end_date < start_date
    {
        return Err(ServiceError::validation(
            "endDate",
            "结束日期不能早于开始日期",
        ));
    }
    let note = validate_note(request.note.as_deref())?;
    let row = sqlx::query_as::<_, Vacation>(
        "INSERT INTO vacations (id, user_id, start_date, end_date, note, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $6) \
         RETURNING id, start_date, end_date, note, created_at, updated_at",
    )
    .bind(new_id())
    .bind(user_id)
    .bind(start_date)
    .bind(request.end_date)
    .bind(note)
    .bind(now)
    .fetch_one(pool)
    .await?;
    release_non_hard_plan_items(pool, user_id, start_date, request.end_date).await?;
    Ok(row)
}

/// Vacations pause learning obligations: planned items inside the period return
/// to the backlog, except items tied to a hard deadline (goal/project due date).
async fn release_non_hard_plan_items(
    pool: &PgPool,
    user_id: Uuid,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
) -> Result<u64, sqlx::Error> {
    let rows: Vec<(Uuid, Uuid, NaiveDate)> = sqlx::query_as(
        "SELECT p.id, p.task_id, p.planned_for \
         FROM plan_items p \
         JOIN tasks t ON t.id = p.task_id \
         LEFT JOIN goals g ON g.id = t.goal_id \
         JOIN projects pr ON pr.id = t.project_id \
         WHERE p.user_id = $1 AND p.status = 'planned' \
           AND p.planned_for >= $2 \
           AND ($3::date IS NULL OR p.planned_for <= $3) \
           AND g.due_date IS NULL AND pr.due_date IS NULL",
    )
    .bind(user_id)
    .bind(start_date)
    .bind(end_date)
    .fetch_all(pool)
    .await?;
    if rows.is_empty() {
        return Ok(0);
    }
    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    for (plan_item_id, task_id, planned_for) in &rows {
        sqlx::query(
            "UPDATE plan_items SET status = 'cancelled', updated_at = $3 \
             WHERE id = $1 AND user_id = $2 AND status = 'planned'",
        )
        .bind(plan_item_id)
        .bind(user_id)
        .bind(now)
        .execute(&mut *transaction)
        .await?;
        sqlx::query(
            "INSERT INTO plan_item_events \
             (id, user_id, plan_item_id, task_id, event_type, from_date, to_date, created_at) \
             VALUES ($1, $2, $3, $4, 'cancelled', $5, NULL, $6)",
        )
        .bind(new_id())
        .bind(user_id)
        .bind(plan_item_id)
        .bind(task_id)
        .bind(planned_for)
        .bind(now)
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(rows.len() as u64)
}

pub async fn update_vacation(
    pool: &PgPool,
    user_id: Uuid,
    vacation_id: Uuid,
    request: UpdateVacationRequest,
) -> Result<Vacation, ServiceError> {
    let current = sqlx::query_as::<_, Vacation>(
        "SELECT id, start_date, end_date, note, created_at, updated_at \
         FROM vacations WHERE id = $1 AND user_id = $2",
    )
    .bind(vacation_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or(ServiceError::NotFound)?;
    let end_date = request.end_date.unwrap_or(current.end_date);
    if let Some(end_date) = end_date
        && end_date < current.start_date
    {
        return Err(ServiceError::validation(
            "endDate",
            "结束日期不能早于开始日期",
        ));
    }
    let note = match request.note {
        Some(note) => validate_note(note.as_deref())?,
        None => current.note,
    };
    let row = sqlx::query_as::<_, Vacation>(
        "UPDATE vacations SET end_date = $3, note = $4, updated_at = $5 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, start_date, end_date, note, created_at, updated_at",
    )
    .bind(vacation_id)
    .bind(user_id)
    .bind(end_date)
    .bind(note)
    .bind(Utc::now())
    .fetch_one(pool)
    .await?;
    release_non_hard_plan_items(pool, user_id, current.start_date, end_date).await?;
    Ok(row)
}

pub async fn delete_vacation(
    pool: &PgPool,
    user_id: Uuid,
    vacation_id: Uuid,
) -> Result<(), ServiceError> {
    let result = sqlx::query("DELETE FROM vacations WHERE id = $1 AND user_id = $2")
        .bind(vacation_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

pub async fn list_notifications(
    pool: &PgPool,
    user_id: Uuid,
    unread_only: bool,
) -> Result<NotificationList, ServiceError> {
    let items = sqlx::query_as::<_, Notification>(
        "SELECT id, project_id, kind, title, body, related_type, related_id, created_at, read_at \
         FROM notifications WHERE user_id = $1 AND dismissed_at IS NULL \
           AND ($2 = FALSE OR read_at IS NULL) \
         ORDER BY created_at DESC, id DESC LIMIT 100",
    )
    .bind(user_id)
    .bind(unread_only)
    .fetch_all(pool)
    .await?;
    let unread_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM notifications \
         WHERE user_id = $1 AND read_at IS NULL AND dismissed_at IS NULL",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(NotificationList {
        items,
        unread_count,
    })
}

pub async fn mark_notification_read(
    pool: &PgPool,
    user_id: Uuid,
    notification_id: Uuid,
) -> Result<(), ServiceError> {
    let result = sqlx::query(
        "UPDATE notifications SET read_at = COALESCE(read_at, now()) \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(notification_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

pub async fn mark_all_read(pool: &PgPool, user_id: Uuid) -> Result<MarkAllResult, ServiceError> {
    let result = sqlx::query(
        "UPDATE notifications SET read_at = now() \
         WHERE user_id = $1 AND read_at IS NULL AND dismissed_at IS NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(MarkAllResult {
        updated: result.rows_affected(),
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn insert_notification(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
    kind: &str,
    title: &str,
    body: &str,
    related_type: Option<&str>,
    related_id: Option<Uuid>,
    dedupe_key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO notifications \
         (id, user_id, project_id, kind, title, body, related_type, related_id, dedupe_key, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now()) \
         ON CONFLICT (user_id, dedupe_key) WHERE dedupe_key IS NOT NULL DO NOTHING",
    )
    .bind(new_id())
    .bind(user_id)
    .bind(project_id)
    .bind(kind)
    .bind(title)
    .bind(body)
    .bind(related_type)
    .bind(related_id)
    .bind(dedupe_key)
    .execute(pool)
    .await?;
    Ok(())
}

async fn on_vacation(pool: &PgPool, user_id: Uuid, date: NaiveDate) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vacations \
         WHERE user_id = $1 AND start_date <= $2 AND (end_date IS NULL OR end_date >= $2)",
    )
    .bind(user_id)
    .bind(date)
    .fetch_one(pool)
    .await?;
    Ok(count > 0)
}

async fn create_daily_brief_notifications(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    now: DateTime<Utc>,
) -> Result<(), ServiceError> {
    let settings = get_reminder_settings(pool, user_id).await?;
    let Ok(parsed_tz) = timezone.parse::<chrono_tz::Tz>() else {
        return Ok(());
    };
    let local = now.with_timezone(&parsed_tz);
    let local_minutes = local.hour() as i32 * 60 + local.minute() as i32;
    let today_text = current_learning_date(timezone, now)
        .map_err(|error| ServiceError::internal(error.to_string()))?;
    let today = parse_learning_date(&today_text, "date")?;
    let vacation = on_vacation(pool, user_id, today).await?;
    let quiet = quiet_now(local_minutes, &settings.quiet_start, &settings.quiet_end);
    for day_offset in 0..2 {
        let date = today + Duration::days(day_offset);
        if day_offset == 0 {
            if !settings.daily_brief_enabled
                || vacation
                || quiet
                || local_minutes < parse_hm(&settings.daily_brief_time, "dailyBriefTime")?
            {
                continue;
            }
            let planned: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM plan_items \
                 WHERE user_id = $1 AND planned_for = $2 AND status = 'planned'",
            )
            .bind(user_id)
            .bind(date)
            .fetch_one(pool)
            .await?;
            let due_goals: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM goals WHERE user_id = $1 AND due_date = $2 AND completed_at IS NULL",
            )
            .bind(user_id)
            .bind(date)
            .fetch_one(pool)
            .await?;
            let overdue: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM plan_items \
                 WHERE user_id = $1 AND planned_for < $2 AND status = 'planned'",
            )
            .bind(user_id)
            .bind(date)
            .fetch_one(pool)
            .await?;
            let review_due: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM cards WHERE user_id = $1 AND state <> 'new' AND due_date <= $2",
            )
            .bind(user_id)
            .bind(date)
            .fetch_one(pool)
            .await?;
            let review_overdue: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM cards WHERE user_id = $1 AND state <> 'new' AND due_date < $2",
            )
            .bind(user_id)
            .bind(date)
            .fetch_one(pool)
            .await?;
            let review_new: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM cards WHERE user_id = $1 AND state = 'new' AND due_date <= $2",
            )
            .bind(user_id)
            .bind(date)
            .fetch_one(pool)
            .await?;
            if planned > 0 || due_goals > 0 || overdue > 0 || review_due > 0 || review_new > 0 {
                insert_notification(
                    pool,
                    user_id,
                    None,
                    "daily_brief",
                    "今日简报",
                    &format!(
                        "今天有 {planned} 个待办计划项、{due_goals} 个目标今天截止；另有 {overdue} 个逾期计划项；复习卡到期 {review_due} 张（逾期 {review_overdue} 张），可学新卡 {review_new} 张。"
                    ),
                    None,
                    None,
                    &format!("daily_brief:{date}"),
                )
                .await?;
            }
        }
    }
    let deadline_allowed = (!quiet || settings.hard_deadline_during_quiet)
        && (!vacation || settings.hard_deadline_during_vacation);
    if !deadline_allowed {
        return Ok(());
    }
    let goals: Vec<(Uuid, Uuid, String, NaiveDate)> = sqlx::query_as(
        "SELECT id, project_id, title, due_date FROM goals \
         WHERE user_id = $1 AND completed_at IS NULL AND due_date BETWEEN $2 AND $3",
    )
    .bind(user_id)
    .bind(today)
    .bind(today + Duration::days(1))
    .fetch_all(pool)
    .await?;
    for (goal_id, project_id, title, due_date) in goals {
        if due_date == today + Duration::days(1) && settings.deadline_t24 {
            insert_notification(
                pool,
                user_id,
                Some(project_id),
                "goal_deadline",
                "目标明天截止",
                &format!("「{title}」将于明天到期。"),
                Some("goal"),
                Some(goal_id),
                &format!("goal_deadline24:{goal_id}:{due_date}"),
            )
            .await?;
        }
        if due_date == today && settings.deadline_t2 {
            insert_notification(
                pool,
                user_id,
                Some(project_id),
                "goal_deadline",
                "目标今天截止",
                &format!("「{title}」将于今天到期。"),
                Some("goal"),
                Some(goal_id),
                &format!("goal_deadline2:{goal_id}:{due_date}"),
            )
            .await?;
        }
    }
    Ok(())
}

pub async fn run_due(pool: &PgPool, now: DateTime<Utc>) -> Result<(), ServiceError> {
    let users: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, timezone FROM users")
        .fetch_all(pool)
        .await?;
    for (user_id, timezone) in users {
        if let Err(error) = create_daily_brief_notifications(pool, user_id, &timezone, now).await {
            tracing::warn!(%error, %user_id, "reminder generation failed");
        }
    }
    Ok(())
}

pub async fn tick(
    pool: &PgPool,
    ai_config: &crate::config::AiProviderConfig,
    now: DateTime<Utc>,
) -> Result<(), ServiceError> {
    run_due(pool, now).await?;
    if let Err(error) = crate::modules::ai::run_due_preauthorizations(pool, now).await {
        tracing::warn!(%error, "preauthorization scheduler failed");
    }
    let users: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, timezone FROM users")
        .fetch_all(pool)
        .await?;
    for (user_id, timezone) in users {
        let Ok(parsed_tz) = timezone.parse::<chrono_tz::Tz>() else {
            continue;
        };
        if now
            .with_timezone(&parsed_tz)
            .weekday()
            .num_days_from_monday()
            != 0
        {
            continue;
        }
        let Ok(today) = learning_date_in_timezone(&timezone, now) else {
            continue;
        };
        if let Err(error) =
            crate::modules::reports::service::run_weekly_reports(pool, ai_config, user_id, today)
                .await
        {
            tracing::warn!(%error, %user_id, "weekly report generation failed");
        }
        if today.day() == 1
            && let Err(error) =
                crate::modules::reports::service::run_monthly_reports(pool, ai_config, user_id)
                    .await
        {
            tracing::warn!(%error, %user_id, "monthly report generation failed");
        }
    }
    Ok(())
}
