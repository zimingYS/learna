use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::error::ServiceError;
use crate::shared::id::new_id;

use super::super::model::{
    CreateChecklistItemRequest, CreateCheckpointRequest, CreateExamAttemptRequest,
    CreateGoalRequest, Goal, GoalCompletionResult, UpdateChecklistItemRequest,
    UpdateCheckpointRequest, UpdateGoalRequest,
};
use super::super::repo;
use super::super::validation as v;
use super::build;
use super::{require_goal, validate_goal_position};

fn completed_goal_error() -> ServiceError {
    ServiceError::conflict("goal_completed", "已完成的目标请先重开后再修改")
}

async fn ensure_goal_editable(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
) -> Result<repo::GoalRow, ServiceError> {
    let goal = require_goal(pool, user_id, goal_id).await?;
    if goal.completed_at.is_some() {
        return Err(completed_goal_error());
    }
    Ok(goal)
}

type QuantityShape = (Option<f64>, Option<f64>, Option<String>);

fn normalize_goal_shape(
    criterion_type: &str,
    target_value: Option<f64>,
    current_value: Option<f64>,
    unit: Option<String>,
) -> Result<QuantityShape, ServiceError> {
    if criterion_type != "quantity" {
        if target_value.is_some() || current_value.is_some() || unit.is_some() {
            return Err(ServiceError::validation(
                "targetValue",
                "只有数量目标可以设置目标值、当前值和单位",
            ));
        }
        return Ok((None, None, None));
    }

    let target_value = target_value
        .ok_or_else(|| ServiceError::validation("targetValue", "数量目标需要提供目标值"))?;
    if !target_value.is_finite() || target_value <= 0.0 {
        return Err(ServiceError::validation("targetValue", "目标值必须大于 0"));
    }
    if let Some(current_value) = current_value
        && (!current_value.is_finite() || current_value < 0.0)
    {
        return Err(ServiceError::validation(
            "currentValue",
            "当前值必须为不小于 0 的数字",
        ));
    }
    Ok((Some(target_value), current_value, unit))
}

fn validation_for_item(
    request: &super::super::model::ChecklistItemInput,
) -> Result<(String, bool, f64), ServiceError> {
    let title = v::required_text(request.title.as_deref(), "title", "清单项标题", 200)?;
    let is_required = request.is_required.unwrap_or(true);
    let weight = v::validate_weight(request.weight.unwrap_or(1.0), "weight")?;
    Ok((title, is_required, weight))
}

