//! 提案取数：未来计划活动、未完成任务与近期学习活动。
//!
//! 所有查询按 owner 过滤并限量；`truncated` 为真表示只送出了最近的一部分。

use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::dto::{
    CountRow, PlannedActivityDigest, PlannedActivityRow, ProposalTaskDigest, ProposalTaskRow,
    RecentSessionDigest, RecentSessionRow,
};
use super::rules;
use crate::shared::AppResult;

#[derive(Debug)]
pub struct CollectedContext {
    pub planned_activities: Vec<PlannedActivityDigest>,
    pub tasks: Vec<ProposalTaskDigest>,
    pub recent_sessions: Vec<RecentSessionDigest>,
    pub planned_count: i64,
    pub task_count: i64,
    pub session_count: i64,
    pub truncated: bool,
}

pub async fn collect(
    db: &PgPool,
    owner_id: Uuid,
    now: DateTime<Utc>,
    period_days: i32,
    project_id: Option<Uuid>,
) -> AppResult<CollectedContext> {
    let since = now - Duration::days(i64::from(period_days));
    let until = now + Duration::days(i64::from(period_days));

    let (counts, planned, tasks, sessions) = tokio::try_join!(
        fetch_counts(db, owner_id, since, until, project_id),
        fetch_planned(db, owner_id, now, until, project_id),
        fetch_tasks(db, owner_id, project_id),
        fetch_sessions(db, owner_id, since, project_id),
    )?;

    let truncated = counts.planned_count > planned.len() as i64
        || counts.task_count > tasks.len() as i64
        || counts.session_count > sessions.len() as i64;

    Ok(CollectedContext {
        planned_count: counts.planned_count,
        task_count: counts.task_count,
        session_count: counts.session_count,
        planned_activities: planned.into_iter().map(to_planned_digest).collect(),
        tasks: tasks.into_iter().map(to_task_digest).collect(),
        recent_sessions: sessions.into_iter().map(to_session_digest).collect(),
        truncated,
    })
}

fn to_planned_digest(row: PlannedActivityRow) -> PlannedActivityDigest {
    PlannedActivityDigest {
        id: row.id,
        scheduled_date: row.scheduled_date,
        starts_at: row.starts_at.map(|value| value.to_rfc3339()),
        ends_at: row.ends_at.map(|value| value.to_rfc3339()),
        planned_minutes: row.planned_minutes,
        activity_type: row.activity_type,
        title: row.title.map(|text| text.chars().take(200).collect()),
        status: row.status,
    }
}

fn to_task_digest(row: ProposalTaskRow) -> ProposalTaskDigest {
    ProposalTaskDigest {
        id: row.id,
        project_id: row.project_id,
        project_name: row.project_name,
        stage_id: row.stage_id,
        title: row.title.chars().take(200).collect(),
        status: row.status,
        priority: row.priority,
        estimated_minutes: row.estimated_minutes,
    }
}

fn to_session_digest(row: RecentSessionRow) -> RecentSessionDigest {
    RecentSessionDigest {
        title: row.title.map(|text| text.chars().take(200).collect()),
        activity_type: row.activity_type,
        started_at: row.started_at.to_rfc3339(),
        duration_minutes: row.duration_minutes,
        project_name: row.project_name,
        problems: row
            .problems
            .map(|text| text.chars().take(300).collect::<String>()),
    }
}

async fn fetch_counts(
    db: &PgPool,
    owner_id: Uuid,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
    project_id: Option<Uuid>,
) -> AppResult<CountRow> {
    let row = sqlx::query_as::<_, CountRow>(
        r#"
        SELECT
            (SELECT COUNT(*)
             FROM scheduled_activities sa
             WHERE sa.owner_id = $1
               AND sa.status IN ('proposed', 'scheduled')
               AND sa.scheduled_date BETWEEN ($2 AT TIME ZONE 'Asia/Shanghai')::date
                                         AND ($3 AT TIME ZONE 'Asia/Shanghai')::date
               AND ($4::uuid IS NULL OR EXISTS (
                   SELECT 1 FROM learning_tasks t
                   WHERE t.id = sa.task_id AND t.project_id = $4
               )))::BIGINT AS planned_count,
            (SELECT COUNT(*)
             FROM learning_tasks t
             JOIN learning_projects p ON p.id = t.project_id
             WHERE p.owner_id = $1
               AND t.deleted_at IS NULL
               AND t.status IN ('todo', 'in_progress', 'blocked')
               AND ($4::uuid IS NULL OR t.project_id = $4))::BIGINT AS task_count,
            (SELECT COUNT(*)
             FROM learning_sessions s
             WHERE s.owner_id = $1
               AND s.deleted_at IS NULL
               AND s.started_at >= $2
               AND s.started_at < $3
               AND ($4::uuid IS NULL
                    OR s.primary_project_id = $4
                    OR EXISTS (
                        SELECT 1 FROM session_projects sp
                        WHERE sp.session_id = s.id AND sp.project_id = $4
                    )))::BIGINT AS session_count
        "#,
    )
    .bind(owner_id)
    .bind(since)
    .bind(until)
    .bind(project_id)
    .fetch_one(db)
    .await?;

    Ok(row)
}

