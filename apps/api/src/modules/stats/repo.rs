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
pub struct GoalOverviewRow {
    pub project_id: Uuid,
    pub project_name: String,
    pub goal_id: Uuid,
    pub title: String,
    pub percent: i32,
    pub done: Option<i64>,
    pub total: Option<i64>,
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

pub async fn goals_overview(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<GoalOverviewRow>, sqlx::Error> {
    sqlx::query_as::<_, GoalOverviewRow>(
        "SELECT p.id AS project_id, p.name AS project_name, g.id AS goal_id, g.title, \
            CASE \
              WHEN g.progress_mode = 'task_count' THEN \
                CASE WHEN COUNT(t.id) = 0 THEN 0 \
                     ELSE ROUND(COUNT(t.id) FILTER (WHERE t.completed_at IS NOT NULL) * 100.0 / COUNT(t.id))::int END \
              ELSE g.manual_percent::int \
            END AS percent, \
            CASE WHEN g.progress_mode = 'task_count' \
                 THEN COUNT(t.id) FILTER (WHERE t.completed_at IS NOT NULL) ELSE NULL END AS done, \
            CASE WHEN g.progress_mode = 'task_count' THEN COUNT(t.id) ELSE NULL END AS total \
         FROM goals g \
         JOIN projects p ON p.id = g.project_id AND p.user_id = g.user_id \
         LEFT JOIN tasks t ON t.goal_id = g.id AND t.project_id = g.project_id AND t.user_id = g.user_id \
         WHERE g.user_id = $1 \
         GROUP BY p.id, p.name, g.id, g.title, g.progress_mode, g.manual_percent, g.created_at \
         ORDER BY p.name ASC, g.created_at ASC, g.id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}