pub async fn create_goal(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: CreateGoalRequest,
) -> Result<Goal, ServiceError> {
    let CreateGoalRequest {
        title,
        description,
        criterion_type,
        parent_goal_id,
        stage_id,
        priority,
        due_date,
        target_value,
        current_value,
        unit,
        is_required,
        weight,
        checklist_items,
    } = request;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    if !snapshot
        .projects
        .iter()
        .any(|project| project.id == project_id)
    {
        return Err(ServiceError::NotFound);
    }

    let title = v::required_text(title.as_deref(), "title", "目标标题", 200)?;
    let description = v::optional_text(description.as_deref(), "description", "目标描述", 2000)?;
    let criterion_type = v::validate_enum(
        criterion_type.as_deref().unwrap_or(""),
        "criterionType",
        &v::CRITERION_TYPES,
        "目标标准类型必须为 checklist、quantity、exam、artifact、mastery 或 ai_judgment",
    )?
    .to_owned();
    let priority = v::validate_priority(priority, "priority")?;
    let due_date = v::parse_optional_date(due_date.as_deref(), "dueDate")?;
    let weight = v::validate_weight(weight.unwrap_or(1.0), "weight")?;
    validate_goal_position(&snapshot, None, project_id, parent_goal_id, stage_id)?;

    let unit_text = v::optional_text(unit.as_deref(), "unit", "目标单位", 20)?;
    let unit = if unit_text.is_empty() {
        None
    } else {
        Some(unit_text)
    };
    let (target_value, current_value, unit) =
        normalize_goal_shape(&criterion_type, target_value, current_value, unit)?;

    let checklist_items = checklist_items.unwrap_or_default();
    if criterion_type != "checklist" && criterion_type != "artifact" && !checklist_items.is_empty()
    {
        return Err(ServiceError::validation(
            "checklistItems",
            "只有清单或产出物目标可以添加清单项",
        ));
    }
    let mut normalized_items = Vec::with_capacity(checklist_items.len());
    for item in &checklist_items {
        normalized_items.push(validation_for_item(item)?);
    }

    let id = new_id();
    let now = chrono::Utc::now();
    repo::insert_goal(
        pool,
        user_id,
        id,
        project_id,
        stage_id,
        parent_goal_id,
        &title,
        &description,
        &criterion_type,
        priority,
        is_required.unwrap_or(true),
        weight,
        due_date,
        target_value,
        current_value,
        unit.as_deref(),
        now,
    )
    .await?;

    for (item_title, item_required, item_weight) in normalized_items {
        let position = repo::next_checklist_position(pool, user_id, id).await?;
        repo::insert_checklist_item(
            pool,
            user_id,
            new_id(),
            id,
            &item_title,
            item_required,
            item_weight,
            position,
            now,
        )
        .await?;
    }

    repo::insert_goal_event(
        pool,
        user_id,
        id,
        "created",
        &json!({
            "criterionType": criterion_type,
            "priority": priority,
            "weight": weight,
        }),
        now,
    )
    .await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, id).ok_or_else(|| ServiceError::internal("goal was not persisted"))
}

pub async fn update_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    request: UpdateGoalRequest,
) -> Result<Goal, ServiceError> {
    let UpdateGoalRequest {
        title,
        description,
        criterion_type,
        parent_goal_id,
        stage_id,
        priority,
        due_date,
        target_value,
        current_value,
        unit,
        is_required,
        weight,
    } = request;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let current = snapshot
        .goals
        .iter()
        .find(|goal| goal.id == goal_id)
        .ok_or(ServiceError::NotFound)?;
    if current.completed_at.is_some() {
        return Err(completed_goal_error());
    }

    let title = match title.as_deref() {
        Some(raw) => v::required_text(Some(raw), "title", "目标标题", 200)?,
        None => current.title.clone(),
    };
    let description = match description.as_deref() {
        Some(raw) => v::optional_text(Some(raw), "description", "目标描述", 2000)?,
        None => current.description.clone(),
    };
    let criterion_type = match criterion_type.as_deref() {
        Some(raw) => v::validate_enum(
            raw,
            "criterionType",
            &v::CRITERION_TYPES,
            "目标标准类型必须为 checklist、quantity、exam、artifact、mastery 或 ai_judgment",
        )?
        .to_owned(),
        None => current.criterion_type.clone(),
    };
    let parent_goal_id = match parent_goal_id {
        Some(parent) => parent,
        None => current.parent_goal_id,
    };
    let stage_id = match stage_id {
        Some(stage) => stage,
        None => current.stage_id,
    };
    validate_goal_position(
        &snapshot,
        Some(goal_id),
        current.project_id,
        parent_goal_id,
        stage_id,
    )?;

    let priority = match v::parse_optional_priority_update(priority, "priority")? {
        Some(priority) => priority,
        None => current.priority,
    };
    let due_date = match v::parse_optional_date_update(due_date, "dueDate")? {
        Some(date) => date,
        None => current.due_date,
    };
    let weight = match weight {
        Some(value) => v::validate_weight(value, "weight")?,
        None => current.weight,
    };
    let is_required = is_required.unwrap_or(current.is_required);
    let unit = v::parse_optional_text_update(unit, "unit", "目标单位", 20)?;

    let (target_value, current_value, unit) = if criterion_type == "quantity" {
        let target = match target_value {
            Some(value) => value,
            None => current.target_value,
        };
        let current_value = match current_value {
            Some(value) => value,
            None => current.current_value,
        };
        let unit = match unit {
            Some(value) => value,
            None => current.unit.clone(),
        };
        normalize_goal_shape(&criterion_type, target, current_value, unit)?
    } else {
        let explicit_target = target_value.as_ref().is_some_and(|value| value.is_some());
        let explicit_current = current_value.as_ref().is_some_and(|value| value.is_some());
        let explicit_unit = unit.as_ref().is_some_and(|value| value.is_some());
        if explicit_target || explicit_current || explicit_unit {
            return Err(ServiceError::validation(
                "targetValue",
                "只有数量目标可以设置目标值、当前值和单位",
            ));
        }
        (None, None, None)
    };

    let now = chrono::Utc::now();
    repo::update_goal(
        pool,
        user_id,
        goal_id,
        current.project_id,
        stage_id,
        parent_goal_id,
        &title,
        &description,
        &criterion_type,
        priority,
        is_required,
        weight,
        due_date,
        target_value,
        current_value,
        unit.as_deref(),
        now,
    )
    .await?
    .ok_or(ServiceError::NotFound)?;

    if criterion_type != current.criterion_type {
        repo::insert_goal_event(
            pool,
            user_id,
            goal_id,
            "criterion_updated",
            &json!({
                "criterionTypeBefore": current.criterion_type,
                "criterionTypeAfter": criterion_type,
            }),
            now,
        )
        .await?;
    }
    if (weight - current.weight).abs() > f64::EPSILON {
        repo::insert_goal_event(
            pool,
            user_id,
            goal_id,
            "weight_updated",
            &json!({
                "weightBefore": current.weight,
                "weightAfter": weight,
            }),
            now,
        )
        .await?;
    }

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)
}

