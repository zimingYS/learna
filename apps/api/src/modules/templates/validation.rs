use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;

use crate::modules::projects::ProjectDetail;
use crate::shared::error::ServiceError;

use super::model::{TemplateGoal, TemplateSnapshot, TemplateStage, TemplateTask};

const CRITERION_TYPES: [&str; 6] = [
    "checklist",
    "quantity",
    "exam",
    "artifact",
    "mastery",
    "ai_judgment",
];

const MAX_STAGES: usize = 100;
const MAX_GOALS: usize = 500;
const MAX_TASKS: usize = 1000;
const MAX_CHECKLIST_ITEMS: usize = 200;
const MAX_TASK_DEPENDENCIES: usize = 200;
const MAX_OFFSET_DAYS: i32 = 36_500;

fn required_text(
    raw: &str,
    field: String,
    label: &str,
    max_chars: usize,
) -> Result<(), ServiceError> {
    let value = raw.trim();
    if value.is_empty() {
        return Err(ServiceError::validation(field, format!("{label}不能为空")));
    }
    if value.chars().count() > max_chars {
        return Err(ServiceError::validation(
            field,
            format!("{label}不能超过 {max_chars} 个字符"),
        ));
    }
    Ok(())
}

fn optional_text(
    raw: &str,
    field: String,
    label: &str,
    max_chars: usize,
) -> Result<(), ServiceError> {
    if raw.trim().chars().count() > max_chars {
        return Err(ServiceError::validation(
            field,
            format!("{label}不能超过 {max_chars} 个字符"),
        ));
    }
    Ok(())
}

fn validate_priority(value: Option<i16>, field: String) -> Result<(), ServiceError> {
    if let Some(priority) = value
        && !(1..=5).contains(&priority)
    {
        return Err(ServiceError::validation(
            field,
            "优先级必须为 1–5 的整数（1 最高，5 最低）",
        ));
    }
    Ok(())
}

fn validate_weight(value: f64, field: String) -> Result<(), ServiceError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ServiceError::validation(field, "权重必须大于 0"));
    }
    Ok(())
}

fn validate_offset(value: Option<i32>, field: String) -> Result<(), ServiceError> {
    if let Some(days) = value
        && !(-MAX_OFFSET_DAYS..=MAX_OFFSET_DAYS).contains(&days)
    {
        return Err(ServiceError::validation(
            field,
            format!("日期偏移必须在 ±{MAX_OFFSET_DAYS} 天内"),
        ));
    }
    Ok(())
}

fn validate_reference(raw: &str, field: String) -> Result<(), ServiceError> {
    if raw.trim().is_empty() {
        return Err(ServiceError::validation(field, "引用标识不能为空"));
    }
    if raw.trim() != raw {
        return Err(ServiceError::validation(
            field,
            "引用标识不能以空白开头或结尾",
        ));
    }
    if raw.chars().count() > 80 {
        return Err(ServiceError::validation(
            field,
            "引用标识不能超过 80 个字符",
        ));
    }
    Ok(())
}

fn validate_stage(
    snapshot: &TemplateSnapshot,
    index: usize,
    signature: &mut HashSet<String>,
    references: &mut HashSet<String>,
) -> Result<(), ServiceError> {
    let stage: &TemplateStage = &snapshot.stages[index];
    let prefix = format!("snapshot.stages[{index}]");
    validate_reference(&stage.reference, format!("{prefix}.ref"))?;
    if !references.insert(stage.reference.clone()) {
        return Err(ServiceError::validation(
            format!("{prefix}.ref"),
            "阶段引用标识重复",
        ));
    }
    required_text(&stage.name, format!("{prefix}.name"), "阶段名称", 120)?;
    optional_text(
        &stage.description,
        format!("{prefix}.description"),
        "阶段说明",
        2000,
    )?;
    validate_priority(stage.priority, format!("{prefix}.priority"))?;
    validate_weight(stage.weight, format!("{prefix}.weight"))?;
    validate_offset(stage.start_offset_days, format!("{prefix}.startOffsetDays"))?;
    validate_offset(stage.due_offset_days, format!("{prefix}.dueOffsetDays"))?;
    if let (Some(start), Some(due)) = (stage.start_offset_days, stage.due_offset_days)
        && due < start
    {
        return Err(ServiceError::validation(
            format!("{prefix}.dueOffsetDays"),
            "阶段截止偏移不能早于开始偏移",
        ));
    }
    let _ = signature;
    Ok(())
}

