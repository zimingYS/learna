use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct PlanItemRow {
    pub id: Uuid,
    pub task_id: Uuid,
    pub planned_for: NaiveDate,
    pub status: String,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub async fn find_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    plan_item_id: Uuid,
) -> Result<Option<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "SELECT id, task_id, planned_for, status, completed_at, created_at, updated_at \
         FROM plan_items WHERE id = $1 AND user_id = $2",
    )
    .bind(plan_item_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn find_planned_for_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
) -> Result<Option<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "SELECT id, task_id, planned_for, status, completed_at, created_at, updated_at \
         FROM plan_items \
         WHERE task_id = $1 AND user_id = $2 AND status = 'planned'",
    )
    .bind(task_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn list_plan_items_for_date(
    pool: &PgPool,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<Vec<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "SELECT id, task_id, planned_for, status, completed_at, created_at, updated_at \
         FROM plan_items \
         WHERE user_id = $1 AND planned_for = $2 AND status IN ('planned', 'done') \
         ORDER BY CASE status WHEN 'planned' THEN 0 ELSE 1 END, created_at ASC, id ASC",
    )
    .bind(user_id)
    .bind(date)
    .fetch_all(pool)
    .await
}

pub async fn insert_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    task_id: Uuid,
    planned_for: NaiveDate,
    now: DateTime<Utc>,
) -> Result<PlanItemRow, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "INSERT INTO plan_items (id, user_id, task_id, planned_for, status, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, 'planned', $5, $5) \
         RETURNING id, task_id, planned_for, status, completed_at, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(task_id)
    .bind(planned_for)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn update_planned_for(
    pool: &PgPool,
    user_id: Uuid,
    plan_item_id: Uuid,
    planned_for: NaiveDate,
    updated_at: DateTime<Utc>,
) -> Result<Option<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "UPDATE plan_items SET planned_for = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2 AND status = 'planned' \
         RETURNING id, task_id, planned_for, status, completed_at, created_at, updated_at",
    )
    .bind(plan_item_id)
    .bind(user_id)
    .bind(planned_for)
    .bind(updated_at)
    .fetch_optional(pool)
    .await
}

pub async fn complete_in_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    plan_item_id: Uuid,
    completed_at: DateTime<Utc>,
) -> Result<Option<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "UPDATE plan_items SET status = 'done', completed_at = $3, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'planned' \
         RETURNING id, task_id, planned_for, status, completed_at, created_at, updated_at",
    )
    .bind(plan_item_id)
    .bind(user_id)
    .bind(completed_at)
    .fetch_optional(connection)
    .await
}

pub async fn cancel_planned(
    pool: &PgPool,
    user_id: Uuid,
    plan_item_id: Uuid,
    updated_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE plan_items SET status = 'cancelled', updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'planned'",
    )
    .bind(plan_item_id)
    .bind(user_id)
    .bind(updated_at)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