pub async fn complete_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
) -> Result<GoalCompletionResult, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let current = snapshot
        .goals
        .iter()
        .find(|goal| goal.id == goal_id)
        .ok_or(ServiceError::NotFound)?;
    if current.completed_at.is_some() {
        return Err(ServiceError::conflict(
            "goal_already_completed",
            "目标已经完成",
        ));
    }
    let goal = build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)?;
    // Mastery and AI-judged goals have no machine-verifiable completion rule:
    // only the user can confirm them. AI estimates are advisory and never
    // satisfy this check.
    if current.criterion_type != "mastery"
        && current.criterion_type != "ai_judgment"
        && !goal.progress.achieved
    {
        return Err(ServiceError::conflict(
            "goal_not_achieved",
            "目标尚未达到完成标准",
        ));
    }

    let completion_snapshot = serde_json::to_value(&goal)
        .map_err(|error| ServiceError::internal(format!("failed to snapshot goal: {error}")))?;
    let now = chrono::Utc::now();
    repo::complete_goal(pool, user_id, goal_id, now, &completion_snapshot)
        .await?
        .ok_or_else(|| ServiceError::conflict("goal_already_completed", "目标已经完成"))?;
    repo::insert_goal_event(
        pool,
        user_id,
        goal_id,
        "completed",
        &json!({ "progress": goal.progress }),
        now,
    )
    .await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let goal = build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)?;
    Ok(GoalCompletionResult { goal })
}

pub async fn reopen_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
) -> Result<GoalCompletionResult, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let current = snapshot
        .goals
        .iter()
        .find(|goal| goal.id == goal_id)
        .ok_or(ServiceError::NotFound)?;
    if current.completed_at.is_none() {
        return Err(ServiceError::conflict(
            "goal_not_completed",
            "目标尚未完成，无需重开",
        ));
    }

    let now = chrono::Utc::now();
    repo::reopen_goal(pool, user_id, goal_id, now)
        .await?
        .ok_or_else(|| ServiceError::conflict("goal_not_completed", "目标尚未完成，无需重开"))?;
    repo::insert_goal_event(pool, user_id, goal_id, "reopened", &json!({}), now).await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let goal = build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)?;
    Ok(GoalCompletionResult { goal })
}

