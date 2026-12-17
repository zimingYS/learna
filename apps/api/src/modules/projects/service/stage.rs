use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::error::ServiceError;
use crate::shared::id::new_id;

use super::super::model::{CreateStageRequest, Stage, UpdateStageRequest};
use super::super::repo;
use super::super::validation as v;
use super::build;
use super::require_project;

pub async fn create_stage(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: CreateStageRequest,
) -> Result<Stage, ServiceError> {
    require_project(pool, user_id, project_id).await?;

    let name = v::required_text(request.name.as_deref(), "name", "阶段名称", 120)?;
    let description = v::optional_text(
        request.description.as_deref(),
        "description",
        "阶段描述",
        2000,
    )?;
    let start_date = v::parse_optional_date(request.start_date.as_deref(), "startDate")?;
    let due_date = v::parse_optional_date(request.due_date.as_deref(), "dueDate")?;
    v::validate_date_range(start_date, due_date)?;
    let priority = v::validate_priority(request.priority, "priority")?;
    let weight = v::validate_weight(request.weight.unwrap_or(1.0), "weight")?;
    let position = match request.position {
        Some(position) if position < 0 => {
            return Err(ServiceError::validation("position", "阶段位置不能小于 0"));
        }
        Some(position) => position,
        None => repo::max_stage_position(pool, user_id, project_id).await?,
    };

    let id = new_id();
    repo::insert_stage(
        pool,
        user_id,
        id,
        project_id,
        &name,
        &description,
        position,
        start_date,
        due_date,
        priority,
        request.is_required.unwrap_or(true),
        weight,
        chrono::Utc::now(),
    )
    .await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_stage(&snapshot, id)
        .ok_or_else(|| ServiceError::internal("stage was not persisted"))
}

pub async fn update_stage(
    pool: &PgPool,
    user_id: Uuid,
    stage_id: Uuid,
    request: UpdateStageRequest,
) -> Result<Stage, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let current = snapshot
        .stages
        .iter()
        .find(|stage| stage.id == stage_id)
        .ok_or(ServiceError::NotFound)?;

    let name = match request.name.as_deref() {
        Some(raw) => v::required_text(Some(raw), "name", "阶段名称", 120)?,
        None => current.name.clone(),
    };
    let description = match request.description.as_deref() {
        Some(raw) => v::optional_text(Some(raw), "description", "阶段描述", 2000)?,
        None => current.description.clone(),
    };
    let position = match request.position {
        Some(position) if position < 0 => {
            return Err(ServiceError::validation("position", "阶段位置不能小于 0"));
        }
        Some(position) => position,
        None => current.position,
    };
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

    repo::update_stage(
        pool,
        user_id,
        stage_id,
        &name,
        &description,
        position,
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
    build::build_stage(&snapshot, stage_id).ok_or(ServiceError::NotFound)
}