fn validate_goals(snapshot: &TemplateSnapshot) -> Result<(), ServiceError> {
    let mut references = HashSet::new();
    let mut stage_references = HashSet::new();
    for stage in &snapshot.stages {
        stage_references.insert(stage.reference.as_str());
    }
    for (index, goal) in snapshot.goals.iter().enumerate() {
        let prefix = format!("snapshot.goals[{index}]");
        validate_reference(&goal.reference, format!("{prefix}.ref"))?;
        if !references.insert(goal.reference.as_str()) {
            return Err(ServiceError::validation(
                format!("{prefix}.ref"),
                "目标引用标识重复",
            ));
        }
    }
    let by_ref: HashMap<&str, &TemplateGoal> = snapshot
        .goals
        .iter()
        .map(|goal| (goal.reference.as_str(), goal))
        .collect();

    for (index, goal) in snapshot.goals.iter().enumerate() {
        let prefix = format!("snapshot.goals[{index}]");
        if goal.stage_ref.is_some() && goal.parent_ref.is_some() {
            return Err(ServiceError::validation(
                format!("{prefix}.parentRef"),
                "目标不能同时属于阶段和父目标",
            ));
        }
        if let Some(stage_ref) = goal.stage_ref.as_deref()
            && !stage_references.contains(stage_ref)
        {
            return Err(ServiceError::validation(
                format!("{prefix}.stageRef"),
                "目标引用了不存在的阶段",
            ));
        }
        if let Some(parent_ref) = goal.parent_ref.as_deref() {
            if parent_ref == goal.reference {
                return Err(ServiceError::validation(
                    format!("{prefix}.parentRef"),
                    "目标不能作为自己的父目标",
                ));
            }
            if !by_ref.contains_key(parent_ref) {
                return Err(ServiceError::validation(
                    format!("{prefix}.parentRef"),
                    "目标引用了不存在的父目标",
                ));
            }
        }

        required_text(&goal.title, format!("{prefix}.title"), "目标标题", 200)?;
        optional_text(
            &goal.description,
            format!("{prefix}.description"),
            "目标说明",
            2000,
        )?;
        let criterion = goal.criterion_type.trim();
        if !CRITERION_TYPES.contains(&criterion) {
            return Err(ServiceError::validation(
                format!("{prefix}.criterionType"),
                "目标标准类型必须为 checklist、quantity、exam、artifact、mastery 或 ai_judgment",
            ));
        }
        validate_priority(goal.priority, format!("{prefix}.priority"))?;
        validate_weight(goal.weight, format!("{prefix}.weight"))?;
        validate_offset(goal.due_offset_days, format!("{prefix}.dueOffsetDays"))?;

        if criterion == "quantity" {
            match goal.target_value {
                Some(value) if value.is_finite() && value > 0.0 => {}
                _ => {
                    return Err(ServiceError::validation(
                        format!("{prefix}.targetValue"),
                        "数量目标必须设置大于 0 的目标值",
                    ));
                }
            }
            if let Some(unit) = goal.unit.as_deref() {
                let unit = unit.trim();
                if unit.is_empty() {
                    return Err(ServiceError::validation(
                        format!("{prefix}.unit"),
                        "单位不能为空字符串",
                    ));
                }
                if unit.chars().count() > 20 {
                    return Err(ServiceError::validation(
                        format!("{prefix}.unit"),
                        "单位不能超过 20 个字符",
                    ));
                }
            }
        } else {
            if goal.target_value.is_some() || goal.unit.is_some() {
                return Err(ServiceError::validation(
                    format!("{prefix}.targetValue"),
                    "只有数量目标可以设置目标值和单位",
                ));
            }
        }

        if !goal.checklist_items.is_empty() {
            if criterion != "checklist" && criterion != "artifact" {
                return Err(ServiceError::validation(
                    format!("{prefix}.checklistItems"),
                    "只有清单或产出物目标可以配置清单项",
                ));
            }
            if goal.checklist_items.len() > MAX_CHECKLIST_ITEMS {
                return Err(ServiceError::validation(
                    format!("{prefix}.checklistItems"),
                    format!("单个目标的清单项不能超过 {MAX_CHECKLIST_ITEMS} 个"),
                ));
            }
            for (item_index, item) in goal.checklist_items.iter().enumerate() {
                required_text(
                    &item.title,
                    format!("{prefix}.checklistItems[{item_index}].title"),
                    "清单项标题",
                    200,
                )?;
                validate_weight(
                    item.weight,
                    format!("{prefix}.checklistItems[{item_index}].weight"),
                )?;
            }
        }
    }

    for goal in &snapshot.goals {
        let mut seen = HashSet::new();
        let mut cursor = goal.parent_ref.as_deref();
        while let Some(parent_ref) = cursor {
            if parent_ref == goal.reference {
                return Err(ServiceError::validation(
                    "snapshot.goals",
                    "目标父子关系存在循环",
                ));
            }
            if !seen.insert(parent_ref) {
                return Err(ServiceError::validation(
                    "snapshot.goals",
                    "目标父子关系存在循环",
                ));
            }
            cursor = by_ref
                .get(parent_ref)
                .and_then(|parent| parent.parent_ref.as_deref());
        }
    }
    Ok(())
}

