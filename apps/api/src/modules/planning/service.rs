use chrono::{Datelike, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::availability;
use crate::modules::practice;
use crate::modules::projects::{self, ProjectRef, Task};
use crate::modules::qa;
use crate::shared::clock::current_learning_date;
use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;
use crate::shared::parse::parse_learning_date;

use super::model::{
    CreatePlanItemRequest, PlanCapacity, PlanItem, PlanResponse, ReviewLoad, SetQaModeRequest,
    UpdatePlanItemRequest,
};
use super::repo::{self, PlanItemRow};

fn current_date(timezone: &str) -> Result<NaiveDate, ServiceError> {
    let current = current_learning_date(timezone, Utc::now())
        .map_err(|error| ServiceError::internal(error.to_string()))?;
    parse_learning_date(&current, "date")
}

/// A learning date inside any vacation period of the account.
pub async fn date_in_vacation(
    pool: &PgPool,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM vacations WHERE user_id = $1 \
         AND start_date <= $2 AND (end_date IS NULL OR end_date >= $2))",
    )
    .bind(user_id)
    .bind(date)
    .fetch_one(pool)
    .await
}

async fn ensure_planning_day_allowed(
    pool: &PgPool,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<(), ServiceError> {
    if date_in_vacation(pool, user_id, date).await? {
        return Err(ServiceError::conflict(
            "vacation_day",
            "该学习日在假期内，假期不安排新的学习计划",
        ));
    }
    Ok(())
}

async fn expand_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    row: PlanItemRow,
    current_date: NaiveDate,
) -> Result<PlanItem, ServiceError> {
    let task: Task = projects::fetch_task(pool, user_id, row.task_id)
        .await?
        .ok_or_else(|| ServiceError::internal("plan item references a missing task"))?;
    let project: ProjectRef = projects::fetch_project_ref(pool, user_id, task.project_id)
        .await?
        .ok_or_else(|| ServiceError::internal("task references a missing project"))?;
    let dependencies_met = repo::task_dependencies_met(pool, user_id, row.task_id).await?;

    Ok(PlanItem {
        id: row.id,
        planned_for: row.planned_for,
        status: row.status.clone(),
        completed_at: row.completed_at,
        pinned_at: row.pinned_at,
        overdue: row.status == "planned" && row.planned_for < current_date,
        dependencies_met,
        task,
        project,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

pub async fn get_plan(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    date: Option<&str>,
    project_id: Option<Uuid>,
) -> Result<PlanResponse, ServiceError> {
    let today = current_date(timezone)?;
    let date: NaiveDate = match date {
        Some(raw) => parse_learning_date(raw, "date")?,
        None => today,
    };

    if let Some(project_id) = project_id
        && projects::fetch_project_ref(pool, user_id, project_id)
            .await?
            .is_none()
    {
        return Err(ServiceError::NotFound);
    }

    let rows = repo::list_plan_items_for_date(pool, user_id, date).await?;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let item = expand_plan_item(pool, user_id, row, today).await?;
        if project_id.is_none_or(|wanted| item.project.id == wanted) {
            items.push(item);
        }
    }

    let overdue_rows = repo::list_overdue_planned(pool, user_id, today).await?;
    let mut overdue_items = Vec::with_capacity(overdue_rows.len());
    for row in overdue_rows {
        let item = expand_plan_item(pool, user_id, row, today).await?;
        if project_id.is_none_or(|wanted| item.project.id == wanted) {
            overdue_items.push(item);
        }
    }

    let weekday = date.weekday().num_days_from_monday() as i16;
    let available = availability::capacity_minutes(pool, user_id, weekday).await?;
    let configured = available.is_some();
    let available_minutes = i32::from(available.unwrap_or(0));
    let planned_minutes = repo::planned_minutes_for_date(pool, user_id, date).await?;
    let (review_due, review_overdue, review_new, review_total) =
        practice::service::review_load(pool, user_id, timezone, project_id).await?;
    let review_minutes = review_total;
    let remaining_minutes = i64::from(available_minutes) - planned_minutes - review_minutes;
    let capacity = PlanCapacity {
        configured,
        available_minutes,
        planned_minutes,
        remaining_minutes,
        overloaded: configured && planned_minutes + review_minutes > i64::from(available_minutes),
    };
    let review_load = ReviewLoad {
        due: review_due,
        overdue: review_overdue,
        new_available: review_new,
        total: review_total,
        estimated_minutes: review_minutes,
    };

    let qa_mode = qa::qa_mode_for_date(pool, user_id, date).await?;
    let open_question_count = qa::open_question_count(pool, user_id, project_id).await?;

    Ok(PlanResponse {
        date,
        items,
        capacity,
        overdue_items,
        review_load,
        qa_mode,
        open_question_count,
    })
}

pub async fn set_qa_mode(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    request: SetQaModeRequest,
) -> Result<PlanResponse, ServiceError> {
    let today = current_date(timezone)?;
    let date = match request.date.as_deref() {
        Some(raw) => parse_learning_date(raw, "date")?,
        None => today,
    };
    let enabled = request
        .enabled
        .ok_or_else(|| ServiceError::validation("enabled", "请明确是否切换答疑日"))?;
    qa::set_qa_mode(pool, user_id, date, enabled).await?;
    let date_text = date.format("%Y-%m-%d").to_string();
    get_plan(pool, user_id, timezone, Some(&date_text), None).await
}

pub async fn create_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    request: CreatePlanItemRequest,
) -> Result<PlanItem, ServiceError> {
    let task_id = request
        .task_id
        .ok_or_else(|| ServiceError::validation("taskId", "taskId 不能为空"))?;
    let planned_for = match request.planned_for.as_deref() {
        Some(raw) => parse_learning_date(raw, "plannedFor")?,
        None => {
            return Err(ServiceError::validation(
                "plannedFor",
                "plannedFor 不能为空",
            ));
        }
    };

    ensure_planning_day_allowed(pool, user_id, planned_for).await?;
    let task = projects::fetch_task(pool, user_id, task_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if task.completed_at.is_some() {
        return Err(ServiceError::TaskCompleted);
    }
    if repo::find_planned_for_task(pool, user_id, task_id)
        .await?
        .is_some()
    {
        return Err(ServiceError::TaskAlreadyPlanned);
    }

    let now = Utc::now();
    let id = new_id();
    let mut transaction = pool.begin().await?;
    let row =
        match repo::insert_plan_item_tx(&mut transaction, user_id, id, task_id, planned_for, now)
            .await
        {
            Ok(row) => row,
            Err(error) if is_unique_violation(&error) => {
                return Err(ServiceError::TaskAlreadyPlanned);
            }
            Err(error) => return Err(ServiceError::Database(error)),
        };
    repo::insert_event_tx(
        &mut transaction,
        new_id(),
        user_id,
        row.id,
        row.task_id,
        "created",
        None,
        Some(row.planned_for),
        now,
    )
    .await?;
    transaction.commit().await?;

    expand_plan_item(pool, user_id, row, current_date(timezone)?).await
}

pub async fn pin_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    plan_item_id: Uuid,
) -> Result<PlanItem, ServiceError> {
    let current = repo::find_plan_item(pool, user_id, plan_item_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if current.status != "planned" {
        return Err(ServiceError::PlanItemNotEditable);
    }
    let today = current_date(timezone)?;
    if current.planned_for < today {
        return Err(ServiceError::conflict(
            "plan_item_overdue",
            "逾期计划需先移到今天，再设为今日主任务",
        ));
    }
    if !repo::task_dependencies_met(pool, user_id, current.task_id).await? {
        return Err(ServiceError::conflict(
            "task_dependencies_incomplete",
            "前置任务尚未完成，无法设为主任务",
        ));
    }

    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let row = match repo::pin_plan_item_tx(
        &mut transaction,
        user_id,
        plan_item_id,
        current.planned_for,
        now,
    )
    .await
    {
        Ok(Some(row)) => row,
        Ok(None) => return Err(ServiceError::PlanItemNotEditable),
        Err(error) if is_unique_violation(&error) => {
            return Err(ServiceError::conflict(
                "plan_item_pin_conflict",
                "同一天只能有一项主任务，请刷新后重试",
            ));
        }
        Err(error) => return Err(ServiceError::Database(error)),
    };
    transaction.commit().await?;

    expand_plan_item(pool, user_id, row, today).await
}

pub async fn unpin_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    plan_item_id: Uuid,
) -> Result<PlanItem, ServiceError> {
    let current = repo::find_plan_item(pool, user_id, plan_item_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if current.status != "planned" {
        return Err(ServiceError::PlanItemNotEditable);
    }

    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let row = repo::unpin_plan_item_tx(&mut transaction, user_id, plan_item_id, now)
        .await?
        .ok_or(ServiceError::PlanItemNotEditable)?;
    transaction.commit().await?;

    expand_plan_item(pool, user_id, row, current_date(timezone)?).await
}

pub async fn update_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    plan_item_id: Uuid,
    request: UpdatePlanItemRequest,
) -> Result<PlanItem, ServiceError> {
    let current = repo::find_plan_item(pool, user_id, plan_item_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if current.status != "planned" {
        return Err(ServiceError::PlanItemNotEditable);
    }
    let planned_for = request
        .planned_for
        .as_deref()
        .ok_or_else(|| ServiceError::validation("plannedFor", "plannedFor 不能为空"))
        .and_then(|raw| parse_learning_date(raw, "plannedFor"))?;
    ensure_planning_day_allowed(pool, user_id, planned_for).await?;

    let now = Utc::now();
    let changed = current.planned_for != planned_for;
    let mut transaction = pool.begin().await?;
    let row =
        repo::update_planned_for_tx(&mut transaction, user_id, plan_item_id, planned_for, now)
            .await?
            .ok_or(ServiceError::PlanItemNotEditable)?;
    if changed {
        repo::insert_event_tx(
            &mut transaction,
            new_id(),
            user_id,
            plan_item_id,
            row.task_id,
            "rescheduled",
            Some(current.planned_for),
            Some(planned_for),
            now,
        )
        .await?;
    }
    transaction.commit().await?;

    expand_plan_item(pool, user_id, row, current_date(timezone)?).await
}

pub async fn complete_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    plan_item_id: Uuid,
) -> Result<PlanItem, ServiceError> {
    let current = repo::find_plan_item(pool, user_id, plan_item_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if current.status != "planned" {
        return Err(ServiceError::PlanItemNotEditable);
    }
    if !repo::task_dependencies_met(pool, user_id, current.task_id).await? {
        return Err(ServiceError::conflict(
            "task_dependencies_incomplete",
            "前置任务尚未完成，无法完成该计划项",
        ));
    }

    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let row = repo::complete_in_tx(&mut transaction, user_id, plan_item_id, now)
        .await?
        .ok_or(ServiceError::PlanItemNotEditable)?;
    let task_completed =
        projects::complete_task_in_tx(&mut transaction, user_id, row.task_id, now).await?;
    if !task_completed {
        return Err(ServiceError::internal(
            "task disappeared while completing a plan item",
        ));
    }
    repo::insert_event_tx(
        &mut transaction,
        new_id(),
        user_id,
        plan_item_id,
        row.task_id,
        "completed",
        Some(row.planned_for),
        None,
        now,
    )
    .await?;
    transaction.commit().await?;

    expand_plan_item(pool, user_id, row, current_date(timezone)?).await
}

/// Complete every planned item for a task as part of a focus-completion
/// transaction, keeping plan-item events in sync with the task state.
pub async fn complete_planned_for_task_tx(
    connection: &mut sqlx::PgConnection,
    user_id: Uuid,
    task_id: Uuid,
    completed_at: chrono::DateTime<Utc>,
) -> Result<(), ServiceError> {
    let rows =
        repo::complete_planned_for_task_tx(connection, user_id, task_id, completed_at).await?;
    for row in rows {
        repo::insert_event_tx(
            connection,
            new_id(),
            user_id,
            row.id,
            row.task_id,
            "completed",
            Some(row.planned_for),
            None,
            completed_at,
        )
        .await?;
    }
    Ok(())
}

pub async fn task_dependencies_met(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
) -> Result<bool, ServiceError> {
    Ok(repo::task_dependencies_met(pool, user_id, task_id).await?)
}

pub async fn cancel_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    plan_item_id: Uuid,
) -> Result<(), ServiceError> {
    let current = repo::find_plan_item(pool, user_id, plan_item_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if current.status != "planned" {
        return Err(ServiceError::PlanItemNotEditable);
    }

    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let cancelled = repo::cancel_planned_tx(&mut transaction, user_id, plan_item_id, now).await?;
    if !cancelled {
        return Err(ServiceError::PlanItemNotEditable);
    }
    repo::insert_event_tx(
        &mut transaction,
        new_id(),
        user_id,
        plan_item_id,
        current.task_id,
        "cancelled",
        Some(current.planned_for),
        None,
        now,
    )
    .await?;
    transaction.commit().await?;
    Ok(())
}
