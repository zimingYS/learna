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
    pub pinned_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub async fn find_plan_item(
    pool: &PgPool,
    user_id: Uuid,
    plan_item_id: Uuid,
) -> Result<Option<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "SELECT id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at \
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
        "SELECT id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at \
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
        "SELECT id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at \
         FROM plan_items \
         WHERE user_id = $1 AND planned_for = $2 AND status IN ('planned', 'done') \
         ORDER BY CASE status WHEN 'planned' THEN 0 ELSE 1 END, \
                  CASE WHEN pinned_at IS NULL THEN 1 ELSE 0 END, \
                  pinned_at DESC NULLS LAST, created_at ASC, id ASC",
    )
    .bind(user_id)
    .bind(date)
    .fetch_all(pool)
    .await
}

pub async fn complete_planned_for_task_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    task_id: Uuid,
    completed_at: DateTime<Utc>,
) -> Result<Vec<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "UPDATE plan_items SET status = 'done', completed_at = $3, pinned_at = NULL, \
                updated_at = $3 \
         WHERE user_id = $1 AND task_id = $2 AND status = 'planned' \
         RETURNING id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at",
    )
    .bind(user_id)
    .bind(task_id)
    .bind(completed_at)
    .fetch_all(connection)
    .await
}

pub async fn complete_in_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    plan_item_id: Uuid,
    completed_at: DateTime<Utc>,
) -> Result<Option<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "UPDATE plan_items SET status = 'done', completed_at = $3, pinned_at = NULL, \
                updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'planned' \
         RETURNING id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at",
    )
    .bind(plan_item_id)
    .bind(user_id)
    .bind(completed_at)
    .fetch_optional(connection)
    .await
}

pub async fn insert_plan_item_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
    task_id: Uuid,
    planned_for: NaiveDate,
    now: DateTime<Utc>,
) -> Result<PlanItemRow, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "INSERT INTO plan_items (id, user_id, task_id, planned_for, status, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, 'planned', $5, $5) \
         RETURNING id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(task_id)
    .bind(planned_for)
    .bind(now)
    .fetch_one(connection)
    .await
}

pub async fn update_planned_for_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    plan_item_id: Uuid,
    planned_for: NaiveDate,
    updated_at: DateTime<Utc>,
) -> Result<Option<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "UPDATE plan_items SET planned_for = $3, pinned_at = NULL, updated_at = $4 \
         WHERE id = $1 AND user_id = $2 AND status = 'planned' \
         RETURNING id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at",
    )
    .bind(plan_item_id)
    .bind(user_id)
    .bind(planned_for)
    .bind(updated_at)
    .fetch_optional(connection)
    .await
}

pub async fn cancel_planned_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    plan_item_id: Uuid,
    updated_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE plan_items SET status = 'cancelled', pinned_at = NULL, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'planned'",
    )
    .bind(plan_item_id)
    .bind(user_id)
    .bind(updated_at)
    .execute(connection)
    .await?;
    Ok(result.rows_affected() > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_event_tx(
    connection: &mut PgConnection,
    event_id: Uuid,
    user_id: Uuid,
    plan_item_id: Uuid,
    task_id: Uuid,
    event_type: &str,
    from_date: Option<NaiveDate>,
    to_date: Option<NaiveDate>,
    created_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO plan_item_events \
         (id, user_id, plan_item_id, task_id, event_type, from_date, to_date, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(event_id)
    .bind(user_id)
    .bind(plan_item_id)
    .bind(task_id)
    .bind(event_type)
    .bind(from_date)
    .bind(to_date)
    .bind(created_at)
    .execute(connection)
    .await?;
    Ok(())
}

pub async fn list_overdue_planned(
    pool: &PgPool,
    user_id: Uuid,
    before: NaiveDate,
) -> Result<Vec<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "SELECT id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at \
         FROM plan_items \
         WHERE user_id = $1 AND status = 'planned' AND planned_for < $2 \
         ORDER BY planned_for ASC, created_at ASC, id ASC",
    )
    .bind(user_id)
    .bind(before)
    .fetch_all(pool)
    .await
}

pub async fn planned_minutes_for_date(
    pool: &PgPool,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<i64, sqlx::Error> {
    let minutes: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(COALESCE(t.estimated_minutes, 0) + t.buffer_minutes), 0)::bigint \
         FROM plan_items pi \
         JOIN tasks t ON t.id = pi.task_id AND t.user_id = pi.user_id \
         WHERE pi.user_id = $1 AND pi.planned_for = $2 AND pi.status <> 'cancelled'",
    )
    .bind(user_id)
    .bind(date)
    .fetch_one(pool)
    .await?;
    Ok(minutes)
}

/// Make `plan_item_id` the only pinned planned item of `planned_for` for the
/// user. Returns `None` when the target is not an editable planned item.
pub async fn pin_plan_item_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    plan_item_id: Uuid,
    planned_for: NaiveDate,
    updated_at: DateTime<Utc>,
) -> Result<Option<PlanItemRow>, sqlx::Error> {
    sqlx::query(
        "UPDATE plan_items SET pinned_at = NULL \
         WHERE user_id = $1 AND planned_for = $2 AND status = 'planned' \
           AND pinned_at IS NOT NULL AND id <> $3",
    )
    .bind(user_id)
    .bind(planned_for)
    .bind(plan_item_id)
    .execute(&mut *connection)
    .await?;

    sqlx::query_as::<_, PlanItemRow>(
        "UPDATE plan_items SET pinned_at = $3, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'planned' \
         RETURNING id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at",
    )
    .bind(plan_item_id)
    .bind(user_id)
    .bind(updated_at)
    .fetch_optional(&mut *connection)
    .await
}

pub async fn unpin_plan_item_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    plan_item_id: Uuid,
    updated_at: DateTime<Utc>,
) -> Result<Option<PlanItemRow>, sqlx::Error> {
    sqlx::query_as::<_, PlanItemRow>(
        "UPDATE plan_items SET pinned_at = NULL, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'planned' \
         RETURNING id, task_id, planned_for, status, completed_at, pinned_at, created_at, updated_at",
    )
    .bind(plan_item_id)
    .bind(user_id)
    .bind(updated_at)
    .fetch_optional(&mut *connection)
    .await
}

pub async fn task_dependencies_met(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let met: bool = sqlx::query_scalar(
        "SELECT NOT EXISTS ( \
            SELECT 1 FROM task_dependencies td \
            JOIN tasks t ON t.id = td.depends_on_task_id AND t.user_id = $2 \
            WHERE td.task_id = $1 AND t.completed_at IS NULL \
         )",
    )
    .bind(task_id)
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(met)
}
