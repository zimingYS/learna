use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::shared::error::ServiceError;

use super::model::{GoalOverview, ProjectRef, Task};
use super::repo;
use super::validation as v;

mod build;
mod goal;
mod project;
mod stage;
mod task;

pub use goal::{
    complete_goal, create_checklist_item, create_checkpoint, create_exam_attempt, create_goal,
    delete_checklist_item, delete_checkpoint, delete_exam_attempt, reopen_goal,
    update_checklist_item, update_checkpoint, update_goal,
};
pub use project::{create_project, get_project_detail, list_projects, update_project};
pub use stage::{create_stage, update_stage};
pub use task::{create_task, split_task, update_task};

pub(super) fn validate_project_parent(
    snapshot: &build::Snapshot,
    project_id: Option<Uuid>,
    parent_project_id: Option<Uuid>,
) -> Result<(), ServiceError> {
    let Some(parent_id) = parent_project_id else {
        return Ok(());
    };
    if let Some(project_id) = project_id
        && parent_id == project_id
    {
        return Err(ServiceError::validation(
            "parentProjectId",
            "项目不能作为自己的父项目",
        ));
    }
    if !snapshot
        .projects
        .iter()
        .any(|project| project.id == parent_id)
    {
        return Err(ServiceError::validation("parentProjectId", "父项目不存在"));
    }
    let mut seen = HashSet::new();
    let mut cursor = Some(parent_id);
    while let Some(id) = cursor {
        if Some(id) == project_id {
            return Err(ServiceError::validation(
                "parentProjectId",
                "父项目不能是当前项目的子项目",
            ));
        }
        if !seen.insert(id) {
            return Err(ServiceError::validation(
                "parentProjectId",
                "项目层级存在循环",
            ));
        }
        cursor = snapshot
            .projects
            .iter()
            .find(|project| project.id == id)
            .and_then(|project| project.parent_project_id);
    }
    Ok(())
}

pub(super) fn validate_goal_position(
    snapshot: &build::Snapshot,
    goal_id: Option<Uuid>,
    project_id: Uuid,
    parent_goal_id: Option<Uuid>,
    stage_id: Option<Uuid>,
) -> Result<(), ServiceError> {
    if parent_goal_id.is_some() && stage_id.is_some() {
        return Err(ServiceError::validation(
            "parentGoalId",
            "目标不能同时属于父目标和阶段",
        ));
    }
    if let Some(parent_id) = parent_goal_id {
        if Some(parent_id) == goal_id {
            return Err(ServiceError::validation(
                "parentGoalId",
                "目标不能作为自己的父目标",
            ));
        }
        let parent = snapshot
            .goals
            .iter()
            .find(|goal| goal.id == parent_id)
            .ok_or_else(|| ServiceError::validation("parentGoalId", "父目标不存在"))?;
        if parent.project_id != project_id {
            return Err(ServiceError::validation(
                "parentGoalId",
                "父目标必须属于同一项目",
            ));
        }
        let mut seen = HashSet::new();
        let mut cursor = Some(parent_id);
        while let Some(id) = cursor {
            if Some(id) == goal_id {
                return Err(ServiceError::validation(
                    "parentGoalId",
                    "父目标不能是当前目标的子目标",
                ));
            }
            if !seen.insert(id) {
                return Err(ServiceError::validation("parentGoalId", "目标层级存在循环"));
            }
            cursor = snapshot
                .goals
                .iter()
                .find(|goal| goal.id == id)
                .and_then(|goal| goal.parent_goal_id);
        }
    }
    if let Some(stage_id) = stage_id {
        let stage = snapshot
            .stages
            .iter()
            .find(|stage| stage.id == stage_id)
            .ok_or_else(|| ServiceError::validation("stageId", "阶段不存在"))?;
        if stage.project_id != project_id {
            return Err(ServiceError::validation("stageId", "阶段必须属于同一项目"));
        }
    }
    Ok(())
}

