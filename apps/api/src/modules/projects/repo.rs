use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::model::{Project, ProjectRef, Task};

#[derive(Debug, Clone, FromRow)]
pub struct GoalBaseRow {
    pub project_id: Uuid,
    pub title: String,
    pub description: String,
    pub progress_mode: String,
    pub manual_percent: Option<i16>,
}

#[derive(Debug, Clone, FromRow)]
pub struct GoalWithProgressRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub description: String,
    pub progress_mode: String,
    pub manual_percent: Option<i16>,
    pub percent: i32,
    pub done: Option<i64>,
    pub total: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub async fn list_projects(
    pool: &PgPool,
    user_id: Uuid,
    status: Option<&str>,
) -> Result<Vec<Project>, sqlx::Error> {
    if let Some(status) = status {
        sqlx::query_as::<_, Project>(
            "SELECT id, name, description, status, ai_excluded, created_at, updated_at \
             FROM projects WHERE user_id = $1 AND status = $2 \
             ORDER BY updated_at DESC, id ASC",
        )
        .bind(user_id)
        .bind(status)
        .fetch_all(pool)
        .await
    } else {
        sqlx::query_as::<_, Project>(
            "SELECT id, name, description, status, ai_excluded, created_at, updated_at \
             FROM projects WHERE user_id = $1 ORDER BY updated_at DESC, id ASC",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
    }
}

pub async fn find_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<Project>, sqlx::Error> {
    sqlx::query_as::<_, Project>(
        "SELECT id, name, description, status, ai_excluded, created_at, updated_at \
         FROM projects WHERE id = $1 AND user_id = $2",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn find_project_ref(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<ProjectRef>, sqlx::Error> {
    sqlx::query_as::<_, ProjectRef>("SELECT id, name FROM projects WHERE id = $1 AND user_id = $2")
        .bind(project_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_project(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    description: &str,
    now: DateTime<Utc>,
) -> Result<Project, sqlx::Error> {
    sqlx::query_as::<_, Project>(
        "INSERT INTO projects (id, user_id, name, description, status, ai_excluded, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, 'active', false, $5, $5) \
         RETURNING id, name, description, status, ai_excluded, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(description)
    .bind(now)
    .fetch_one(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_project(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    description: &str,
    status: &str,
    ai_excluded: bool,
    updated_at: DateTime<Utc>,
) -> Result<Option<Project>, sqlx::Error> {
    sqlx::query_as::<_, Project>(
        "UPDATE projects SET name = $3, description = $4, status = $5, ai_excluded = $6, updated_at = $7 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, name, description, status, ai_excluded, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(description)
    .bind(status)
    .bind(ai_excluded)
    .bind(updated_at)
    .fetch_optional(pool)
    .await
}

pub async fn find_goal_base(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
) -> Result<Option<GoalBaseRow>, sqlx::Error> {
    sqlx::query_as::<_, GoalBaseRow>(
        "SELECT project_id, title, description, progress_mode, manual_percent \
         FROM goals WHERE id = $1 AND user_id = $2",
    )
    .bind(goal_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn list_goals_with_progress(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<GoalWithProgressRow>, sqlx::Error> {
    sqlx::query_as::<_, GoalWithProgressRow>(
        "SELECT g.id, g.project_id, g.title, g.description, g.progress_mode, g.manual_percent, \
            CASE \
              WHEN g.progress_mode = 'task_count' THEN \
                CASE WHEN COUNT(t.id) = 0 THEN 0 \
                     ELSE ROUND(COUNT(t.id) FILTER (WHERE t.completed_at IS NOT NULL) * 100.0 / COUNT(t.id))::int END \
              ELSE g.manual_percent::int \
            END AS percent, \
            CASE WHEN g.progress_mode = 'task_count' \
                 THEN COUNT(t.id) FILTER (WHERE t.completed_at IS NOT NULL) ELSE NULL END AS done, \
            CASE WHEN g.progress_mode = 'task_count' THEN COUNT(t.id) ELSE NULL END AS total, \
            g.created_at, g.updated_at \
         FROM goals g \
         LEFT JOIN tasks t ON t.goal_id = g.id AND t.project_id = g.project_id AND t.user_id = g.user_id \
         WHERE g.user_id = $1 AND g.project_id = $2 \
         GROUP BY g.id, g.project_id, g.title, g.description, g.progress_mode, g.manual_percent, g.created_at, g.updated_at \
         ORDER BY g.created_at ASC, g.id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn find_goal_with_progress(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
) -> Result<Option<GoalWithProgressRow>, sqlx::Error> {
    sqlx::query_as::<_, GoalWithProgressRow>(
        "SELECT g.id, g.project_id, g.title, g.description, g.progress_mode, g.manual_percent, \
            CASE \
              WHEN g.progress_mode = 'task_count' THEN \
                CASE WHEN COUNT(t.id) = 0 THEN 0 \
                     ELSE ROUND(COUNT(t.id) FILTER (WHERE t.completed_at IS NOT NULL) * 100.0 / COUNT(t.id))::int END \
              ELSE g.manual_percent::int \
            END AS percent, \
            CASE WHEN g.progress_mode = 'task_count' \
                 THEN COUNT(t.id) FILTER (WHERE t.completed_at IS NOT NULL) ELSE NULL END AS done, \
            CASE WHEN g.progress_mode = 'task_count' THEN COUNT(t.id) ELSE NULL END AS total, \
            g.created_at, g.updated_at \
         FROM goals g \
         LEFT JOIN tasks t ON t.goal_id = g.id AND t.project_id = g.project_id AND t.user_id = g.user_id \
         WHERE g.user_id = $1 AND g.id = $2 \
         GROUP BY g.id, g.project_id, g.title, g.description, g.progress_mode, g.manual_percent, g.created_at, g.updated_at",
    )
    .bind(user_id)
    .bind(goal_id)
    .fetch_optional(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_goal(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    project_id: Uuid,
    title: &str,
    description: &str,
    progress_mode: &str,
    manual_percent: Option<i16>,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO goals (id, user_id, project_id, title, description, progress_mode, manual_percent, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8)",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(title)
    .bind(description)
    .bind(progress_mode)
    .bind(manual_percent)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn update_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    title: &str,
    description: &str,
    progress_mode: &str,
    manual_percent: Option<i16>,
    updated_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE goals SET title = $3, description = $4, progress_mode = $5, manual_percent = $6, updated_at = $7 \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(goal_id)
    .bind(user_id)
    .bind(title)
    .bind(description)
    .bind(progress_mode)
    .bind(manual_percent)
    .bind(updated_at)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_tasks(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        "SELECT id, project_id, goal_id, title, notes, completed_at, created_at, updated_at \
         FROM tasks WHERE user_id = $1 AND project_id = $2 ORDER BY created_at ASC, id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn find_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        "SELECT id, project_id, goal_id, title, notes, completed_at, created_at, updated_at \
         FROM tasks WHERE id = $1 AND user_id = $2",
    )
    .bind(task_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_task(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    project_id: Uuid,
    goal_id: Option<Uuid>,
    title: &str,
    notes: &str,
    now: DateTime<Utc>,
) -> Result<Task, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (id, user_id, project_id, goal_id, title, notes, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7) \
         RETURNING id, project_id, goal_id, title, notes, completed_at, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(goal_id)
    .bind(title)
    .bind(notes)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn update_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
    goal_id: Option<Uuid>,
    title: &str,
    notes: &str,
    updated_at: DateTime<Utc>,
) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        "UPDATE tasks SET goal_id = $3, title = $4, notes = $5, updated_at = $6 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, project_id, goal_id, title, notes, completed_at, created_at, updated_at",
    )
    .bind(task_id)
    .bind(user_id)
    .bind(goal_id)
    .bind(title)
    .bind(notes)
    .bind(updated_at)
    .fetch_optional(pool)
    .await
}

pub async fn complete_task_in_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    task_id: Uuid,
    completed_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE tasks SET completed_at = COALESCE(completed_at, $3), updated_at = $3 \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(task_id)
    .bind(user_id)
    .bind(completed_at)
    .execute(connection)
    .await?;
    Ok(result.rows_affected() > 0)
}
