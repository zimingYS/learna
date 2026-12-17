use chrono::NaiveDate;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct PlanCountsRow {
    pub done: i64,
    pub planned: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct ProjectMinutesRow {
    pub project_id: Uuid,
    pub project_name: String,
    pub minutes: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct PlanAdjustmentRow {
    pub adjusted: i64,
    pub planned: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct EstimateVarianceRow {
    pub sample_count: i64,
    pub median_ratio: Option<f64>,
}

pub async fn total_minutes(
    pool: &PgPool,
    user_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        "SELECT COALESCE(SUM(s.total_minutes), 0)::bigint \
         FROM record_sessions s \
         JOIN daily_archives a ON a.id = s.archive_id \
         WHERE s.user_id = $1 AND a.archive_date BETWEEN $2 AND $3",
    )
    .bind(user_id)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

pub async fn by_project_minutes(
    pool: &PgPool,
    user_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<ProjectMinutesRow>, sqlx::Error> {
    sqlx::query_as::<_, ProjectMinutesRow>(
        "SELECT e.project_id, p.name AS project_name, SUM(e.minutes)::bigint AS minutes \
         FROM record_entries e \
         JOIN record_sessions s ON s.id = e.session_id \
         JOIN daily_archives a ON a.id = s.archive_id \
         JOIN projects p ON p.id = e.project_id \
         WHERE s.user_id = $1 AND a.archive_date BETWEEN $2 AND $3 \
         GROUP BY e.project_id, p.name \
         HAVING SUM(e.minutes) > 0 \
         ORDER BY SUM(e.minutes) DESC, e.project_id ASC",
    )
    .bind(user_id)
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await
}

pub async fn project_minutes(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        "SELECT COALESCE(SUM(e.minutes), 0)::bigint \
         FROM record_entries e \
         JOIN record_sessions s ON s.id = e.session_id \
         JOIN daily_archives a ON a.id = s.archive_id \
         WHERE s.user_id = $1 AND e.project_id = $2 AND a.archive_date BETWEEN $3 AND $4",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

pub async fn plan_completion(
    pool: &PgPool,
    user_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<PlanCountsRow, sqlx::Error> {
    sqlx::query_as::<_, PlanCountsRow>(
        "SELECT COUNT(*) FILTER (WHERE pi.status = 'done')::bigint AS done, \
                COUNT(*)::bigint AS planned \
         FROM plan_items pi \
         JOIN tasks t ON t.id = pi.task_id AND t.user_id = pi.user_id \
         WHERE pi.user_id = $1 \
           AND pi.status IN ('planned', 'done') \
           AND pi.planned_for BETWEEN $2 AND $3",
    )
    .bind(user_id)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

pub async fn project_plan_completion(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<PlanCountsRow, sqlx::Error> {
    sqlx::query_as::<_, PlanCountsRow>(
        "SELECT COUNT(*) FILTER (WHERE pi.status = 'done')::bigint AS done, \
                COUNT(*)::bigint AS planned \
         FROM plan_items pi \
         JOIN tasks t ON t.id = pi.task_id AND t.user_id = pi.user_id \
         WHERE pi.user_id = $1 AND t.project_id = $2 \
           AND pi.status IN ('planned', 'done') \
           AND pi.planned_for BETWEEN $3 AND $4",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

pub async fn active_days(
    pool: &PgPool,
    user_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(DISTINCT a.archive_date)::bigint \
         FROM record_sessions s \
         JOIN daily_archives a ON a.id = s.archive_id \
         WHERE s.user_id = $1 AND a.archive_date BETWEEN $2 AND $3",
    )
    .bind(user_id)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

pub async fn project_active_days(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(DISTINCT a.archive_date)::bigint \
         FROM record_entries e \
         JOIN record_sessions s ON s.id = e.session_id \
         JOIN daily_archives a ON a.id = s.archive_id \
         WHERE s.user_id = $1 AND e.project_id = $2 AND a.archive_date BETWEEN $3 AND $4",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

/// Plan-adjustment cohort: plan items whose original date (the `created` event)
/// falls in the period, and that were later rescheduled or cancelled.
pub async fn plan_adjustment(
    pool: &PgPool,
    user_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<PlanAdjustmentRow, sqlx::Error> {
    sqlx::query_as::<_, PlanAdjustmentRow>(
        "SELECT \
            COUNT(*) FILTER (WHERE EXISTS ( \
                SELECT 1 FROM plan_item_events e \
                WHERE e.plan_item_id = pi.id AND e.user_id = pi.user_id \
                  AND e.event_type IN ('rescheduled', 'cancelled') \
            ))::bigint AS adjusted, \
            COUNT(*)::bigint AS planned \
         FROM plan_items pi \
         JOIN plan_item_events created \
           ON created.plan_item_id = pi.id \
          AND created.user_id = pi.user_id \
          AND created.event_type = 'created' \
         WHERE pi.user_id = $1 AND created.to_date BETWEEN $2 AND $3",
    )
    .bind(user_id)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

pub async fn project_plan_adjustment(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<PlanAdjustmentRow, sqlx::Error> {
    sqlx::query_as::<_, PlanAdjustmentRow>(
        "SELECT \
            COUNT(*) FILTER (WHERE EXISTS ( \
                SELECT 1 FROM plan_item_events e \
                WHERE e.plan_item_id = pi.id AND e.user_id = pi.user_id \
                  AND e.event_type IN ('rescheduled', 'cancelled') \
            ))::bigint AS adjusted, \
            COUNT(*)::bigint AS planned \
         FROM plan_items pi \
         JOIN tasks t ON t.id = pi.task_id AND t.user_id = pi.user_id \
         JOIN plan_item_events created \
           ON created.plan_item_id = pi.id \
          AND created.user_id = pi.user_id \
          AND created.event_type = 'created' \
         WHERE pi.user_id = $1 AND t.project_id = $2 \
           AND created.to_date BETWEEN $3 AND $4",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

/// Median actual/estimated focus ratio for tasks completed in the period.
pub async fn estimate_variance(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<EstimateVarianceRow, sqlx::Error> {
    sqlx::query_as::<_, EstimateVarianceRow>(
        "WITH per_task AS ( \
            SELECT t.id, \
                   SUM(f.minutes)::double precision AS actual_minutes, \
                   t.estimated_minutes::double precision AS estimated_minutes \
            FROM tasks t \
            JOIN focus_sessions f \
              ON f.task_id = t.id AND f.user_id = t.user_id AND f.status = 'completed' \
            WHERE t.user_id = $1 \
              AND t.completed_at IS NOT NULL \
              AND t.estimated_minutes > 0 \
              AND (t.completed_at AT TIME ZONE $2::text)::date BETWEEN $3 AND $4 \
            GROUP BY t.id, t.estimated_minutes \
            HAVING SUM(f.minutes) > 0 \
         ) \
         SELECT COUNT(*)::bigint AS sample_count, \
                percentile_cont(0.5) WITHIN GROUP ( \
                    ORDER BY actual_minutes / estimated_minutes \
                ) AS median_ratio \
         FROM per_task",
    )
    .bind(user_id)
    .bind(timezone)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

pub async fn project_estimate_variance(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    timezone: &str,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<EstimateVarianceRow, sqlx::Error> {
    sqlx::query_as::<_, EstimateVarianceRow>(
        "WITH per_task AS ( \
            SELECT t.id, \
                   SUM(f.minutes)::double precision AS actual_minutes, \
                   t.estimated_minutes::double precision AS estimated_minutes \
            FROM tasks t \
            JOIN focus_sessions f \
              ON f.task_id = t.id AND f.user_id = t.user_id AND f.status = 'completed' \
            WHERE t.user_id = $1 AND t.project_id = $2 \
              AND t.completed_at IS NOT NULL \
              AND t.estimated_minutes > 0 \
              AND (t.completed_at AT TIME ZONE $3::text)::date BETWEEN $4 AND $5 \
            GROUP BY t.id, t.estimated_minutes \
            HAVING SUM(f.minutes) > 0 \
         ) \
         SELECT COUNT(*)::bigint AS sample_count, \
                percentile_cont(0.5) WITHIN GROUP ( \
                    ORDER BY actual_minutes / estimated_minutes \
                ) AS median_ratio \
         FROM per_task",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(timezone)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}
