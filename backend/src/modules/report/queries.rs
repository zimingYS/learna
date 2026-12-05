//! 报表聚合 SQL 集中地：所有查询只读，必须带 owner 条件或先经项目归属校验。

use chrono::NaiveDate;
use sqlx::PgConnection;
use uuid::Uuid;

use super::dto::{
    ActiveProjectRow, ContentAnalysisRow, DailyPointRow, DashboardSummaryRow, LifeBodyRow,
    LifeExerciseRow, LifeMealRow, LifeSleepRow, PlanActualSummaryRow, PlanDailyRow, PlanSummaryRow,
    PlanTaskSummaryRow, ProjectRow, ProjectSummaryRow, ReviewLoadDailyRow, ReviewLoadItemRow,
    ReviewLoadSummaryRow, StatusCountRow,
};
use crate::shared::TimeGranularity;
use crate::shared::{AppError, AppResult};

pub async fn dashboard_summary(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<DashboardSummaryRow> {
    sqlx::query_as::<_, DashboardSummaryRow>(
        "SELECT COALESCE(SUM(s.duration_minutes), 0)::bigint AS total_minutes, \
                COUNT(*)::bigint AS session_count, \
                COUNT(DISTINCT (s.started_at AT TIME ZONE 'Asia/Shanghai')::date)::bigint AS active_days, \
                COUNT(DISTINCT s.primary_project_id) \
                    FILTER (WHERE s.primary_project_id IS NOT NULL)::bigint AS active_project_count \
         FROM learning_sessions s \
         WHERE s.owner_id = $1 AND s.deleted_at IS NULL \
           AND s.started_at >= ($2::date::timestamp AT TIME ZONE 'Asia/Shanghai') \
           AND s.started_at < (($3::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai')",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn daily_series(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
    project_id: Option<Uuid>,
    granularity: TimeGranularity,
) -> AppResult<Vec<DailyPointRow>> {
    sqlx::query_as::<_, DailyPointRow>(
        "WITH params AS ( \
             SELECT CASE $5::text \
                 WHEN 'week' THEN interval '1 week' \
                 WHEN 'month' THEN interval '1 month' \
                 ELSE interval '1 day' \
             END AS step \
         ), buckets AS ( \
             SELECT generate_series( \
                 date_trunc($5::text, $2::date::timestamp), \
                 date_trunc($5::text, $3::date::timestamp), \
                 (SELECT step FROM params) \
             )::date AS day \
         ) \
         SELECT b.day AS date, \
                COALESCE(SUM(s.duration_minutes), 0)::bigint AS minutes, \
                COUNT(s.id)::bigint AS session_count \
         FROM buckets b \
         LEFT JOIN learning_sessions s \
                ON s.owner_id = $1 \
               AND s.deleted_at IS NULL \
               AND s.started_at >= GREATEST( \
                       (b.day::timestamp AT TIME ZONE 'Asia/Shanghai'), \
                       ($2::date::timestamp AT TIME ZONE 'Asia/Shanghai')) \
               AND s.started_at < LEAST( \
                       ((b.day + (SELECT step FROM params))::timestamp AT TIME ZONE 'Asia/Shanghai'), \
                       (($3::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai')) \
               AND ($4::uuid IS NULL OR s.primary_project_id = $4) \
         GROUP BY b.day \
         ORDER BY b.day",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .bind(project_id)
    .bind(granularity.as_str())
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn active_projects(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Vec<ActiveProjectRow>> {
    sqlx::query_as::<_, ActiveProjectRow>(
        "SELECT p.id AS project_id, p.name, \
                COALESCE(SUM(s.duration_minutes), 0)::bigint AS minutes, \
                COUNT(s.id)::bigint AS session_count \
         FROM learning_sessions s \
         JOIN learning_projects p ON p.id = s.primary_project_id \
         WHERE s.owner_id = $1 AND s.deleted_at IS NULL AND s.primary_project_id IS NOT NULL \
           AND s.started_at >= ($2::date::timestamp AT TIME ZONE 'Asia/Shanghai') \
           AND s.started_at < (($3::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai') \
         GROUP BY p.id, p.name \
         ORDER BY minutes DESC, p.name ASC \
         LIMIT 5",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn project_row(
    conn: &mut PgConnection,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<Option<ProjectRow>> {
    sqlx::query_as::<_, ProjectRow>(
        "SELECT id, name, status FROM learning_projects WHERE id = $1 AND owner_id = $2",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn project_summary(
    conn: &mut PgConnection,
    owner_id: Uuid,
    project_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<ProjectSummaryRow> {
    sqlx::query_as::<_, ProjectSummaryRow>(
        "SELECT COALESCE(SUM(s.duration_minutes), 0)::bigint AS total_minutes, \
                COUNT(*)::bigint AS session_count, \
                COUNT(DISTINCT (s.started_at AT TIME ZONE 'Asia/Shanghai')::date)::bigint AS active_days \
         FROM learning_sessions s \
         WHERE s.owner_id = $1 AND s.deleted_at IS NULL AND s.primary_project_id = $4 \
           AND s.started_at >= ($2::date::timestamp AT TIME ZONE 'Asia/Shanghai') \
           AND s.started_at < (($3::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai')",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
.bind(project_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}

// ==================== 计划分析 ====================

pub async fn plan_summary(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
    project_id: Option<Uuid>,
) -> AppResult<PlanSummaryRow> {
    sqlx::query_as::<_, PlanSummaryRow>(
        "SELECT \
             COALESCE(SUM(planned_minutes) FILTER (WHERE status IN ('scheduled', 'completed', 'skipped')), 0)::bigint \
                 AS planned_minutes, \
             COUNT(*) FILTER (WHERE status IN ('scheduled', 'completed', 'skipped'))::bigint AS planned_count, \
             COUNT(*) FILTER (WHERE status = 'completed')::bigint AS completed_count, \
             COUNT(*) FILTER (WHERE status = 'skipped')::bigint AS skipped_count, \
             COUNT(*) FILTER (WHERE status = 'cancelled')::bigint AS cancelled_count, \
             COUNT(*) FILTER (WHERE status = 'scheduled')::bigint AS scheduled_count \
         FROM scheduled_activities \
         WHERE owner_id = $1 AND scheduled_date BETWEEN $2 AND $3 \
           AND ($4::uuid IS NULL OR project_id = $4)",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn plan_actual_summary(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
    project_id: Option<Uuid>,
) -> AppResult<PlanActualSummaryRow> {
    sqlx::query_as::<_, PlanActualSummaryRow>(
        "SELECT COALESCE(SUM(duration_minutes), 0)::bigint AS actual_minutes \
         FROM learning_sessions \
         WHERE owner_id = $1 AND deleted_at IS NULL AND primary_project_id IS NOT NULL \
           AND started_at >= ($2::date::timestamp AT TIME ZONE 'Asia/Shanghai') \
           AND started_at < (($3::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai') \
           AND ($4::uuid IS NULL OR primary_project_id = $4)",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn plan_task_summary(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
    project_id: Option<Uuid>,
) -> AppResult<PlanTaskSummaryRow> {
    sqlx::query_as::<_, PlanTaskSummaryRow>(
        "SELECT COUNT(*)::bigint AS task_completed_count \
         FROM learning_tasks t \
         JOIN learning_projects p ON p.id = t.project_id \
         WHERE p.owner_id = $1 AND t.deleted_at IS NULL AND t.completed_at IS NOT NULL \
           AND t.completed_at >= ($2::date::timestamp AT TIME ZONE 'Asia/Shanghai') \
           AND t.completed_at < (($3::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai') \
           AND ($4::uuid IS NULL OR t.project_id = $4)",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn plan_daily(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
    granularity: TimeGranularity,
    project_id: Option<Uuid>,
) -> AppResult<Vec<PlanDailyRow>> {
    sqlx::query_as::<_, PlanDailyRow>(
        "WITH params AS ( \
             SELECT CASE $4::text \
                 WHEN 'week' THEN interval '1 week' \
                 WHEN 'month' THEN interval '1 month' \
                 ELSE interval '1 day' \
             END AS step \
         ), buckets AS ( \
             SELECT generate_series( \
                 date_trunc($4::text, $2::date::timestamp), \
                 date_trunc($4::text, $3::date::timestamp), \
                 (SELECT step FROM params) \
             )::date AS day \
         ), plan AS ( \
             SELECT date_trunc($4::text, scheduled_date::timestamp)::date AS day, \
                    SUM(planned_minutes) FILTER (WHERE status IN ('scheduled', 'completed', 'skipped')) \
                        AS planned_minutes, \
                    COUNT(*) FILTER (WHERE status IN ('scheduled', 'completed', 'skipped')) \
                        AS planned_count, \
                    COUNT(*) FILTER (WHERE status = 'completed') AS completed_count \
             FROM scheduled_activities \
             WHERE owner_id = $1 AND scheduled_date BETWEEN $2 AND $3 \
               AND ($5::uuid IS NULL OR project_id = $5) \
             GROUP BY day \
         ), actual AS ( \
             SELECT date_trunc($4::text, started_at AT TIME ZONE 'Asia/Shanghai')::date AS day, \
                    SUM(duration_minutes) AS actual_minutes \
             FROM learning_sessions \
             WHERE owner_id = $1 AND deleted_at IS NULL AND primary_project_id IS NOT NULL \
               AND started_at >= ($2::date::timestamp AT TIME ZONE 'Asia/Shanghai') \
               AND started_at < (($3::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai') \
               AND ($5::uuid IS NULL OR primary_project_id = $5) \
             GROUP BY day \
         ), task AS ( \
             SELECT date_trunc($4::text, t.completed_at AT TIME ZONE 'Asia/Shanghai')::date AS day, \
                    COUNT(*) AS task_completed_count \
             FROM learning_tasks t \
             JOIN learning_projects p ON p.id = t.project_id \
             WHERE p.owner_id = $1 AND t.deleted_at IS NULL AND t.completed_at IS NOT NULL \
               AND t.completed_at >= ($2::date::timestamp AT TIME ZONE 'Asia/Shanghai') \
               AND t.completed_at < (($3::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai') \
               AND ($5::uuid IS NULL OR t.project_id = $5) \
             GROUP BY day \
         ) \
         SELECT b.day AS date, \
                COALESCE(plan.planned_minutes, 0)::bigint AS planned_minutes, \
                COALESCE(plan.planned_count, 0)::bigint AS planned_count, \
                COALESCE(plan.completed_count, 0)::bigint AS completed_count, \
                COALESCE(actual.actual_minutes, 0)::bigint AS actual_minutes, \
                COALESCE(task.task_completed_count, 0)::bigint AS task_completed_count \
         FROM buckets b \
         LEFT JOIN plan ON plan.day = b.day \
         LEFT JOIN actual ON actual.day = b.day \
         LEFT JOIN task ON task.day = b.day \
         ORDER BY b.day",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .bind(granularity.as_str())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

// ==================== 复习负荷 ====================

pub async fn review_load_summary(
    conn: &mut PgConnection,
    owner_id: Uuid,
) -> AppResult<ReviewLoadSummaryRow> {
    sqlx::query_as::<_, ReviewLoadSummaryRow>(
        "WITH p AS ( \
             SELECT (date_trunc('day', now() AT TIME ZONE 'Asia/Shanghai') \
                     AT TIME ZONE 'Asia/Shanghai') AS day_start \
         ) \
         SELECT \
             COUNT(*) FILTER (WHERE r.next_review_at < p.day_start)::bigint AS overdue, \
             COUNT(*) FILTER (WHERE r.next_review_at >= p.day_start \
                              AND r.next_review_at < p.day_start + interval '1 day')::bigint AS due_today, \
             COUNT(*) FILTER (WHERE r.next_review_at >= p.day_start \
                              AND r.next_review_at < p.day_start + interval '7 days')::bigint AS next_7_days, \
             COUNT(*)::bigint AS active_total \
         FROM review_items r CROSS JOIN p \
         WHERE r.owner_id = $1 AND r.status = 'active' \
           AND r.auto_review_enabled AND r.next_review_at IS NOT NULL",
    )
    .bind(owner_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn review_load_daily(
    conn: &mut PgConnection,
    owner_id: Uuid,
) -> AppResult<Vec<ReviewLoadDailyRow>> {
    sqlx::query_as::<_, ReviewLoadDailyRow>(
        "WITH p AS ( \
             SELECT (date_trunc('day', now() AT TIME ZONE 'Asia/Shanghai') \
                     AT TIME ZONE 'Asia/Shanghai') AS day_start \
         ), days AS ( \
             SELECT generate_series(0, 6) AS offset \
         ) \
         SELECT ((p.day_start AT TIME ZONE 'Asia/Shanghai')::date + d.offset) AS day, \
                COUNT(r.id)::bigint AS due_count \
         FROM p CROSS JOIN days d \
         LEFT JOIN review_items r \
                ON r.owner_id = $1 AND r.status = 'active' \
               AND r.auto_review_enabled AND r.next_review_at IS NOT NULL \
               AND r.next_review_at >= p.day_start + make_interval(days => d.offset) \
               AND r.next_review_at < p.day_start + make_interval(days => d.offset + 1) \
         GROUP BY day \
         ORDER BY day",
    )
    .bind(owner_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn review_load_items(
    conn: &mut PgConnection,
    owner_id: Uuid,
) -> AppResult<Vec<ReviewLoadItemRow>> {
    sqlx::query_as::<_, ReviewLoadItemRow>(
        "WITH p AS ( \
             SELECT (date_trunc('day', now() AT TIME ZONE 'Asia/Shanghai') \
                     AT TIME ZONE 'Asia/Shanghai') AS day_start \
         ) \
         SELECT r.id AS review_item_id, r.content_id, lc.title AS content_title, \
                r.project_content_id, pc.project_id, lp.name AS project_name, \
                r.next_review_at, \
                (r.next_review_at < p.day_start) AS overdue, \
                ((r.next_review_at AT TIME ZONE 'Asia/Shanghai')::date \
                 - (p.day_start AT TIME ZONE 'Asia/Shanghai')::date) AS days_until \
         FROM review_items r \
         JOIN learning_contents lc ON lc.id = r.content_id \
         LEFT JOIN project_contents pc ON pc.id = r.project_content_id \
         LEFT JOIN learning_projects lp ON lp.id = pc.project_id \
         CROSS JOIN p \
         WHERE r.owner_id = $1 AND r.status = 'active' \
           AND r.auto_review_enabled AND r.next_review_at IS NOT NULL \
           AND r.next_review_at < p.day_start + interval '7 days' \
         ORDER BY r.next_review_at ASC, r.id ASC \
         LIMIT 20",
    )
    .bind(owner_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn task_status_counts(
    conn: &mut PgConnection,
    project_id: Uuid,
) -> AppResult<Vec<StatusCountRow>> {
    sqlx::query_as::<_, StatusCountRow>(
        "SELECT status, COUNT(*)::bigint AS count FROM learning_tasks \
         WHERE project_id = $1 AND deleted_at IS NULL \
         GROUP BY status",
    )
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn stage_status_counts(
    conn: &mut PgConnection,
    project_id: Uuid,
) -> AppResult<Vec<StatusCountRow>> {
    sqlx::query_as::<_, StatusCountRow>(
        "SELECT s.status, COUNT(*)::bigint AS count \
         FROM stages s \
         JOIN roadmaps r ON r.id = s.roadmap_id \
         WHERE r.project_id = $1 AND r.status = 'active' \
         GROUP BY s.status",
    )
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn content_rows(
    conn: &mut PgConnection,
    project_id: Uuid,
) -> AppResult<Vec<ContentAnalysisRow>> {
    sqlx::query_as::<_, ContentAnalysisRow>(
        "SELECT pc.content_id, lc.title, lc.content_type, pc.current_status, \
                pc.target_mastery_level, latest.recognized_level, latest.self_level, latest.assessed_at \
         FROM project_contents pc \
         JOIN learning_contents lc ON lc.id = pc.content_id \
         LEFT JOIN LATERAL ( \
             SELECT ma.recognized_level, ma.self_level, ma.assessed_at \
             FROM mastery_assessments ma \
             WHERE ma.project_content_id = pc.id \
             ORDER BY ma.assessed_at DESC, ma.id DESC \
             LIMIT 1 \
         ) latest ON true \
         WHERE pc.project_id = $1 \
         ORDER BY lc.content_type, lc.title, pc.content_id",
    )
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}
// ==================== 生活统计 ====================

pub async fn life_sleep(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<LifeSleepRow> {
    sqlx::query_as::<_, LifeSleepRow>(
        "SELECT COUNT(*)::bigint AS nights, \
                COALESCE(SUM(duration_minutes), 0)::bigint AS total_minutes, \
                COALESCE(AVG(duration_minutes), 0)::float8 AS avg_minutes \
         FROM sleep_records WHERE owner_id = $1 AND record_date BETWEEN $2 AND $3",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn life_exercise(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<LifeExerciseRow> {
    sqlx::query_as::<_, LifeExerciseRow>(
        "SELECT COUNT(*)::bigint AS sessions, \
                COALESCE(SUM(duration_minutes), 0)::bigint AS total_minutes, \
                COALESCE(SUM(distance_meters), 0)::bigint AS total_distance_meters \
         FROM exercise_records WHERE owner_id = $1 AND record_date BETWEEN $2 AND $3",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn life_meal(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Vec<LifeMealRow>> {
    sqlx::query_as::<_, LifeMealRow>(
        "SELECT meal_type, COUNT(*)::bigint AS count FROM meal_records \
         WHERE owner_id = $1 AND record_date BETWEEN $2 AND $3 GROUP BY meal_type",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

pub async fn life_body(
    conn: &mut PgConnection,
    owner_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<LifeBodyRow> {
    sqlx::query_as::<_, LifeBodyRow>(
        "SELECT COUNT(*)::bigint AS count, \
                (array_agg(weight_kg::float8 ORDER BY measured_at DESC))[1] AS latest_weight_kg, \
                (array_agg(measured_at ORDER BY measured_at DESC))[1] AS latest_measured_at, \
                (array_agg(weight_kg::float8 ORDER BY measured_at ASC))[1] AS first_weight_kg \
         FROM body_measurements \
         WHERE owner_id = $1 \
           AND measured_at >= ($2::date::timestamp AT TIME ZONE 'Asia/Shanghai') \
           AND measured_at < (($3::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai')",
    )
    .bind(owner_id)
    .bind(from)
    .bind(to)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}
