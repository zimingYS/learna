use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::shared::error::ServiceError;
use crate::shared::id::new_id;

use super::model::{
    CreateGoalRequest, CreateProjectRequest, CreateTaskRequest, Goal, GoalProgress, Project,
    ProjectDetail, ProjectRef, Task, UpdateGoalRequest, UpdateProjectRequest, UpdateTaskRequest,
};
use super::repo::{self, GoalWithProgressRow};

const PROJECT_STATUSES: [&str; 4] = ["active", "paused", "completed", "archived"];
const GOAL_MODES: [&str; 2] = ["task_count", "manual_percent"];

fn required_text(
    raw: Option<&str>,
    field: &str,
    label: &str,
    max_chars: usize,
) -> Result<String, ServiceError> {
    let value = raw.map(str::trim).unwrap_or("");
    if value.is_empty() {
        return Err(ServiceError::validation(field, format!("{label}不能为空")));
    }
    if value.chars().count() > max_chars {
        return Err(ServiceError::validation(
            field,
            format!("{label}不能超过 {max_chars} 个字符"),
        ));
    }
    Ok(value.to_owned())
}

fn validate_project_status(raw: &str) -> Result<&'static str, ServiceError> {
    let value = raw.trim();
    PROJECT_STATUSES
        .into_iter()
        .find(|candidate| *candidate == value)
        .ok_or_else(|| {
            ServiceError::validation(
                "status",
                "项目状态必须为 active、paused、completed 或 archived",
            )
        })
}

fn validate_goal_mode(raw: &str) -> Result<&'static str, ServiceError> {
    let value = raw.trim();
    GOAL_MODES
        .into_iter()
        .find(|candidate| *candidate == value)
        .ok_or_else(|| {
            ServiceError::validation(
                "progressMode",
                "目标进度模式必须为 task_count 或 manual_percent",
            )
        })
}

fn validate_manual_percent(value: i16) -> Result<i16, ServiceError> {
    if (0..=100).contains(&value) {
        Ok(value)
    } else {
        Err(ServiceError::validation(
            "manualPercent",
            "manualPercent 需为 0–100 的整数",
        ))
    }
}

