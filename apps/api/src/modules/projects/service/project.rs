use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::error::ServiceError;
use crate::shared::id::new_id;

use super::super::model::{CreateProjectRequest, Project, ProjectDetail, UpdateProjectRequest};
use super::super::repo;
use super::super::validation as v;
use super::build;
use super::{
    validate_project_current_level, validate_project_description, validate_project_name,
    validate_project_outcome, validate_project_parent, validate_weekly_minutes,
};

fn validate_project_status(raw: &str) -> Result<&'static str, ServiceError> {
    v::validate_enum(
        raw,
        "status",
        &v::PROJECT_STATUSES,
        "项目状态必须为 active、paused、completed 或 archived",
    )
}

fn validate_project_type(raw: &str) -> Result<&'static str, ServiceError> {
    v::validate_enum(
        raw,
        "projectType",
        &v::PROJECT_TYPES,
        "项目类型必须为 exam、skill、short_term 或 other",
    )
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
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let projects = build::build_projects(&snapshot);
    Ok(projects
        .into_iter()
        .filter(|project| status.is_none_or(|status| project.status == status))
        .collect())
}

pub async fn create_project(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateProjectRequest,
) -> Result<Project, ServiceError> {
    let name = validate_project_name(request.name.as_deref())?;
    let description = validate_project_description(request.description.as_deref())?;
    let outcome = validate_project_outcome(request.outcome.as_deref())?;
    let current_level = validate_project_current_level(request.current_level.as_deref())?;
    let weekly_minutes = validate_weekly_minutes(request.weekly_minutes)?;
    let project_type = validate_project_type(request.project_type.as_deref().unwrap_or("other"))?;
    let start_date = v::parse_optional_date(request.start_date.as_deref(), "startDate")?;
    let due_date = v::parse_optional_date(request.due_date.as_deref(), "dueDate")?;
    v::validate_date_range(start_date, due_date)?;
    let priority = v::validate_priority(request.priority, "priority")?;
    let weight = v::validate_weight(request.weight.unwrap_or(1.0), "weight")?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    validate_project_parent(&snapshot, None, request.parent_project_id)?;

    let now = chrono::Utc::now();
    let id = new_id();
    repo::insert_project(
        pool,
        user_id,
        id,
        &name,
        &description,
        &outcome,
        &current_level,
        weekly_minutes,
        project_type,
        request.parent_project_id,
        start_date,
        due_date,
        priority,
        request.is_required.unwrap_or(true),
        weight,
        None,
        None,
        now,
    )
    .await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_projects(&snapshot)
        .into_iter()
        .find(|project| project.id == id)
        .ok_or_else(|| ServiceError::internal("project was not persisted"))
}

pub async fn get_project_detail(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<ProjectDetail, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_project_detail(&snapshot, project_id).ok_or(ServiceError::NotFound)
}

pub async fn update_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: UpdateProjectRequest,
) -> Result<Project, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let current = snapshot
        .projects
        .iter()
        .find(|project| project.id == project_id)
        .ok_or(ServiceError::NotFound)?;

    let name = match request.name.as_deref() {
        Some(raw) => validate_project_name(Some(raw))?,
        None => current.name.clone(),
    };
    let description = match request.description.as_deref() {
        Some(raw) => validate_project_description(Some(raw))?,
        None => current.description.clone(),
    };
    let outcome = match request.outcome.as_deref() {
        Some(raw) => validate_project_outcome(Some(raw))?,
        None => current.outcome.clone(),
    };
    let current_level = match request.current_level.as_deref() {
        Some(raw) => validate_project_current_level(Some(raw))?,
        None => current.current_level.clone(),
    };
    let weekly_minutes = match request.weekly_minutes {
        Some(value) => validate_weekly_minutes(value)?,
        None => current.weekly_minutes,
    };
    let status = match request.status.as_deref() {
        Some(raw) => validate_project_status(raw)?.to_owned(),
        None => current.status.clone(),
    };
    let ai_excluded = request.ai_excluded.unwrap_or(current.ai_excluded);
    let project_type = match request.project_type.as_deref() {
        Some(raw) => validate_project_type(raw)?.to_owned(),
        None => current.project_type.clone(),
    };
    let parent_project_id = match request.parent_project_id {
        Some(parent) => parent,
        None => current.parent_project_id,
    };
    validate_project_parent(&snapshot, Some(project_id), parent_project_id)?;

    let start_date = match v::parse_optional_date_update(request.start_date, "startDate")? {
        Some(date) => date,
        None => current.start_date,
    };
    let due_date = match v::parse_optional_date_update(request.due_date, "dueDate")? {
        Some(date) => date,
        None => current.due_date,
    };
    v::validate_date_range(start_date, due_date)?;
    let priority = match v::parse_optional_priority_update(request.priority, "priority")? {
        Some(priority) => priority,
        None => current.priority,
    };
    let is_required = request.is_required.unwrap_or(current.is_required);
    let weight = match request.weight {
        Some(value) => v::validate_weight(value, "weight")?,
        None => current.weight,
    };

    repo::update_project(
        pool,
        user_id,
        project_id,
        &name,
        &description,
        &outcome,
        &current_level,
        weekly_minutes,
        &status,
        ai_excluded,
        &project_type,
        parent_project_id,
        start_date,
        due_date,
        priority,
        is_required,
        weight,
        chrono::Utc::now(),
    )
    .await?
    .ok_or(ServiceError::NotFound)?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_projects(&snapshot)
        .into_iter()
        .find(|project| project.id == project_id)
        .ok_or(ServiceError::NotFound)
}