async fn fetch_planned(
    db: &PgPool,
    owner_id: Uuid,
    now: DateTime<Utc>,
    until: DateTime<Utc>,
    project_id: Option<Uuid>,
) -> AppResult<Vec<PlannedActivityRow>> {
    let rows = sqlx::query_as::<_, PlannedActivityRow>(
        r#"
        SELECT sa.id, sa.scheduled_date, sa.starts_at, sa.ends_at, sa.planned_minutes,
               sa.activity_type, COALESCE(lt.title, lc.title, rlc.title) AS title, sa.status
        FROM scheduled_activities sa
        LEFT JOIN learning_tasks lt ON lt.id = sa.task_id
        LEFT JOIN learning_contents lc ON lc.id = sa.content_id
        LEFT JOIN review_items ri ON ri.id = sa.review_item_id
        LEFT JOIN learning_contents rlc ON rlc.id = ri.content_id
        WHERE sa.owner_id = $1
          AND sa.status IN ('proposed', 'scheduled')
          AND sa.scheduled_date BETWEEN ($2 AT TIME ZONE 'Asia/Shanghai')::date
                                    AND ($3 AT TIME ZONE 'Asia/Shanghai')::date
          AND ($4::uuid IS NULL OR EXISTS (
              SELECT 1 FROM learning_tasks t
              WHERE t.id = sa.task_id AND t.project_id = $4
          ))
        ORDER BY sa.scheduled_date, sa.starts_at NULLS LAST, sa.id
        LIMIT $5
        "#,
    )
    .bind(owner_id)
    .bind(now)
    .bind(until)
    .bind(project_id)
    .bind(rules::MAX_CONTEXT_ACTIVITIES)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

async fn fetch_tasks(
    db: &PgPool,
    owner_id: Uuid,
    project_id: Option<Uuid>,
) -> AppResult<Vec<ProposalTaskRow>> {
    let rows = sqlx::query_as::<_, ProposalTaskRow>(
        r#"
        SELECT t.id, t.project_id, p.name AS project_name, t.stage_id, t.title,
               t.status, t.priority, t.estimated_minutes
        FROM learning_tasks t
        JOIN learning_projects p ON p.id = t.project_id
        WHERE p.owner_id = $1
          AND t.deleted_at IS NULL
          AND t.status IN ('todo', 'in_progress', 'blocked')
          AND ($2::uuid IS NULL OR t.project_id = $2)
        ORDER BY CASE t.status
                     WHEN 'blocked' THEN 0
                     WHEN 'in_progress' THEN 1
                     ELSE 2
                 END,
                 t.priority DESC, t.created_at, t.id
        LIMIT $3
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(rules::MAX_CONTEXT_TASKS)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

async fn fetch_sessions(
    db: &PgPool,
    owner_id: Uuid,
    since: DateTime<Utc>,
    project_id: Option<Uuid>,
) -> AppResult<Vec<RecentSessionRow>> {
    let rows = sqlx::query_as::<_, RecentSessionRow>(
        r#"
        SELECT s.title, s.activity_type, s.started_at, s.duration_minutes,
               p.name AS project_name, s.problems
        FROM learning_sessions s
        LEFT JOIN learning_projects p ON p.id = s.primary_project_id
        WHERE s.owner_id = $1
          AND s.deleted_at IS NULL
          AND s.started_at >= $2
          AND ($3::uuid IS NULL
               OR s.primary_project_id = $3
               OR EXISTS (
                   SELECT 1 FROM session_projects sp
                   WHERE sp.session_id = s.id AND sp.project_id = $3
               ))
        ORDER BY s.started_at DESC, s.id DESC
        LIMIT $4
        "#,
    )
    .bind(owner_id)
    .bind(since)
    .bind(project_id)
    .bind(rules::MAX_CONTEXT_SESSIONS)
    .fetch_all(db)
    .await?;

    Ok(rows)
}