fn validate_tasks(snapshot: &TemplateSnapshot) -> Result<(), ServiceError> {
    let goal_refs: HashSet<&str> = snapshot
        .goals
        .iter()
        .map(|goal| goal.reference.as_str())
        .collect();
    let task_refs: HashSet<&str> = snapshot
        .tasks
        .iter()
        .map(|task| task.reference.as_str())
        .collect();
    let mut references = HashSet::new();
    let mut dependencies: HashMap<&str, Vec<&str>> = HashMap::new();

    for (index, task) in snapshot.tasks.iter().enumerate() {
        let prefix = format!("snapshot.tasks[{index}]");
        validate_reference(&task.reference, format!("{prefix}.ref"))?;
        if !references.insert(task.reference.as_str()) {
            return Err(ServiceError::validation(
                format!("{prefix}.ref"),
                "任务引用标识重复",
            ));
        }
        required_text(&task.title, format!("{prefix}.title"), "任务标题", 200)?;
        optional_text(&task.notes, format!("{prefix}.notes"), "任务说明", 5000)?;
        validate_priority(task.priority, format!("{prefix}.priority"))?;
        if let Some(minutes) = task.estimated_minutes
            && minutes <= 0
        {
            return Err(ServiceError::validation(
                format!("{prefix}.estimatedMinutes"),
                "估时分钟必须大于 0",
            ));
        }
        if task.buffer_minutes < 0 {
            return Err(ServiceError::validation(
                format!("{prefix}.bufferMinutes"),
                "缓冲分钟不能小于 0",
            ));
        }
        validate_weight(task.weight, format!("{prefix}.weight"))?;
        if let Some(goal_ref) = task.goal_ref.as_deref()
            && !goal_refs.contains(goal_ref)
        {
            return Err(ServiceError::validation(
                format!("{prefix}.goalRef"),
                "任务引用了不存在的目标",
            ));
        }

        if task.depends_on_refs.len() > MAX_TASK_DEPENDENCIES {
            return Err(ServiceError::validation(
                format!("{prefix}.dependsOnRefs"),
                format!("单个任务的依赖不能超过 {MAX_TASK_DEPENDENCIES} 个"),
            ));
        }
        let mut seen = HashSet::new();
        for (dep_index, dep_ref) in task.depends_on_refs.iter().enumerate() {
            if dep_ref == &task.reference {
                return Err(ServiceError::validation(
                    format!("{prefix}.dependsOnRefs[{dep_index}]"),
                    "任务不能依赖自己",
                ));
            }
            if !task_refs.contains(dep_ref.as_str()) {
                return Err(ServiceError::validation(
                    format!("{prefix}.dependsOnRefs[{dep_index}]"),
                    "任务引用了不存在的依赖任务",
                ));
            }
            if !seen.insert(dep_ref.as_str()) {
                return Err(ServiceError::validation(
                    format!("{prefix}.dependsOnRefs[{dep_index}]"),
                    "任务依赖不能重复",
                ));
            }
        }
        dependencies.insert(
            task.reference.as_str(),
            task.depends_on_refs.iter().map(String::as_str).collect(),
        );
    }

    let mut state: HashMap<&str, u8> = HashMap::new();
    for task in &snapshot.tasks {
        if !visit_dependency(task.reference.as_str(), &dependencies, &mut state) {
            return Err(ServiceError::validation(
                "snapshot.tasks",
                "任务依赖关系存在循环",
            ));
        }
    }
    Ok(())
}