pub async fn create_checklist_item(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    request: CreateChecklistItemRequest,
) -> Result<Goal, ServiceError> {
    let goal = ensure_goal_editable(pool, user_id, goal_id).await?;
    if goal.criterion_type != "checklist" && goal.criterion_type != "artifact" {
        return Err(ServiceError::validation(
            "goalId",
            "只有清单或产出物目标可以添加清单项",
        ));
    }
    let title = v::required_text(request.title.as_deref(), "title", "清单项标题", 200)?;
    let is_required = request.is_required.unwrap_or(true);
    let weight = v::validate_weight(request.weight.unwrap_or(1.0), "weight")?;
    let position = repo::next_checklist_position(pool, user_id, goal_id).await?;
    repo::insert_checklist_item(
        pool,
        user_id,
        new_id(),
        goal_id,
        &title,
        is_required,
        weight,
        position,
        chrono::Utc::now(),
    )
    .await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)
}

pub async fn update_checklist_item(
    pool: &PgPool,
    user_id: Uuid,
    item_id: Uuid,
    request: UpdateChecklistItemRequest,
) -> Result<Goal, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let item = snapshot
        .checklist_items
        .iter()
        .find(|item| item.id == item_id)
        .ok_or(ServiceError::NotFound)?;
    let goal = snapshot
        .goals
        .iter()
        .find(|goal| goal.id == item.goal_id)
        .ok_or(ServiceError::NotFound)?;
    if goal.completed_at.is_some() {
        return Err(completed_goal_error());
    }
    let title = match request.title.as_deref() {
        Some(raw) => v::required_text(Some(raw), "title", "清单项标题", 200)?,
        None => item.title.clone(),
    };
    let is_required = request.is_required.unwrap_or(item.is_required);
    let weight = match request.weight {
        Some(value) => v::validate_weight(value, "weight")?,
        None => item.weight,
    };
    let done = request.done.unwrap_or(item.done);
    let goal_id = item.goal_id;

    repo::update_checklist_item(
        pool,
        user_id,
        item_id,
        &title,
        is_required,
        weight,
        done,
        chrono::Utc::now(),
    )
    .await?
    .ok_or(ServiceError::NotFound)?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)
}

pub async fn delete_checklist_item(
    pool: &PgPool,
    user_id: Uuid,
    item_id: Uuid,
) -> Result<Goal, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let item = snapshot
        .checklist_items
        .iter()
        .find(|item| item.id == item_id)
        .ok_or(ServiceError::NotFound)?;
    let goal = snapshot
        .goals
        .iter()
        .find(|goal| goal.id == item.goal_id)
        .ok_or(ServiceError::NotFound)?;
    if goal.completed_at.is_some() {
        return Err(completed_goal_error());
    }
    let goal_id = item.goal_id;
    repo::delete_checklist_item(pool, user_id, item_id).await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)
}

pub async fn create_exam_attempt(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    request: CreateExamAttemptRequest,
) -> Result<Goal, ServiceError> {
    let goal = ensure_goal_editable(pool, user_id, goal_id).await?;
    if goal.criterion_type != "exam" {
        return Err(ServiceError::validation(
            "goalId",
            "只有考试标准类型的目标可以添加考试记录",
        ));
    }
    let title = v::optional_text(request.title.as_deref(), "title", "考试名称", 200)?;
    let title = if title.is_empty() {
        "考试".to_owned()
    } else {
        title
    };
    let passed = request
        .passed
        .ok_or_else(|| ServiceError::validation("passed", "考试记录必须填写是否通过"))?;
    let score_percent = request.score_percent;
    if let Some(score) = score_percent
        && (!score.is_finite() || !(0.0..=100.0).contains(&score))
    {
        return Err(ServiceError::validation(
            "scorePercent",
            "考试分数必须在 0–100 之间",
        ));
    }
    let taken_on = v::parse_optional_date(request.taken_on.as_deref(), "takenOn")?
        .ok_or_else(|| ServiceError::validation("takenOn", "考试日期不能为空"))?;

    repo::insert_exam_attempt(
        pool,
        user_id,
        new_id(),
        goal_id,
        &title,
        score_percent,
        passed,
        taken_on,
        chrono::Utc::now(),
    )
    .await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)
}

