use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct ProjectRow {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub outcome: String,
    pub current_level: String,
    pub weekly_minutes: Option<i32>,
    pub status: String,
    pub ai_excluded: bool,
    pub project_type: String,
    pub parent_project_id: Option<Uuid>,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub priority: Option<i16>,
    pub is_required: bool,
    pub weight: f64,
    pub template_id: Option<Uuid>,
    pub template_version: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct StageRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: String,
    pub position: i32,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub priority: Option<i16>,
    pub is_required: bool,
    pub weight: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct GoalRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub stage_id: Option<Uuid>,
    pub parent_goal_id: Option<Uuid>,
    pub title: String,
    pub description: String,
    pub criterion_type: String,
    pub priority: Option<i16>,
    pub is_required: bool,
    pub weight: f64,
    pub due_date: Option<NaiveDate>,
    pub target_value: Option<f64>,
    pub current_value: Option<f64>,
    pub unit: Option<String>,
    pub completed_at: Option<DateTime<Utc>>,
    pub completion_snapshot: Option<Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ChecklistItemRow {
    pub id: Uuid,
    pub goal_id: Uuid,
    pub title: String,
    pub is_required: bool,
    pub weight: f64,
    pub done: bool,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ExamAttemptRow {
    pub id: Uuid,
    pub goal_id: Uuid,
    pub title: String,
    pub score_percent: Option<f64>,
    pub passed: bool,
    pub taken_on: NaiveDate,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct CheckpointRow {
    pub id: Uuid,
    pub goal_id: Uuid,
    pub title: String,
    pub due_date: Option<NaiveDate>,
    pub note: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct TaskRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub goal_id: Option<Uuid>,
    pub title: String,
    pub notes: String,
    pub resume_point: String,
    pub completed_at: Option<DateTime<Utc>>,
    pub priority: Option<i16>,
    pub estimated_minutes: Option<i32>,
    pub buffer_minutes: i32,
    pub is_required: bool,
    pub weight: f64,
    pub split_at: Option<DateTime<Utc>>,
    pub split_from_task_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct DependencyRow {
    pub task_id: Uuid,
    pub depends_on_task_id: Uuid,
}

#[derive(Debug, Clone, FromRow)]
pub struct TaskFocusSumRow {
    pub task_id: Uuid,
    pub minutes: i64,
}

// ---------------------------------------------------------------------------
// Projects
// ---------------------------------------------------------------------------

pub async fn list_projects(pool: &PgPool, user_id: Uuid) -> Result<Vec<ProjectRow>, sqlx::Error> {
    sqlx::query_as::<_, ProjectRow>(
        "SELECT id, user_id, name, description, outcome, current_level, weekly_minutes, status, \
                ai_excluded, project_type, parent_project_id, start_date, due_date, priority, \
                is_required, weight, template_id, template_version, created_at, updated_at \
         FROM projects WHERE user_id = $1 ORDER BY updated_at DESC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn find_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<ProjectRow>, sqlx::Error> {
    sqlx::query_as::<_, ProjectRow>(
        "SELECT id, user_id, name, description, outcome, current_level, weekly_minutes, status, \
                ai_excluded, project_type, parent_project_id, start_date, due_date, priority, \
                is_required, weight, template_id, template_version, created_at, updated_at \
         FROM projects WHERE id = $1 AND user_id = $2",
    )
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
    outcome: &str,
    current_level: &str,
    weekly_minutes: Option<i32>,
    project_type: &str,
    parent_project_id: Option<Uuid>,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    priority: Option<i16>,
    is_required: bool,
    weight: f64,
    template_id: Option<Uuid>,
    template_version: Option<i32>,
    now: DateTime<Utc>,
) -> Result<ProjectRow, sqlx::Error> {
    sqlx::query_as::<_, ProjectRow>(
        "INSERT INTO projects \
            (id, user_id, name, description, outcome, current_level, weekly_minutes, status, \
             ai_excluded, project_type, parent_project_id, start_date, due_date, priority, \
             is_required, weight, template_id, template_version, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'active', false, $8, $9, $10, $11, $12, $13, $14, \
                 $15, $16, $17, $17) \
         RETURNING id, user_id, name, description, outcome, current_level, weekly_minutes, status, \
                   ai_excluded, project_type, parent_project_id, start_date, due_date, priority, \
                   is_required, weight, template_id, template_version, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(description)
    .bind(outcome)
    .bind(current_level)
    .bind(weekly_minutes)
    .bind(project_type)
    .bind(parent_project_id)
    .bind(start_date)
    .bind(due_date)
    .bind(priority)
    .bind(is_required)
    .bind(weight)
    .bind(template_id)
    .bind(template_version)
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
    outcome: &str,
    current_level: &str,
    weekly_minutes: Option<i32>,
    status: &str,
    ai_excluded: bool,
    project_type: &str,
    parent_project_id: Option<Uuid>,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    priority: Option<i16>,
    is_required: bool,
    weight: f64,
    updated_at: DateTime<Utc>,
) -> Result<Option<ProjectRow>, sqlx::Error> {
    sqlx::query_as::<_, ProjectRow>(
        "UPDATE projects SET name = $3, description = $4, outcome = $5, current_level = $6, \
                weekly_minutes = $7, status = $8, ai_excluded = $9, project_type = $10, \
                parent_project_id = $11, start_date = $12, due_date = $13, priority = $14, \
                is_required = $15, weight = $16, updated_at = $17 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, user_id, name, description, outcome, current_level, weekly_minutes, status, \
                   ai_excluded, project_type, parent_project_id, start_date, due_date, priority, \
                   is_required, weight, template_id, template_version, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(description)
    .bind(outcome)
    .bind(current_level)
    .bind(weekly_minutes)
    .bind(status)
    .bind(ai_excluded)
    .bind(project_type)
    .bind(parent_project_id)
    .bind(start_date)
    .bind(due_date)
    .bind(priority)
    .bind(is_required)
    .bind(weight)
    .bind(updated_at)
    .fetch_optional(pool)
    .await
}

// ---------------------------------------------------------------------------
// Stages
// ---------------------------------------------------------------------------

pub async fn list_stages(pool: &PgPool, user_id: Uuid) -> Result<Vec<StageRow>, sqlx::Error> {
    sqlx::query_as::<_, StageRow>(
        "SELECT id, user_id, project_id, name, description, position, start_date, due_date, \
                priority, is_required, weight, created_at, updated_at \
         FROM stages WHERE user_id = $1 ORDER BY project_id, position ASC, created_at ASC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn max_stage_position(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<i32, sqlx::Error> {
    let value: Option<i32> = sqlx::query_scalar(
        "SELECT MAX(position) FROM stages WHERE user_id = $1 AND project_id = $2",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    Ok(value.unwrap_or(-1) + 1)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_stage(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    project_id: Uuid,
    name: &str,
    description: &str,
    position: i32,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    priority: Option<i16>,
    is_required: bool,
    weight: f64,
    now: DateTime<Utc>,
) -> Result<StageRow, sqlx::Error> {
    sqlx::query_as::<_, StageRow>(
        "INSERT INTO stages \
            (id, user_id, project_id, name, description, position, start_date, due_date, priority, \
             is_required, weight, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $12) \
         RETURNING id, user_id, project_id, name, description, position, start_date, due_date, \
                   priority, is_required, weight, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(name)
    .bind(description)
    .bind(position)
    .bind(start_date)
    .bind(due_date)
    .bind(priority)
    .bind(is_required)
    .bind(weight)
    .bind(now)
    .fetch_one(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_stage(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    description: &str,
    position: i32,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    priority: Option<i16>,
    is_required: bool,
    weight: f64,
    updated_at: DateTime<Utc>,
) -> Result<Option<StageRow>, sqlx::Error> {
    sqlx::query_as::<_, StageRow>(
        "UPDATE stages SET name = $3, description = $4, position = $5, start_date = $6, \
                due_date = $7, priority = $8, is_required = $9, weight = $10, updated_at = $11 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, user_id, project_id, name, description, position, start_date, due_date, \
                   priority, is_required, weight, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(description)
    .bind(position)
    .bind(start_date)
    .bind(due_date)
    .bind(priority)
    .bind(is_required)
    .bind(weight)
    .bind(updated_at)
    .fetch_optional(pool)
    .await
}

// ---------------------------------------------------------------------------
// Goals and criterion records
// ---------------------------------------------------------------------------

pub async fn list_goals(pool: &PgPool, user_id: Uuid) -> Result<Vec<GoalRow>, sqlx::Error> {
    sqlx::query_as::<_, GoalRow>(
        "SELECT id, user_id, project_id, stage_id, parent_goal_id, title, description, \
                criterion_type, priority, is_required, weight, due_date, target_value, current_value, \
                unit, completed_at, completion_snapshot, created_at, updated_at \
         FROM goals WHERE user_id = $1 ORDER BY created_at ASC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn find_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
) -> Result<Option<GoalRow>, sqlx::Error> {
    sqlx::query_as::<_, GoalRow>(
        "SELECT id, user_id, project_id, stage_id, parent_goal_id, title, description, \
                criterion_type, priority, is_required, weight, due_date, target_value, current_value, \
                unit, completed_at, completion_snapshot, created_at, updated_at \
         FROM goals WHERE id = $1 AND user_id = $2",
    )
    .bind(goal_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_goal(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    project_id: Uuid,
    stage_id: Option<Uuid>,
    parent_goal_id: Option<Uuid>,
    title: &str,
    description: &str,
    criterion_type: &str,
    priority: Option<i16>,
    is_required: bool,
    weight: f64,
    due_date: Option<NaiveDate>,
    target_value: Option<f64>,
    current_value: Option<f64>,
    unit: Option<&str>,
    now: DateTime<Utc>,
) -> Result<GoalRow, sqlx::Error> {
    sqlx::query_as::<_, GoalRow>(
        "INSERT INTO goals \
            (id, user_id, project_id, stage_id, parent_goal_id, title, description, criterion_type, \
             priority, is_required, weight, due_date, target_value, current_value, unit, \
             created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $16) \
         RETURNING id, user_id, project_id, stage_id, parent_goal_id, title, description, \
                   criterion_type, priority, is_required, weight, due_date, target_value, \
                   current_value, unit, completed_at, completion_snapshot, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(stage_id)
    .bind(parent_goal_id)
    .bind(title)
    .bind(description)
    .bind(criterion_type)
    .bind(priority)
    .bind(is_required)
    .bind(weight)
    .bind(due_date)
    .bind(target_value)
    .bind(current_value)
    .bind(unit)
    .bind(now)
    .fetch_one(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    project_id: Uuid,
    stage_id: Option<Uuid>,
    parent_goal_id: Option<Uuid>,
    title: &str,
    description: &str,
    criterion_type: &str,
    priority: Option<i16>,
    is_required: bool,
    weight: f64,
    due_date: Option<NaiveDate>,
    target_value: Option<f64>,
    current_value: Option<f64>,
    unit: Option<&str>,
    updated_at: DateTime<Utc>,
) -> Result<Option<GoalRow>, sqlx::Error> {
    sqlx::query_as::<_, GoalRow>(
        "UPDATE goals SET project_id = $3, stage_id = $4, parent_goal_id = $5, title = $6, \
                description = $7, criterion_type = $8, priority = $9, is_required = $10, \
                weight = $11, due_date = $12, target_value = $13, current_value = $14, unit = $15, \
                updated_at = $16 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, user_id, project_id, stage_id, parent_goal_id, title, description, \
                   criterion_type, priority, is_required, weight, due_date, target_value, \
                   current_value, unit, completed_at, completion_snapshot, created_at, updated_at",
    )
    .bind(goal_id)
    .bind(user_id)
    .bind(project_id)
    .bind(stage_id)
    .bind(parent_goal_id)
    .bind(title)
    .bind(description)
    .bind(criterion_type)
    .bind(priority)
    .bind(is_required)
    .bind(weight)
    .bind(due_date)
    .bind(target_value)
    .bind(current_value)
    .bind(unit)
    .bind(updated_at)
    .fetch_optional(pool)
    .await
}

pub async fn complete_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    completed_at: DateTime<Utc>,
    snapshot: &Value,
) -> Result<Option<GoalRow>, sqlx::Error> {
    sqlx::query_as::<_, GoalRow>(
        "UPDATE goals SET completed_at = $3, completion_snapshot = $4, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND completed_at IS NULL \
         RETURNING id, user_id, project_id, stage_id, parent_goal_id, title, description, \
                   criterion_type, priority, is_required, weight, due_date, target_value, \
                   current_value, unit, completed_at, completion_snapshot, created_at, updated_at",
    )
    .bind(goal_id)
    .bind(user_id)
    .bind(completed_at)
    .bind(snapshot)
    .fetch_optional(pool)
    .await
}

pub async fn reopen_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    updated_at: DateTime<Utc>,
) -> Result<Option<GoalRow>, sqlx::Error> {
    sqlx::query_as::<_, GoalRow>(
        "UPDATE goals SET completed_at = NULL, completion_snapshot = NULL, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND completed_at IS NOT NULL \
         RETURNING id, user_id, project_id, stage_id, parent_goal_id, title, description, \
                   criterion_type, priority, is_required, weight, due_date, target_value, \
                   current_value, unit, completed_at, completion_snapshot, created_at, updated_at",
    )
    .bind(goal_id)
    .bind(user_id)
    .bind(updated_at)
    .fetch_optional(pool)
    .await
}

pub async fn insert_goal_event(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    event_type: &str,
    payload: &Value,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO goal_events (id, user_id, goal_id, event_type, payload, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(Uuid::now_v7())
    .bind(user_id)
    .bind(goal_id)
    .bind(event_type)
    .bind(payload)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_checklist_items(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<ChecklistItemRow>, sqlx::Error> {
    sqlx::query_as::<_, ChecklistItemRow>(
        "SELECT id, user_id, goal_id, title, is_required, weight, done, position, created_at, updated_at \
         FROM goal_checklist_items WHERE user_id = $1 ORDER BY goal_id, position ASC, created_at ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn next_checklist_position(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
) -> Result<i32, sqlx::Error> {
    let value: Option<i32> = sqlx::query_scalar(
        "SELECT MAX(position) FROM goal_checklist_items WHERE user_id = $1 AND goal_id = $2",
    )
    .bind(user_id)
    .bind(goal_id)
    .fetch_one(pool)
    .await?;
    Ok(value.unwrap_or(-1) + 1)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_checklist_item(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    goal_id: Uuid,
    title: &str,
    is_required: bool,
    weight: f64,
    position: i32,
    now: DateTime<Utc>,
) -> Result<ChecklistItemRow, sqlx::Error> {
    sqlx::query_as::<_, ChecklistItemRow>(
        "INSERT INTO goal_checklist_items \
            (id, user_id, goal_id, title, is_required, weight, done, position, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, false, $7, $8, $8) \
         RETURNING id, user_id, goal_id, title, is_required, weight, done, position, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(goal_id)
    .bind(title)
    .bind(is_required)
    .bind(weight)
    .bind(position)
    .bind(now)
    .fetch_one(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_checklist_item(
    pool: &PgPool,
    user_id: Uuid,
    item_id: Uuid,
    title: &str,
    is_required: bool,
    weight: f64,
    done: bool,
    updated_at: DateTime<Utc>,
) -> Result<Option<ChecklistItemRow>, sqlx::Error> {
    sqlx::query_as::<_, ChecklistItemRow>(
        "UPDATE goal_checklist_items SET title = $3, is_required = $4, weight = $5, done = $6, \
                updated_at = $7 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, user_id, goal_id, title, is_required, weight, done, position, created_at, updated_at",
    )
    .bind(item_id)
    .bind(user_id)
    .bind(title)
    .bind(is_required)
    .bind(weight)
    .bind(done)
    .bind(updated_at)
    .fetch_optional(pool)
    .await
}

pub async fn delete_checklist_item(
    pool: &PgPool,
    user_id: Uuid,
    item_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM goal_checklist_items WHERE id = $1 AND user_id = $2")
        .bind(item_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_exam_attempts(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<ExamAttemptRow>, sqlx::Error> {
    sqlx::query_as::<_, ExamAttemptRow>(
        "SELECT id, user_id, goal_id, title, score_percent, passed, taken_on, created_at \
         FROM goal_exam_attempts WHERE user_id = $1 \
         ORDER BY goal_id, taken_on DESC, created_at DESC, id DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_exam_attempt(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    goal_id: Uuid,
    title: &str,
    score_percent: Option<f64>,
    passed: bool,
    taken_on: NaiveDate,
    now: DateTime<Utc>,
) -> Result<ExamAttemptRow, sqlx::Error> {
    sqlx::query_as::<_, ExamAttemptRow>(
        "INSERT INTO goal_exam_attempts \
            (id, user_id, goal_id, title, score_percent, passed, taken_on, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         RETURNING id, user_id, goal_id, title, score_percent, passed, taken_on, created_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(goal_id)
    .bind(title)
    .bind(score_percent)
    .bind(passed)
    .bind(taken_on)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn delete_exam_attempt(
    pool: &PgPool,
    user_id: Uuid,
    attempt_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM goal_exam_attempts WHERE id = $1 AND user_id = $2")
        .bind(attempt_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_checkpoints(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<CheckpointRow>, sqlx::Error> {
    sqlx::query_as::<_, CheckpointRow>(
        "SELECT id, user_id, goal_id, title, due_date, note, created_at, updated_at \
         FROM goal_checkpoints WHERE user_id = $1 \
         ORDER BY goal_id, due_date NULLS LAST, created_at ASC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_checkpoint(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    goal_id: Uuid,
    title: &str,
    due_date: Option<NaiveDate>,
    note: &str,
    now: DateTime<Utc>,
) -> Result<CheckpointRow, sqlx::Error> {
    sqlx::query_as::<_, CheckpointRow>(
        "INSERT INTO goal_checkpoints \
            (id, user_id, goal_id, title, due_date, note, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7) \
         RETURNING id, user_id, goal_id, title, due_date, note, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(goal_id)
    .bind(title)
    .bind(due_date)
    .bind(note)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn update_checkpoint(
    pool: &PgPool,
    user_id: Uuid,
    checkpoint_id: Uuid,
    title: &str,
    due_date: Option<NaiveDate>,
    note: &str,
    updated_at: DateTime<Utc>,
) -> Result<Option<CheckpointRow>, sqlx::Error> {
    sqlx::query_as::<_, CheckpointRow>(
        "UPDATE goal_checkpoints SET title = $3, due_date = $4, note = $5, updated_at = $6 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, user_id, goal_id, title, due_date, note, created_at, updated_at",
    )
    .bind(checkpoint_id)
    .bind(user_id)
    .bind(title)
    .bind(due_date)
    .bind(note)
    .bind(updated_at)
    .fetch_optional(pool)
    .await
}

pub async fn delete_checkpoint(
    pool: &PgPool,
    user_id: Uuid,
    checkpoint_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM goal_checkpoints WHERE id = $1 AND user_id = $2")
        .bind(checkpoint_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

// ---------------------------------------------------------------------------
// Tasks and dependencies
// ---------------------------------------------------------------------------

pub async fn list_tasks(pool: &PgPool, user_id: Uuid) -> Result<Vec<TaskRow>, sqlx::Error> {
    sqlx::query_as::<_, TaskRow>(
        "SELECT id, user_id, project_id, goal_id, title, notes, resume_point, completed_at, priority, \
                estimated_minutes, buffer_minutes, is_required, weight, split_at, split_from_task_id, \
                created_at, updated_at \
         FROM tasks WHERE user_id = $1 ORDER BY created_at ASC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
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
    priority: Option<i16>,
    estimated_minutes: Option<i32>,
    buffer_minutes: i32,
    is_required: bool,
    weight: f64,
    now: DateTime<Utc>,
) -> Result<TaskRow, sqlx::Error> {
    sqlx::query_as::<_, TaskRow>(
        "INSERT INTO tasks \
            (id, user_id, project_id, goal_id, title, notes, priority, estimated_minutes, \
             buffer_minutes, is_required, weight, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $12) \
         RETURNING id, user_id, project_id, goal_id, title, notes, resume_point, completed_at, priority, \
                   estimated_minutes, buffer_minutes, is_required, weight, split_at, \
                   split_from_task_id, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(goal_id)
    .bind(title)
    .bind(notes)
    .bind(priority)
    .bind(estimated_minutes)
    .bind(buffer_minutes)
    .bind(is_required)
    .bind(weight)
    .bind(now)
    .fetch_one(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
    goal_id: Option<Uuid>,
    title: &str,
    notes: &str,
    priority: Option<i16>,
    estimated_minutes: Option<i32>,
    buffer_minutes: i32,
    is_required: bool,
    weight: f64,
    updated_at: DateTime<Utc>,
) -> Result<Option<TaskRow>, sqlx::Error> {
    sqlx::query_as::<_, TaskRow>(
        "UPDATE tasks SET goal_id = $3, title = $4, notes = $5, priority = $6, \
                estimated_minutes = $7, buffer_minutes = $8, is_required = $9, weight = $10, \
                updated_at = $11 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, user_id, project_id, goal_id, title, notes, resume_point, completed_at, priority, \
                   estimated_minutes, buffer_minutes, is_required, weight, split_at, \
                   split_from_task_id, created_at, updated_at",
    )
    .bind(task_id)
    .bind(user_id)
    .bind(goal_id)
    .bind(title)
    .bind(notes)
    .bind(priority)
    .bind(estimated_minutes)
    .bind(buffer_minutes)
    .bind(is_required)
    .bind(weight)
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
        "UPDATE tasks SET completed_at = COALESCE(completed_at, $3), resume_point = '', \
                updated_at = $3 \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(task_id)
    .bind(user_id)
    .bind(completed_at)
    .execute(connection)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn set_task_resume_point_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    task_id: Uuid,
    resume_point: &str,
    updated_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE tasks SET resume_point = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(task_id)
    .bind(user_id)
    .bind(resume_point)
    .bind(updated_at)
    .execute(connection)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_dependencies(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<DependencyRow>, sqlx::Error> {
    sqlx::query_as::<_, DependencyRow>(
        "SELECT td.task_id, td.depends_on_task_id \
         FROM task_dependencies td JOIN tasks t ON t.id = td.task_id \
         WHERE t.user_id = $1 ORDER BY td.task_id, td.depends_on_task_id",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn delete_dependencies_for_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM task_dependencies td USING tasks t \
         WHERE td.task_id = $2 AND t.id = $2 AND t.user_id = $1",
    )
    .bind(user_id)
    .bind(task_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn insert_dependency(
    pool: &PgPool,
    task_id: Uuid,
    depends_on_task_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO task_dependencies (task_id, depends_on_task_id) VALUES ($1, $2) \
         ON CONFLICT DO NOTHING",
    )
    .bind(task_id)
    .bind(depends_on_task_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn task_focus_minutes(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<TaskFocusSumRow>, sqlx::Error> {
    sqlx::query_as::<_, TaskFocusSumRow>(
        "SELECT task_id, COALESCE(SUM(minutes), 0)::bigint AS minutes \
         FROM focus_sessions WHERE user_id = $1 AND status = 'completed' \
         GROUP BY task_id",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

#[derive(Debug)]
pub struct NewSplitTask {
    pub id: Uuid,
    pub title: String,
    pub notes: String,
    pub priority: Option<i16>,
    pub estimated_minutes: Option<i32>,
    pub buffer_minutes: i32,
    pub is_required: bool,
    pub weight: f64,
}

#[derive(Debug)]
pub enum SplitTaskError {
    NotFound,
    Completed,
    HasFocus,
    AlreadySplit,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for SplitTaskError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

type SplitTaskState = Option<(Option<DateTime<Utc>>, Option<DateTime<Utc>>)>;

/// Splits a task into new sibling tasks inside one transaction.
///
/// The original row becomes history (`split_at`), its planned plan items are
/// cancelled with events, its prerequisites are copied to every new part, and
/// tasks that depended on the original now depend on all new parts.
pub async fn split_task_in_tx(
    pool: &PgPool,
    user_id: Uuid,
    original: &TaskRow,
    parts: &[NewSplitTask],
    now: DateTime<Utc>,
) -> Result<(), SplitTaskError> {
    let mut tx = pool.begin().await?;

    let state: SplitTaskState = sqlx::query_as(
        "SELECT completed_at, split_at FROM tasks \
         WHERE id = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(original.id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((completed_at, split_at)) = state else {
        return Err(SplitTaskError::NotFound);
    };
    if completed_at.is_some() {
        return Err(SplitTaskError::Completed);
    }
    if split_at.is_some() {
        return Err(SplitTaskError::AlreadySplit);
    }

    let focus_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM focus_sessions \
         WHERE user_id = $1 AND task_id = $2 AND status = 'completed'",
    )
    .bind(user_id)
    .bind(original.id)
    .fetch_one(&mut *tx)
    .await?;
    if focus_count > 0 {
        return Err(SplitTaskError::HasFocus);
    }

    let prerequisites: Vec<Uuid> =
        sqlx::query_scalar("SELECT depends_on_task_id FROM task_dependencies WHERE task_id = $1")
            .bind(original.id)
            .fetch_all(&mut *tx)
            .await?;
    let dependents: Vec<Uuid> =
        sqlx::query_scalar("SELECT task_id FROM task_dependencies WHERE depends_on_task_id = $1")
            .bind(original.id)
            .fetch_all(&mut *tx)
            .await?;

    for part in parts {
        sqlx::query(
            "INSERT INTO tasks \
                (id, user_id, project_id, goal_id, title, notes, priority, estimated_minutes, \
                 buffer_minutes, is_required, weight, split_from_task_id, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $13)",
        )
        .bind(part.id)
        .bind(user_id)
        .bind(original.project_id)
        .bind(original.goal_id)
        .bind(&part.title)
        .bind(&part.notes)
        .bind(part.priority)
        .bind(part.estimated_minutes)
        .bind(part.buffer_minutes)
        .bind(part.is_required)
        .bind(part.weight)
        .bind(original.id)
        .bind(now)
        .execute(&mut *tx)
        .await?;

        for prerequisite in &prerequisites {
            sqlx::query(
                "INSERT INTO task_dependencies (task_id, depends_on_task_id) VALUES ($1, $2) \
                 ON CONFLICT DO NOTHING",
            )
            .bind(part.id)
            .bind(prerequisite)
            .execute(&mut *tx)
            .await?;
        }
    }

    for dependent in &dependents {
        for part in parts {
            sqlx::query(
                "INSERT INTO task_dependencies (task_id, depends_on_task_id) VALUES ($1, $2) \
                 ON CONFLICT DO NOTHING",
            )
            .bind(dependent)
            .bind(part.id)
            .execute(&mut *tx)
            .await?;
        }
    }
    sqlx::query("DELETE FROM task_dependencies WHERE depends_on_task_id = $1")
        .bind(original.id)
        .execute(&mut *tx)
        .await?;

    let cancelled: Vec<(Uuid, NaiveDate)> = sqlx::query_as(
        "UPDATE plan_items SET status = 'cancelled', updated_at = $3 \
         WHERE user_id = $1 AND task_id = $2 AND status = 'planned' \
         RETURNING id, planned_for",
    )
    .bind(user_id)
    .bind(original.id)
    .bind(now)
    .fetch_all(&mut *tx)
    .await?;
    for (plan_item_id, planned_for) in cancelled {
        sqlx::query(
            "INSERT INTO plan_item_events \
                (id, user_id, plan_item_id, task_id, event_type, from_date, to_date, created_at) \
             VALUES ($1, $2, $3, $4, 'cancelled', $5, NULL, $6)",
        )
        .bind(Uuid::now_v7())
        .bind(user_id)
        .bind(plan_item_id)
        .bind(original.id)
        .bind(planned_for)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query("UPDATE tasks SET split_at = $3, updated_at = $3 WHERE id = $1 AND user_id = $2")
        .bind(original.id)
        .bind(user_id)
        .bind(now)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Transaction helpers used when materializing a project template
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub(crate) async fn insert_project_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    description: &str,
    project_type: &str,
    parent_project_id: Option<Uuid>,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    priority: Option<i16>,
    is_required: bool,
    weight: f64,
    template_id: Option<Uuid>,
    template_version: Option<i32>,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO projects \
            (id, user_id, name, description, status, ai_excluded, project_type, parent_project_id, \
             start_date, due_date, priority, is_required, weight, template_id, template_version, \
             created_at, updated_at) \
         VALUES ($1, $2, $3, $4, 'active', false, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $14)",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(description)
    .bind(project_type)
    .bind(parent_project_id)
    .bind(start_date)
    .bind(due_date)
    .bind(priority)
    .bind(is_required)
    .bind(weight)
    .bind(template_id)
    .bind(template_version)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn insert_stage_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
    project_id: Uuid,
    name: &str,
    description: &str,
    position: i32,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    priority: Option<i16>,
    is_required: bool,
    weight: f64,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO stages \
            (id, user_id, project_id, name, description, position, start_date, due_date, priority, \
             is_required, weight, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $12)",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(name)
    .bind(description)
    .bind(position)
    .bind(start_date)
    .bind(due_date)
    .bind(priority)
    .bind(is_required)
    .bind(weight)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn insert_goal_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
    project_id: Uuid,
    stage_id: Option<Uuid>,
    parent_goal_id: Option<Uuid>,
    title: &str,
    description: &str,
    criterion_type: &str,
    priority: Option<i16>,
    is_required: bool,
    weight: f64,
    due_date: Option<NaiveDate>,
    target_value: Option<f64>,
    current_value: Option<f64>,
    unit: Option<&str>,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO goals \
            (id, user_id, project_id, stage_id, parent_goal_id, title, description, criterion_type, \
             priority, is_required, weight, due_date, target_value, current_value, unit, \
             created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $16)",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(stage_id)
    .bind(parent_goal_id)
    .bind(title)
    .bind(description)
    .bind(criterion_type)
    .bind(priority)
    .bind(is_required)
    .bind(weight)
    .bind(due_date)
    .bind(target_value)
    .bind(current_value)
    .bind(unit)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn insert_checklist_item_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
    goal_id: Uuid,
    title: &str,
    is_required: bool,
    weight: f64,
    position: i32,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO goal_checklist_items \
            (id, user_id, goal_id, title, is_required, weight, done, position, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, false, $7, $8, $8)",
    )
    .bind(id)
    .bind(user_id)
    .bind(goal_id)
    .bind(title)
    .bind(is_required)
    .bind(weight)
    .bind(position)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn insert_task_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
    project_id: Uuid,
    goal_id: Option<Uuid>,
    title: &str,
    notes: &str,
    priority: Option<i16>,
    estimated_minutes: Option<i32>,
    buffer_minutes: i32,
    is_required: bool,
    weight: f64,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO tasks \
            (id, user_id, project_id, goal_id, title, notes, priority, estimated_minutes, \
             buffer_minutes, is_required, weight, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $12)",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(goal_id)
    .bind(title)
    .bind(notes)
    .bind(priority)
    .bind(estimated_minutes)
    .bind(buffer_minutes)
    .bind(is_required)
    .bind(weight)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Latest user-accepted AI estimate for each goal. Pending and rejected
/// proposals never affect progress.
pub(crate) async fn accepted_ai_estimates(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<(Uuid, i32)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT DISTINCT ON (goal_id) goal_id, estimated_percent \
         FROM goal_ai_evaluations \
         WHERE user_id = $1 AND status = 'accepted' \
         ORDER BY goal_id, decided_at DESC NULLS LAST, created_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub(crate) async fn insert_dependency_tx(
    connection: &mut PgConnection,
    task_id: Uuid,
    depends_on_task_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO task_dependencies (task_id, depends_on_task_id) VALUES ($1, $2) \
         ON CONFLICT DO NOTHING",
    )
    .bind(task_id)
    .bind(depends_on_task_id)
    .execute(&mut *connection)
    .await?;
    Ok(())
}
