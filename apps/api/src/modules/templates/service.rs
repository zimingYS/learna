use std::collections::HashMap;

use chrono::{Duration, NaiveDate, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects::{
    self, ProjectDetail, insert_checklist_item_tx, insert_dependency_tx, insert_goal_tx,
    insert_project_tx, insert_stage_tx, insert_task_tx,
};
use crate::shared::clock::learning_date_in_timezone;
use crate::shared::error::ServiceError;
use crate::shared::id::new_id;
use crate::shared::parse::parse_learning_date;

use super::model::{
    CreateProjectFromTemplateRequest, CreateTemplateRequest, TemplateDetail, TemplateList,
    TemplateSnapshot, TemplateSummary, TemplateVersionSummary, UpdateTemplateRequest,
};
use super::repo::{self, TemplateRow, TemplateVersionRow};
use super::validation::{extract_snapshot, validate_snapshot};

pub async fn list_templates(pool: &PgPool, user_id: Uuid) -> Result<TemplateList, ServiceError> {
    let rows = repo::list_visible(pool, user_id).await?;
    Ok(TemplateList {
        items: rows.iter().map(summary_from_row).collect(),
    })
}

pub async fn get_template(
    pool: &PgPool,
    user_id: Uuid,
    template_id: Uuid,
) -> Result<TemplateDetail, ServiceError> {
    let row = repo::find_visible(pool, user_id, template_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let versions = repo::list_versions(pool, template_id).await?;
    build_detail(row, versions)
}

pub async fn create_template(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    request: CreateTemplateRequest,
) -> Result<TemplateDetail, ServiceError> {
    let name = validate_template_name(request.name.as_deref())?;
    let description = validate_template_description(request.description.as_deref())?;

    let snapshot = match (request.source_project_id, request.snapshot) {
        (Some(_), Some(_)) => {
            return Err(ServiceError::validation(
                "snapshot",
                "sourceProjectId 与 snapshot 只能提供一个",
            ));
        }
        (Some(project_id), None) => {
            let detail = projects::get_project_detail(pool, user_id, project_id).await?;
            let today = learning_date_in_timezone(timezone, Utc::now())
                .map_err(|error| ServiceError::internal(format!("invalid timezone: {error}")))?;
            let snapshot = extract_snapshot(&detail, today);
            validate_snapshot(&snapshot)?;
            snapshot
        }
        (None, Some(snapshot)) => {
            validate_snapshot(&snapshot)?;
            snapshot
        }
        (None, None) => {
            return Err(ServiceError::validation(
                "snapshot",
                "需要提供 snapshot 或 sourceProjectId",
            ));
        }
    };

    let project_type = match request.project_type.as_deref() {
        Some(raw) => validate_project_type(raw)?,
        None => {
            if let Some(project_id) = request.source_project_id {
                let detail = projects::get_project_detail(pool, user_id, project_id).await?;
                validate_project_type(&detail.project.project_type)?
            } else {
                return Err(ServiceError::validation(
                    "projectType",
                    "项目类型必须为 exam、skill、short_term 或 other",
                ));
            }
        }
    };

    let snapshot_value = serde_json::to_value(&snapshot)
        .map_err(|error| ServiceError::internal(error.to_string()))?;
    let now = Utc::now();
    let template_id = new_id();
    repo::insert(
        pool,
        user_id,
        template_id,
        &name,
        &description,
        project_type,
        &snapshot_value,
        now,
    )
    .await?;
    get_template(pool, user_id, template_id).await
}

pub async fn update_template(
    pool: &PgPool,
    user_id: Uuid,
    template_id: Uuid,
    request: UpdateTemplateRequest,
) -> Result<TemplateDetail, ServiceError> {
    let current = repo::find_visible(pool, user_id, template_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if current.is_builtin {
        return Err(ServiceError::forbidden("内置模板不可修改"));
    }
    let name = match request.name.as_deref() {
        Some(raw) => validate_template_name(Some(raw))?,
        None => current.name.clone(),
    };
    let description = match request.description.as_deref() {
        Some(raw) => validate_template_description(Some(raw))?,
        None => current.description.clone(),
    };
    let project_type = match request.project_type.as_deref() {
        Some(raw) => validate_project_type(raw)?,
        None => validate_project_type(&current.project_type)?,
    };
    let snapshot = match request.snapshot {
        Some(snapshot) => snapshot,
        None => snapshot_from_value(&current.snapshot)?,
    };
    validate_snapshot(&snapshot)?;
    let snapshot_value = serde_json::to_value(&snapshot)
        .map_err(|error| ServiceError::internal(error.to_string()))?;
    let next_version = current
        .current_version
        .checked_add(1)
        .ok_or_else(|| ServiceError::internal("template version overflow"))?;
    let updated = repo::update(
        pool,
        user_id,
        template_id,
        &name,
        &description,
        project_type,
        &snapshot_value,
        next_version,
        Utc::now(),
    )
    .await?
    .ok_or(ServiceError::NotFound)?;
    let versions = repo::list_versions(pool, template_id).await?;
    build_detail(updated, versions)
}

pub async fn delete_template(
    pool: &PgPool,
    user_id: Uuid,
    template_id: Uuid,
) -> Result<(), ServiceError> {
    let current = repo::find_visible(pool, user_id, template_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if current.is_builtin {
        return Err(ServiceError::forbidden("内置模板不可删除"));
    }
    let deleted = repo::soft_delete(pool, user_id, template_id, Utc::now()).await?;
    if deleted {
        Ok(())
    } else {
        Err(ServiceError::NotFound)
    }
}

pub async fn create_project_from_template(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    request: CreateProjectFromTemplateRequest,
) -> Result<ProjectDetail, ServiceError> {
    let template_id = request
        .template_id
        .ok_or_else(|| ServiceError::validation("templateId", "模板 ID 不能为空"))?;
    let template = repo::find_visible(pool, user_id, template_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let version_number = request.template_version.unwrap_or(template.current_version);
    if version_number < 1 {
        return Err(ServiceError::validation(
            "templateVersion",
            "模板版本必须大于等于 1",
        ));
    }
    let version = repo::find_version(pool, template_id, version_number)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let snapshot = snapshot_from_value(&version.snapshot)?;
    validate_snapshot(&snapshot)?;

    let name = validate_template_name(request.name.as_deref())?;
    let project_type = validate_project_type(
        request
            .project_type
            .as_deref()
            .ok_or_else(|| ServiceError::validation("projectType", "项目类型不能为空"))?,
    )?;
    let description = validate_project_description(request.description.as_deref())?;
    let start_date = parse_optional_date(request.start_date.as_deref(), "startDate")?;
    let due_date = parse_optional_date(request.due_date.as_deref(), "dueDate")?;
    if let (Some(start), Some(due)) = (start_date, due_date)
        && due < start
    {
        return Err(ServiceError::validation(
            "dueDate",
            "截止日期不能早于开始日期",
        ));
    }
    let now = Utc::now();
    let today = learning_date_in_timezone(timezone, now)
        .map_err(|error| ServiceError::internal(format!("invalid timezone: {error}")))?;
    let base = start_date.unwrap_or(today);
    let project_id = new_id();

    let mut tx = pool.begin().await?;
    insert_project_tx(
        &mut tx,
        user_id,
        project_id,
        &name,
        &description,
        project_type,
        None,
        start_date,
        due_date,
        None,
        true,
        1.0,
        Some(template_id),
        Some(version.version),
        now,
    )
    .await?;

    let mut stage_ids: HashMap<&str, Uuid> = HashMap::new();
    for (index, stage) in snapshot.stages.iter().enumerate() {
        let stage_id = new_id();
        let start = offset_date(base, stage.start_offset_days)?;
        let due = offset_date(base, stage.due_offset_days)?;
        insert_stage_tx(
            &mut tx,
            user_id,
            stage_id,
            project_id,
            &stage.name,
            &stage.description,
            stage.position.unwrap_or(index as i32),
            start,
            due,
            stage.priority,
            stage.is_required,
            stage.weight,
            now,
        )
        .await?;
        stage_ids.insert(stage.reference.as_str(), stage_id);
    }

    let mut goal_ids: HashMap<&str, Uuid> = HashMap::new();
    let mut pending: Vec<_> = snapshot.goals.iter().collect();
    while !pending.is_empty() {
        let mut remaining = Vec::new();
        let mut progressed = false;
        for goal in pending {
            if let Some(parent) = goal.parent_ref.as_deref()
                && !goal_ids.contains_key(parent)
            {
                remaining.push(goal);
                continue;
            }
            let goal_id = new_id();
            insert_goal_tx(
                &mut tx,
                user_id,
                goal_id,
                project_id,
                goal.stage_ref
                    .as_deref()
                    .and_then(|reference| stage_ids.get(reference).copied()),
                goal.parent_ref
                    .as_deref()
                    .and_then(|reference| goal_ids.get(reference).copied()),
                &goal.title,
                &goal.description,
                goal.criterion_type.trim(),
                goal.priority,
                goal.is_required,
                goal.weight,
                offset_date(base, goal.due_offset_days)?,
                if goal.criterion_type.trim() == "quantity" {
                    goal.target_value
                } else {
                    None
                },
                None,
                if goal.criterion_type.trim() == "quantity" {
                    goal.unit.as_deref()
                } else {
                    None
                },
                now,
            )
            .await?;
            for (position, item) in goal.checklist_items.iter().enumerate() {
                insert_checklist_item_tx(
                    &mut tx,
                    user_id,
                    new_id(),
                    goal_id,
                    &item.title,
                    item.is_required,
                    item.weight,
                    position as i32,
                    now,
                )
                .await?;
            }
            goal_ids.insert(goal.reference.as_str(), goal_id);
            progressed = true;
        }
        if !progressed {
            return Err(ServiceError::validation(
                "snapshot.goals",
                "目标父子关系存在循环",
            ));
        }
        pending = remaining;
    }

    let mut task_ids: HashMap<&str, Uuid> = HashMap::new();
    for task in &snapshot.tasks {
        let task_id = new_id();
        insert_task_tx(
            &mut tx,
            user_id,
            task_id,
            project_id,
            task.goal_ref
                .as_deref()
                .and_then(|reference| goal_ids.get(reference).copied()),
            &task.title,
            &task.notes,
            task.priority,
            task.estimated_minutes,
            task.buffer_minutes,
            task.is_required,
            task.weight,
            now,
        )
        .await?;
        task_ids.insert(task.reference.as_str(), task_id);
    }
    for task in &snapshot.tasks {
        let task_id = task_ids[task.reference.as_str()];
        for dependency in &task.depends_on_refs {
            if let Some(depends_on) = task_ids.get(dependency.as_str()) {
                insert_dependency_tx(&mut tx, task_id, *depends_on).await?;
            }
        }
    }
    tx.commit().await?;
    projects::get_project_detail(pool, user_id, project_id).await
}

fn summary_from_row(row: &TemplateRow) -> TemplateSummary {
    TemplateSummary {
        id: row.id,
        name: row.name.clone(),
        description: row.description.clone(),
        project_type: row.project_type.clone(),
        is_builtin: row.is_builtin,
        current_version: row.current_version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn build_detail(
    row: TemplateRow,
    versions: Vec<TemplateVersionRow>,
) -> Result<TemplateDetail, ServiceError> {
    let snapshot = snapshot_from_value(&row.snapshot)?;
    let versions = versions
        .into_iter()
        .map(|version| TemplateVersionSummary {
            version: version.version,
            created_at: version.created_at,
        })
        .collect();
    Ok(TemplateDetail {
        summary: summary_from_row(&row),
        snapshot,
        versions,
    })
}

fn snapshot_from_value(value: &Value) -> Result<TemplateSnapshot, ServiceError> {
    serde_json::from_value(value.clone())
        .map_err(|error| ServiceError::internal(format!("template snapshot is invalid: {error}")))
}

fn validate_template_name(raw: Option<&str>) -> Result<String, ServiceError> {
    let value = raw.unwrap_or("").trim();
    if value.is_empty() {
        return Err(ServiceError::validation("name", "名称不能为空"));
    }
    if value.chars().count() > 120 {
        return Err(ServiceError::validation("name", "名称不能超过 120 个字符"));
    }
    Ok(value.to_owned())
}

fn validate_template_description(raw: Option<&str>) -> Result<String, ServiceError> {
    let value = raw.unwrap_or("").trim();
    if value.chars().count() > 2000 {
        return Err(ServiceError::validation(
            "description",
            "说明不能超过 2000 个字符",
        ));
    }
    Ok(value.to_owned())
}

fn validate_project_description(raw: Option<&str>) -> Result<String, ServiceError> {
    let value = raw.unwrap_or("").trim();
    if value.chars().count() > 5000 {
        return Err(ServiceError::validation(
            "description",
            "说明不能超过 5000 个字符",
        ));
    }
    Ok(value.to_owned())
}

fn validate_project_type(raw: &str) -> Result<&'static str, ServiceError> {
    match raw.trim() {
        "exam" => Ok("exam"),
        "skill" => Ok("skill"),
        "short_term" => Ok("short_term"),
        "other" => Ok("other"),
        _ => Err(ServiceError::validation(
            "projectType",
            "项目类型必须为 exam、skill、short_term 或 other",
        )),
    }
}

fn parse_optional_date(raw: Option<&str>, field: &str) -> Result<Option<NaiveDate>, ServiceError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => parse_learning_date(value, field).map(Some),
        None => Ok(None),
    }
}

fn offset_date(base: NaiveDate, offset: Option<i32>) -> Result<Option<NaiveDate>, ServiceError> {
    match offset {
        Some(days) => base
            .checked_add_signed(Duration::days(i64::from(days)))
            .map(Some)
            .ok_or_else(|| ServiceError::validation("snapshot", "模板日期偏移超出可表示范围")),
        None => Ok(None),
    }
}