fn visit_dependency<'a>(
    node: &'a str,
    dependencies: &HashMap<&'a str, Vec<&'a str>>,
    state: &mut HashMap<&'a str, u8>,
) -> bool {
    match state.get(node).copied() {
        Some(1) => return false,
        Some(2) => return true,
        _ => {}
    }
    state.insert(node, 1);
    if let Some(children) = dependencies.get(node) {
        for child in children {
            if !visit_dependency(child, dependencies, state) {
                return false;
            }
        }
    }
    state.insert(node, 2);
    true
}

/// Validate a template snapshot before storing it or materializing a project.
pub fn validate_snapshot(snapshot: &TemplateSnapshot) -> Result<(), ServiceError> {
    if snapshot.schema_version != 1 {
        return Err(ServiceError::validation(
            "snapshot.schemaVersion",
            "模板结构版本必须为 1",
        ));
    }
    if snapshot.stages.len() > MAX_STAGES {
        return Err(ServiceError::validation(
            "snapshot.stages",
            format!("阶段数量不能超过 {MAX_STAGES} 个"),
        ));
    }
    if snapshot.goals.len() > MAX_GOALS {
        return Err(ServiceError::validation(
            "snapshot.goals",
            format!("目标数量不能超过 {MAX_GOALS} 个"),
        ));
    }
    if snapshot.tasks.len() > MAX_TASKS {
        return Err(ServiceError::validation(
            "snapshot.tasks",
            format!("任务数量不能超过 {MAX_TASKS} 个"),
        ));
    }

    let mut references = HashSet::new();
    let mut signature = HashSet::new();
    for index in 0..snapshot.stages.len() {
        validate_stage(snapshot, index, &mut signature, &mut references)?;
    }
    validate_goals(snapshot)?;
    validate_tasks(snapshot)?;
    Ok(())
}

fn offset_days(date: Option<NaiveDate>, base: NaiveDate) -> Option<i32> {
    date.map(|value| (value - base).num_days() as i32)
}

