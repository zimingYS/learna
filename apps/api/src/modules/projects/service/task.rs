use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::error::ServiceError;
use crate::shared::id::new_id;

use super::super::model::{
    CreateTaskRequest, SplitTaskRequest, SplitTaskResponse, Task, UpdateTaskRequest,
};
use super::super::repo::{self, NewSplitTask, SplitTaskError};
use super::super::validation as v;
use super::build;
use super::validate_task_dependencies;

fn ensure_goal_in_project(
    snapshot: &build::Snapshot,
    goal_id: Uuid,
    project_id: Uuid,
) -> Result<(), ServiceError> {
    let goal = snapshot
        .goals
        .iter()
        .find(|goal| goal.id == goal_id)
        .ok_or(ServiceError::NotFound)?;
    if goal.project_id != project_id {
        return Err(ServiceError::validation("goalId", "目标不属于该项目"));
    }
    Ok(())
}

fn task_conflict(code: &'static str, message: &'static str) -> ServiceError {
    ServiceError::conflict(code, message)
}

fn split_error(error: SplitTaskError) -> ServiceError {
    match error {
        SplitTaskError::NotFound => ServiceError::NotFound,
        SplitTaskError::Completed => task_conflict("task_completed", "已完成的任务不能拆分"),
        SplitTaskError::HasFocus => {
            task_conflict("task_has_focus", "已有完成专注记录的任务不能拆分")
        }
        SplitTaskError::AlreadySplit => task_conflict("task_already_split", "该任务已经拆分"),
        SplitTaskError::Database(error) => error.into(),
    }
}

pub async fn create_task(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: CreateTaskRequest,
) -> Result<Task, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    if !snapshot
        .projects
        .iter()
        .any(|project| project.id == project_id)
    {
        return Err(ServiceError::NotFound);
    }

    let title = v::required_text(request.title.as_deref(), "title", "任务标题", 200)?;
    let notes = v::optional_text(request.notes.as_deref(), "notes", "任务备注", 5000)?;
    if let Some(goal_id) = request.goal_id {
        ensure_goal_in_project(&snapshot, goal_id, project_id)?;
    }
    let priority = v::validate_priority(request.priority, "priority")?;
    let estimated_minutes = match request.estimated_minutes {
        Some(value) => Some(v::validate_minutes(
            Some(value),
            "estimatedMinutes",
            "估时",
            false,
        )?),
        None => None,
    };
    let buffer_minutes = match request.buffer_minutes {
        Some(value) => v::validate_minutes(Some(value), "bufferMinutes", "缓冲时间", true)?,
        None => 0,
    };
    let is_required = request.is_required.unwrap_or(true);
    let weight = v::validate_weight(request.weight.unwrap_or(1.0), "weight")?;
    let dependencies = request.depends_on_task_ids.unwrap_or_default();
    let dependencies = validate_task_dependencies(&snapshot, None, project_id, &dependencies)?;

    let id = new_id();
    let now = Utc::now();
    repo::insert_task(
        pool,
        user_id,
        id,
        project_id,
        request.goal_id,
        &title,
        &notes,
        priority,
        estimated_minutes,
        buffer_minutes,
        is_required,
        weight,
        now,
    )
    .await?;
    for dependency in dependencies {
        repo::insert_dependency(pool, id, dependency).await?;
    }

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_task(&snapshot, id).ok_or_else(|| ServiceError::internal("task was not persisted"))
}