fn goal_from_row(row: GoalWithProgressRow) -> Goal {
    Goal {
        id: row.id,
        project_id: row.project_id,
        title: row.title,
        description: row.description,
        progress_mode: row.progress_mode,
        manual_percent: row.manual_percent,
        progress: GoalProgress {
            percent: row.percent,
            done: row.done,
            total: row.total,
        },
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

async fn ensure_goal_in_project(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    project_id: Uuid,
) -> Result<(), ServiceError> {
    let goal = repo::find_goal_base(pool, user_id, goal_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if goal.project_id != project_id {
        return Err(ServiceError::validation("goalId", "目标不属于该项目"));
    }
    Ok(())
}

pub async fn list_projects(
    pool: &PgPool,
    user_id: Uuid,
    status: Option<&str>,
) -> Result<Vec<Project>, ServiceError> {
    let status = match status {
        Some(raw) => Some(validate_project_status(raw)?),
        None => None,
    };
    Ok(repo::list_projects(pool, user_id, status).await?)
}

pub async fn create_project(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateProjectRequest,
) -> Result<Project, ServiceError> {
    let name = required_text(request.name.as_deref(), "name", "项目名称", 120)?;
    let description = request.description.unwrap_or_default();
    let now = Utc::now();
    let id = new_id();

    Ok(repo::insert_project(pool, user_id, id, &name, &description, now).await?)
}

pub async fn get_project_detail(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<ProjectDetail, ServiceError> {
    let project = repo::find_project(pool, user_id, project_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let goals = repo::list_goals_with_progress(pool, user_id, project_id)
        .await?
        .into_iter()
        .map(goal_from_row)
        .collect();
    let tasks = repo::list_tasks(pool, user_id, project_id).await?;

    Ok(ProjectDetail {
        project,
        goals,
        tasks,
    })
}

pub async fn update_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: UpdateProjectRequest,
) -> Result<Project, ServiceError> {
    let current = repo::find_project(pool, user_id, project_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let name = match request.name {
        Some(raw) => required_text(Some(&raw), "name", "项目名称", 120)?,
        None => current.name,
    };
    let description = request.description.unwrap_or(current.description);
    let status = match request.status.as_deref() {
        Some(raw) => validate_project_status(raw)?.to_owned(),
        None => current.status,
    };
    let ai_excluded = request.ai_excluded.unwrap_or(current.ai_excluded);

    let updated = repo::update_project(
        pool,
        user_id,
        project_id,
        &name,
        &description,
        &status,
        ai_excluded,
        Utc::now(),
    )
    .await?
    .ok_or(ServiceError::NotFound)?;

    Ok(updated)
}

pub async fn create_goal(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: CreateGoalRequest,
) -> Result<Goal, ServiceError> {
    repo::find_project(pool, user_id, project_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    let title = required_text(request.title.as_deref(), "title", "目标标题", 200)?;
    let description = request.description.unwrap_or_default();
    let progress_mode = match request.progress_mode.as_deref() {
        Some(raw) => validate_goal_mode(raw)?,
        None => "task_count",
    };
    let manual_percent = if progress_mode == "manual_percent" {
        let value = request.manual_percent.ok_or_else(|| {
            ServiceError::validation("manualPercent", "手动进度模式需要提供 manualPercent")
        })?;
        Some(validate_manual_percent(value)?)
    } else {
        if request.manual_percent.is_some() {
            return Err(ServiceError::validation(
                "manualPercent",
                "任务计数进度模式下不能设置 manualPercent",
            ));
        }
        None
    };

    let now = Utc::now();
    let id = new_id();
    repo::insert_goal(
        pool,
        user_id,
        id,
        project_id,
        &title,
        &description,
        progress_mode,
        manual_percent,
        now,
    )
    .await?;

    let row = repo::find_goal_with_progress(pool, user_id, id)
        .await?
        .ok_or_else(|| ServiceError::internal("goal was not persisted"))?;
    Ok(goal_from_row(row))
}

pub async fn update_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    request: UpdateGoalRequest,
) -> Result<Goal, ServiceError> {
    let current = repo::find_goal_base(pool, user_id, goal_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    let title = match request.title {
        Some(raw) => required_text(Some(&raw), "title", "目标标题", 200)?,
        None => current.title,
    };
    let description = request.description.unwrap_or(current.description);
    let progress_mode = match request.progress_mode.as_deref() {
        Some(raw) => validate_goal_mode(raw)?,
        None => validate_goal_mode(&current.progress_mode)?,
    };

    let manual_percent = if progress_mode == "task_count" {
        if request.manual_percent.is_some() {
            return Err(ServiceError::validation(
                "manualPercent",
                "任务计数进度模式下不能设置 manualPercent",
            ));
        }
        None
    } else {
        match request.manual_percent {
            Some(value) => Some(validate_manual_percent(value)?),
            None if current.progress_mode == "manual_percent" => {
                Some(current.manual_percent.ok_or_else(|| {
                    ServiceError::internal("manual goal is missing manual_percent")
                })?)
            }
            None => {
                return Err(ServiceError::validation(
                    "manualPercent",
                    "手动进度模式需要提供 manualPercent",
                ));
            }
        }
    };

    let updated = repo::update_goal(
        pool,
        user_id,
        goal_id,
        &title,
        &description,
        progress_mode,
        manual_percent,
        Utc::now(),
    )
    .await?;
    if !updated {
        return Err(ServiceError::NotFound);
    }

    let row = repo::find_goal_with_progress(pool, user_id, goal_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    Ok(goal_from_row(row))
}

pub async fn create_task(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: CreateTaskRequest,
) -> Result<Task, ServiceError> {
    repo::find_project(pool, user_id, project_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    let title = required_text(request.title.as_deref(), "title", "任务标题", 200)?;
    let notes = request.notes.unwrap_or_default();
    if let Some(goal_id) = request.goal_id {
        ensure_goal_in_project(pool, user_id, goal_id, project_id).await?;
    }

    let now = Utc::now();
    let id = new_id();
    Ok(repo::insert_task(
        pool,
        user_id,
        id,
        project_id,
        request.goal_id,
        &title,
        &notes,
        now,
    )
    .await?)
}

pub async fn update_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
    request: UpdateTaskRequest,
) -> Result<Task, ServiceError> {
    let current = repo::find_task(pool, user_id, task_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    let title = match request.title {
        Some(raw) => required_text(Some(&raw), "title", "任务标题", 200)?,
        None => current.title,
    };
    let notes = request.notes.unwrap_or(current.notes);
    let goal_id = match request.goal_id {
        Some(Some(goal_id)) => {
            ensure_goal_in_project(pool, user_id, goal_id, current.project_id).await?;
            Some(goal_id)
        }
        Some(None) => None,
        None => current.goal_id,
    };

    let updated = repo::update_task(pool, user_id, task_id, goal_id, &title, &notes, Utc::now())
        .await?
        .ok_or(ServiceError::NotFound)?;

    Ok(updated)
}

pub async fn fetch_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
) -> Result<Option<Task>, sqlx::Error> {
    repo::find_task(pool, user_id, task_id).await
}

pub async fn fetch_project_ref(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<ProjectRef>, sqlx::Error> {
    repo::find_project_ref(pool, user_id, project_id).await
}

pub async fn complete_task_in_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    task_id: Uuid,
    completed_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    repo::complete_task_in_tx(connection, user_id, task_id, completed_at).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_project_status_and_goal_mode() {
        assert_eq!(validate_project_status("active").unwrap(), "active");
        assert_eq!(validate_project_status("paused").unwrap(), "paused");
        assert!(validate_project_status("deleted").is_err());
        assert_eq!(validate_goal_mode("task_count").unwrap(), "task_count");
        assert!(validate_goal_mode("automatic").is_err());
    }

    #[test]
    fn validates_required_text_and_manual_percent() {
        assert_eq!(
            required_text(Some("  项目  "), "name", "项目名称", 120).unwrap(),
            "项目"
        );
        assert!(required_text(Some("   "), "name", "项目名称", 120).is_err());
        assert_eq!(validate_manual_percent(0).unwrap(), 0);
        assert_eq!(validate_manual_percent(100).unwrap(), 100);
        assert!(validate_manual_percent(101).is_err());
    }
}