/// Convert an existing project's structure into a template snapshot.
///
/// Only static structure and relative dates are copied. Records, archives,
/// knowledge documents, scores, progress, completion snapshots and focus
/// sessions are never part of the result.
pub fn extract_snapshot(detail: &ProjectDetail, today: NaiveDate) -> TemplateSnapshot {
    let base = detail
        .project
        .start_date
        .or_else(|| {
            detail
                .stages
                .iter()
                .filter_map(|stage| stage.start_date)
                .min()
        })
        .or_else(|| {
            detail
                .stages
                .iter()
                .filter_map(|stage| stage.due_date)
                .min()
        })
        .or_else(|| detail.goals.iter().filter_map(|goal| goal.due_date).min())
        .unwrap_or(today);

    let mut stages: Vec<_> = detail.stages.iter().collect();
    stages.sort_by_key(|stage| (stage.position, stage.created_at, stage.id));
    let stage_refs: HashMap<uuid::Uuid, String> = stages
        .iter()
        .enumerate()
        .map(|(index, stage)| (stage.id, format!("stage-{}", index + 1)))
        .collect();

    let mut goals: Vec<_> = detail.goals.iter().collect();
    goals.sort_by_key(|goal| (goal.created_at, goal.id));
    let goal_refs: HashMap<uuid::Uuid, String> = goals
        .iter()
        .enumerate()
        .map(|(index, goal)| (goal.id, format!("goal-{}", index + 1)))
        .collect();

    let mut tasks: Vec<_> = detail.tasks.iter().collect();
    tasks.sort_by_key(|task| (task.created_at, task.id));
    let task_refs: HashMap<uuid::Uuid, String> = tasks
        .iter()
        .enumerate()
        .map(|(index, task)| (task.id, format!("task-{}", index + 1)))
        .collect();

    let template_stages = stages
        .iter()
        .map(|stage| TemplateStage {
            reference: stage_refs[&stage.id].clone(),
            name: stage.name.clone(),
            description: stage.description.clone(),
            priority: stage.priority,
            start_offset_days: offset_days(stage.start_date, base),
            due_offset_days: offset_days(stage.due_date, base),
            is_required: stage.is_required,
            weight: stage.weight,
            position: Some(stage.position),
        })
        .collect();

    let template_goals = goals
        .iter()
        .map(|goal| {
            let criterion = goal.criterion_type.as_str();
            let include_checklist = criterion == "checklist" || criterion == "artifact";
            let include_quantity = criterion == "quantity";
            TemplateGoal {
                reference: goal_refs[&goal.id].clone(),
                stage_ref: goal.stage_id.and_then(|id| stage_refs.get(&id).cloned()),
                parent_ref: goal
                    .parent_goal_id
                    .and_then(|id| goal_refs.get(&id).cloned()),
                title: goal.title.clone(),
                description: goal.description.clone(),
                criterion_type: goal.criterion_type.clone(),
                priority: goal.priority,
                due_offset_days: offset_days(goal.due_date, base),
                is_required: goal.is_required,
                weight: goal.weight,
                target_value: include_quantity.then_some(goal.target_value).flatten(),
                unit: if include_quantity {
                    goal.unit.clone()
                } else {
                    None
                },
                checklist_items: if include_checklist {
                    goal.checklist_items
                        .iter()
                        .map(|item| super::model::TemplateChecklistItem {
                            title: item.title.clone(),
                            is_required: item.is_required,
                            weight: item.weight,
                        })
                        .collect()
                } else {
                    Vec::new()
                },
            }
        })
        .collect();

    let template_tasks = tasks
        .iter()
        .map(|task| TemplateTask {
            reference: task_refs[&task.id].clone(),
            goal_ref: task.goal_id.and_then(|id| goal_refs.get(&id).cloned()),
            title: task.title.clone(),
            notes: task.notes.clone(),
            priority: task.priority,
            estimated_minutes: task.estimated_minutes,
            buffer_minutes: task.buffer_minutes,
            is_required: task.is_required,
            weight: task.weight,
            depends_on_refs: task
                .depends_on_task_ids
                .iter()
                .filter_map(|id| task_refs.get(id).cloned())
                .collect(),
        })
        .collect();

    TemplateSnapshot {
        schema_version: 1,
        stages: template_stages,
        goals: template_goals,
        tasks: template_tasks,
    }
}