pub async fn update_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
    request: UpdateTaskRequest,
) -> Result<Task, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let current = snapshot
        .tasks
        .iter()
        .find(|task| task.id == task_id)
        .cloned()
        .ok_or(ServiceError::NotFound)?;

    let title = match request.title.as_deref() {
        Some(raw) => v::required_text(Some(raw), "title", "任务标题", 200)?,
        None => current.title.clone(),
    };
    let notes = match request.notes.as_deref() {
        Some(raw) => v::optional_text(Some(raw), "notes", "任务备注", 5000)?,
        None => current.notes.clone(),
    };
    let goal_id = match request.goal_id {
        Some(Some(goal_id)) => {
            ensure_goal_in_project(&snapshot, goal_id, current.project_id)?;
            Some(goal_id)
        }
        Some(None) => None,
        None => current.goal_id,
    };
    let priority = match request.priority {
        Some(None) => None,
        Some(Some(value)) => v::validate_priority(Some(value), "priority")?,
        None => current.priority,
    };
    let estimated_minutes = match request.estimated_minutes {
        Some(None) => None,
        Some(Some(value)) => Some(v::validate_minutes(
            Some(value),
            "estimatedMinutes",
            "估时",
            false,
        )?),
        None => current.estimated_minutes,
    };
    let buffer_minutes = match request.buffer_minutes {
        Some(value) => v::validate_minutes(Some(value), "bufferMinutes", "缓冲时间", true)?,
        None => current.buffer_minutes,
    };
    let is_required = request.is_required.unwrap_or(current.is_required);
    let weight = v::validate_weight(request.weight.unwrap_or(current.weight), "weight")?;
    let dependencies = match request.depends_on_task_ids {
        Some(ids) => Some(validate_task_dependencies(
            &snapshot,
            Some(task_id),
            current.project_id,
            &ids,
        )?),
        None => None,
    };

    repo::update_task(
        pool,
        user_id,
        task_id,
        goal_id,
        &title,
        &notes,
        priority,
        estimated_minutes,
        buffer_minutes,
        is_required,
        weight,
        Utc::now(),
    )
    .await?
    .ok_or(ServiceError::NotFound)?;

    if let Some(dependencies) = dependencies {
        repo::delete_dependencies_for_task(pool, user_id, task_id).await?;
        for dependency in dependencies {
            repo::insert_dependency(pool, task_id, dependency).await?;
        }
    }

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_task(&snapshot, task_id)
        .ok_or_else(|| ServiceError::internal("task was not persisted"))
}

pub async fn split_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
    request: SplitTaskRequest,
) -> Result<SplitTaskResponse, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let original = snapshot
        .tasks
        .iter()
        .find(|task| task.id == task_id)
        .cloned()
        .ok_or(ServiceError::NotFound)?;

    if original.completed_at.is_some() {
        return Err(task_conflict("task_completed", "已完成的任务不能拆分"));
    }
    if snapshot.focus_minutes.get(&task_id).copied().unwrap_or(0) > 0 {
        return Err(task_conflict(
            "task_has_focus",
            "已有完成专注记录的任务不能拆分",
        ));
    }
    if original.split_at.is_some() {
        return Err(task_conflict("task_already_split", "该任务已经拆分"));
    }

    let requested_parts = request.tasks.unwrap_or_default();
    if requested_parts.len() < 2 {
        return Err(ServiceError::validation("tasks", "拆分至少需要两个新任务"));
    }

    let mut parts = Vec::with_capacity(requested_parts.len());
    let mut new_ids = Vec::with_capacity(requested_parts.len());
    for (index, part) in requested_parts.into_iter().enumerate() {
        let title_field = format!("tasks[{index}].title");
        let notes_field = format!("tasks[{index}].notes");
        let priority_field = format!("tasks[{index}].priority");
        let estimate_field = format!("tasks[{index}].estimatedMinutes");
        let buffer_field = format!("tasks[{index}].bufferMinutes");
        let weight_field = format!("tasks[{index}].weight");

        let title = v::required_text(part.title.as_deref(), &title_field, "拆分后的任务标题", 200)?;
        let notes = match part.notes.as_deref() {
            Some(raw) => v::optional_text(Some(raw), &notes_field, "拆分后的任务备注", 5000)?,
            None => original.notes.clone(),
        };
        let priority = match part.priority {
            Some(value) => v::validate_priority(Some(value), &priority_field)?,
            None => original.priority,
        };
        let estimated_minutes = match part.estimated_minutes {
            Some(value) => Some(v::validate_minutes(
                Some(value),
                &estimate_field,
                "估时",
                false,
            )?),
            None => original.estimated_minutes,
        };
        let buffer_minutes = match part.buffer_minutes {
            Some(value) => v::validate_minutes(Some(value), &buffer_field, "缓冲时间", true)?,
            None => original.buffer_minutes,
        };
        let is_required = part.is_required.unwrap_or(original.is_required);
        let weight = v::validate_weight(part.weight.unwrap_or(original.weight), &weight_field)?;

        let id = new_id();
        new_ids.push(id);
        parts.push(NewSplitTask {
            id,
            title,
            notes,
            priority,
            estimated_minutes,
            buffer_minutes,
            is_required,
            weight,
        });
    }

    repo::split_task_in_tx(pool, user_id, &original, &parts, Utc::now())
        .await
        .map_err(split_error)?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let original = build::build_task(&snapshot, task_id)
        .ok_or_else(|| ServiceError::internal("original task was not reloaded"))?;
    let mut tasks = Vec::with_capacity(new_ids.len());
    for id in new_ids {
        let task = build::build_task(&snapshot, id)
            .ok_or_else(|| ServiceError::internal("split task was not reloaded"))?;
        tasks.push(task);
    }
    Ok(SplitTaskResponse { original, tasks })
}