pub async fn delete_exam_attempt(
    pool: &PgPool,
    user_id: Uuid,
    attempt_id: Uuid,
) -> Result<Goal, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let attempt = snapshot
        .exam_attempts
        .iter()
        .find(|attempt| attempt.id == attempt_id)
        .ok_or(ServiceError::NotFound)?;
    let goal = snapshot
        .goals
        .iter()
        .find(|goal| goal.id == attempt.goal_id)
        .ok_or(ServiceError::NotFound)?;
    if goal.completed_at.is_some() {
        return Err(completed_goal_error());
    }
    let goal_id = attempt.goal_id;
    repo::delete_exam_attempt(pool, user_id, attempt_id).await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)
}

pub async fn create_checkpoint(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    request: CreateCheckpointRequest,
) -> Result<Goal, ServiceError> {
    let _ = ensure_goal_editable(pool, user_id, goal_id).await?;
    let title = v::required_text(request.title.as_deref(), "title", "检查点标题", 200)?;
    let due_date = v::parse_optional_date(request.due_date.as_deref(), "dueDate")?;
    let note = v::optional_text(request.note.as_deref(), "note", "检查点备注", 2000)?;
    repo::insert_checkpoint(
        pool,
        user_id,
        new_id(),
        goal_id,
        &title,
        due_date,
        &note,
        chrono::Utc::now(),
    )
    .await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)
}

pub async fn update_checkpoint(
    pool: &PgPool,
    user_id: Uuid,
    checkpoint_id: Uuid,
    request: UpdateCheckpointRequest,
) -> Result<Goal, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let checkpoint = snapshot
        .checkpoints
        .iter()
        .find(|checkpoint| checkpoint.id == checkpoint_id)
        .ok_or(ServiceError::NotFound)?;
    let goal = snapshot
        .goals
        .iter()
        .find(|goal| goal.id == checkpoint.goal_id)
        .ok_or(ServiceError::NotFound)?;
    if goal.completed_at.is_some() {
        return Err(completed_goal_error());
    }
    let title = match request.title.as_deref() {
        Some(raw) => v::required_text(Some(raw), "title", "检查点标题", 200)?,
        None => checkpoint.title.clone(),
    };
    let due_date = match v::parse_optional_date_update(request.due_date, "dueDate")? {
        Some(date) => date,
        None => checkpoint.due_date,
    };
    let note = match request.note.as_deref() {
        Some(raw) => v::optional_text(Some(raw), "note", "检查点备注", 2000)?,
        None => checkpoint.note.clone(),
    };
    let goal_id = checkpoint.goal_id;

    repo::update_checkpoint(
        pool,
        user_id,
        checkpoint_id,
        &title,
        due_date,
        &note,
        chrono::Utc::now(),
    )
    .await?
    .ok_or(ServiceError::NotFound)?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)
}

pub async fn delete_checkpoint(
    pool: &PgPool,
    user_id: Uuid,
    checkpoint_id: Uuid,
) -> Result<Goal, ServiceError> {
    let snapshot = build::Snapshot::load(pool, user_id).await?;
    let checkpoint = snapshot
        .checkpoints
        .iter()
        .find(|checkpoint| checkpoint.id == checkpoint_id)
        .ok_or(ServiceError::NotFound)?;
    let goal = snapshot
        .goals
        .iter()
        .find(|goal| goal.id == checkpoint.goal_id)
        .ok_or(ServiceError::NotFound)?;
    if goal.completed_at.is_some() {
        return Err(completed_goal_error());
    }
    let goal_id = checkpoint.goal_id;
    repo::delete_checkpoint(pool, user_id, checkpoint_id).await?;

    let snapshot = build::Snapshot::load(pool, user_id).await?;
    build::build_goal(&snapshot, goal_id).ok_or(ServiceError::NotFound)
}