pub(super) fn validate_task_dependencies(
    snapshot: &build::Snapshot,
    task_id: Option<Uuid>,
    project_id: Uuid,
    requested: &[Uuid],
) -> Result<Vec<Uuid>, ServiceError> {
    let mut seen = HashSet::new();
    for depends_on_id in requested {
        if Some(*depends_on_id) == task_id {
            return Err(ServiceError::validation(
                "dependsOnTaskIds",
                "任务不能依赖自己",
            ));
        }
        if !seen.insert(*depends_on_id) {
            return Err(ServiceError::validation(
                "dependsOnTaskIds",
                "依赖任务不能重复",
            ));
        }
        let dependency = snapshot
            .tasks
            .iter()
            .find(|task| task.id == *depends_on_id)
            .ok_or_else(|| ServiceError::validation("dependsOnTaskIds", "依赖任务不存在"))?;
        if dependency.project_id != project_id {
            return Err(ServiceError::validation(
                "dependsOnTaskIds",
                "任务只能依赖同一项目中的任务",
            ));
        }
    }

    let Some(task_id) = task_id else {
        return Ok(requested.to_vec());
    };

    let mut adjacency: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for dependency in &snapshot.dependencies {
        if dependency.task_id == task_id {
            continue;
        }
        adjacency
            .entry(dependency.task_id)
            .or_default()
            .push(dependency.depends_on_task_id);
    }
    adjacency.insert(task_id, requested.to_vec());

    let mut status: HashMap<Uuid, u8> = HashMap::new();
    for start in snapshot
        .tasks
        .iter()
        .map(|task| task.id)
        .chain(std::iter::once(task_id))
    {
        if contains_cycle(start, &adjacency, &mut status) {
            return Err(ServiceError::validation(
                "dependsOnTaskIds",
                "任务依赖不能形成循环",
            ));
        }
    }

    Ok(requested.to_vec())
}

fn contains_cycle(
    node: Uuid,
    adjacency: &HashMap<Uuid, Vec<Uuid>>,
    status: &mut HashMap<Uuid, u8>,
) -> bool {
    match status.get(&node).copied() {
        Some(1) => return true,
        Some(2) => return false,
        _ => {}
    }
    status.insert(node, 1);
    if let Some(next) = adjacency.get(&node) {
        for dependency in next {
            if contains_cycle(*dependency, adjacency, status) {
                return true;
            }
        }
    }
    status.insert(node, 2);
    false
}

pub(super) async fn require_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<repo::ProjectRow, ServiceError> {
    repo::find_project(pool, user_id, project_id)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub(super) async fn require_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
) -> Result<repo::GoalRow, ServiceError> {
    repo::find_goal(pool, user_id, goal_id)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub(super) fn validate_project_name(raw: Option<&str>) -> Result<String, ServiceError> {
    v::required_text(raw, "name", "项目名称", 120)
}

pub(super) fn validate_project_description(raw: Option<&str>) -> Result<String, ServiceError> {
    v::optional_text(raw, "description", "项目描述", 5000)
}

pub(super) fn validate_project_outcome(raw: Option<&str>) -> Result<String, ServiceError> {
    v::optional_text(raw, "outcome", "目标成果", 1000)
}

pub(super) fn validate_project_current_level(raw: Option<&str>) -> Result<String, ServiceError> {
    v::optional_text(raw, "currentLevel", "当前独立水平", 1000)
}

pub(super) fn validate_weekly_minutes(raw: Option<i32>) -> Result<Option<i32>, ServiceError> {
    match raw {
        None => Ok(None),
        Some(value) if (1..=10080).contains(&value) => Ok(Some(value)),
        Some(_) => Err(ServiceError::validation(
            "weeklyMinutes",
            "每周可用时间必须在 1 到 10080 分钟之间",
        )),
    }
}

/// Build a public task by id, enriching it with dependencies, focus minutes and
/// inherited priority. Returns `None` when the task does not exist for this user.
pub async fn fetch_task(
    pool: &PgPool,
    user_id: Uuid,
    task_id: Uuid,
) -> Result<Option<Task>, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    Ok(build::build_task(&snapshot, task_id))
}

pub async fn list_goal_overviews(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<GoalOverview>, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    Ok(build::build_goal_overviews(&snapshot))
}

pub async fn fetch_project_ref(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<ProjectRef>, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    Ok(build::build_project_ref(&snapshot, project_id))
}

/// Reject writes to an archived project. Missing projects return `NotFound`.
pub async fn ensure_project_writable(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<(), ServiceError> {
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM projects WHERE id = $1 AND user_id = $2")
            .bind(project_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    match status.as_deref() {
        None => Err(ServiceError::NotFound),
        Some("archived") => Err(ServiceError::conflict(
            "project_archived",
            "项目已归档，内容为只读；请先取消归档",
        )),
        Some(_) => Ok(()),
    }
}

pub async fn complete_task_in_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    task_id: Uuid,
    completed_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    repo::complete_task_in_tx(connection, user_id, task_id, completed_at).await
}

pub async fn set_task_resume_point_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    task_id: Uuid,
    resume_point: &str,
    updated_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    repo::set_task_resume_point_tx(connection, user_id, task_id, resume_point, updated_at).await
}
