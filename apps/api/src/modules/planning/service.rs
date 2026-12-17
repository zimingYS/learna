use chrono::{NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects::{self, ProjectRef, Task};
use crate::shared::clock::current_learning_date;
use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;
use crate::shared::parse::parse_learning_date;

use super::model::{CreatePlanItemRequest, PlanItem, PlanResponse, UpdatePlanItemRequest};
use super::repo::{self, PlanItemRow};

async fn expand_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    row: PlanItemRow,
) -> Result<PlanItem, ServiceError> {
    let task: Task = projects::fetch_task(pool, user_id, row.task_id)
        .await?
        .ok_or_else(|| ServiceError::internal("plan item references a missing task"))?;
    let project: ProjectRef = projects::fetch_project_ref(pool, user_id, task.project_id)
        .await?
        .ok_or_else(|| ServiceError::internal("task references a missing project"))?;

    Ok(PlanItem {
        id: row.id,
        planned_for: row.planned_for,
        status: row.status,
        completed_at: row.completed_at,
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
    let date: NaiveDate = match date {
        Some(raw) => parse_learning_date(raw, "date")?,
        None => {
            let current = current_learning_date(timezone, Utc::now())
                .map_err(|error| ServiceError::internal(error.to_string()))?;
            parse_learning_date(&current, "date")?
        }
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
        let item = expand_plan_item(pool, user_id, row).await?;
        if project_id.is_none_or(|wanted| item.project.id == wanted) {
            items.push(item);
        }
    }

    Ok(PlanResponse { date, items })
}

pub async fn create_plan_item(
    pool: &PgPool,
    user_id: Uuid,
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
    let row = match repo::insert_plan_item(pool, user_id, id, task_id, planned_for, now).await {
        Ok(row) => row,
        Err(error) if is_unique_violation(&error) => {
            return Err(ServiceError::TaskAlreadyPlanned);
        }
        Err(error) => return Err(ServiceError::Database(error)),
    };

    expand_plan_item(pool, user_id, row).await
}

pub async fn update_plan_item(
    pool: &PgPool,
    user_id: Uuid,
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

    let row = repo::update_planned_for(pool, user_id, plan_item_id, planned_for, Utc::now())
        .await?
        .ok_or(ServiceError::PlanItemNotEditable)?;
    expand_plan_item(pool, user_id, row).await
}

pub async fn complete_plan_item(
    pool: &PgPool,
    user_id: Uuid,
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
    transaction.commit().await?;

    expand_plan_item(pool, user_id, row).await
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
    let cancelled = repo::cancel_planned(pool, user_id, plan_item_id, Utc::now()).await?;
    if !cancelled {
        return Err(ServiceError::PlanItemNotEditable);
    }
    Ok(())
}
