use std::collections::{HashMap, HashSet};

use sqlx::PgPool;
use uuid::Uuid;

use super::super::model::{
    Goal, GoalChecklistItem, GoalCheckpoint, GoalExamAttempt, GoalKnowledgePoint, GoalOverview,
    GoalProgress, Project, ProjectDetail, ProjectRef, Stage, Task,
};
use super::super::progress::{ProgressContext, compute_goal_progress, rollup_progress};
use super::super::repo::{
    self, ChecklistItemRow, CheckpointRow, DependencyRow, ExamAttemptRow, GoalRow, ProjectRow,
    StageRow, TaskRow,
};
use crate::modules::mastery::service::goal_mastery_data;

/// All planning data for one account, loaded with the same ordering the API uses.
pub(crate) struct Snapshot {
    pub projects: Vec<ProjectRow>,
    pub stages: Vec<StageRow>,
    pub goals: Vec<GoalRow>,
    pub tasks: Vec<TaskRow>,
    pub checklist_items: Vec<ChecklistItemRow>,
    pub exam_attempts: Vec<ExamAttemptRow>,
    pub checkpoints: Vec<CheckpointRow>,
    pub dependencies: Vec<DependencyRow>,
    pub focus_minutes: HashMap<Uuid, i64>,
    pub ai_estimates: HashMap<Uuid, i32>,
    pub goal_mastery_progress: HashMap<Uuid, GoalProgress>,
    pub goal_knowledge_points: HashMap<Uuid, Vec<GoalKnowledgePoint>>,
}

impl Snapshot {
    pub(super) async fn load(pool: &PgPool, user_id: Uuid) -> Result<Self, sqlx::Error> {
        let projects = repo::list_projects(pool, user_id).await?;
        let stages = repo::list_stages(pool, user_id).await?;
        let goals = repo::list_goals(pool, user_id).await?;
        let tasks = repo::list_tasks(pool, user_id).await?;
        let checklist_items = repo::list_checklist_items(pool, user_id).await?;
        let exam_attempts = repo::list_exam_attempts(pool, user_id).await?;
        let checkpoints = repo::list_checkpoints(pool, user_id).await?;
        let dependencies = repo::list_dependencies(pool, user_id).await?;
        let focus_minutes = repo::task_focus_minutes(pool, user_id)
            .await?
            .into_iter()
            .map(|row| (row.task_id, row.minutes))
            .collect();
        let ai_estimates = repo::accepted_ai_estimates(pool, user_id)
            .await?
            .into_iter()
            .collect();
        let mastery = goal_mastery_data(pool, user_id).await?;

        Ok(Self {
            projects,
            stages,
            goals,
            tasks,
            checklist_items,
            exam_attempts,
            checkpoints,
            dependencies,
            focus_minutes,
            ai_estimates,
            goal_mastery_progress: mastery.progress,
            goal_knowledge_points: mastery.points,
        })
    }
}

struct Priorities {
    projects: HashMap<Uuid, i16>,
    stages: HashMap<Uuid, i16>,
    goals: HashMap<Uuid, i16>,
    tasks: HashMap<Uuid, i16>,
}

fn project_priority(
    project_id: Uuid,
    projects: &HashMap<Uuid, &ProjectRow>,
    memo: &mut HashMap<Uuid, i16>,
    visiting: &mut HashSet<Uuid>,
) -> i16 {
    if let Some(priority) = memo.get(&project_id) {
        return *priority;
    }
    if !visiting.insert(project_id) {
        return 3;
    }
    let priority = projects.get(&project_id).map_or(3, |project| {
        if let Some(priority) = project.priority {
            return priority;
        }
        project.parent_project_id.map_or(3, |parent_id| {
            project_priority(parent_id, projects, memo, visiting)
        })
    });
    visiting.remove(&project_id);
    memo.insert(project_id, priority);
    priority
}

fn goal_priority(
    goal_id: Uuid,
    goals: &HashMap<Uuid, &GoalRow>,
    stage_priorities: &HashMap<Uuid, i16>,
    project_priorities: &HashMap<Uuid, i16>,
    memo: &mut HashMap<Uuid, i16>,
    visiting: &mut HashSet<Uuid>,
) -> i16 {
    if let Some(priority) = memo.get(&goal_id) {
        return *priority;
    }
    if !visiting.insert(goal_id) {
        return 3;
    }
    let priority = goals.get(&goal_id).map_or(3, |goal| {
        if let Some(priority) = goal.priority {
            return priority;
        }
        if let Some(parent_id) = goal.parent_goal_id {
            return goal_priority(
                parent_id,
                goals,
                stage_priorities,
                project_priorities,
                memo,
                visiting,
            );
        }
        if let Some(stage_id) = goal.stage_id
            && let Some(priority) = stage_priorities.get(&stage_id)
        {
            return *priority;
        }
        project_priorities
            .get(&goal.project_id)
            .copied()
            .unwrap_or(3)
    });
    visiting.remove(&goal_id);
    memo.insert(goal_id, priority);
    priority
}

fn compute_priorities(snapshot: &Snapshot) -> Priorities {
    let projects_by_id: HashMap<Uuid, &ProjectRow> = snapshot
        .projects
        .iter()
        .map(|project| (project.id, project))
        .collect();
    let goals_by_id: HashMap<Uuid, &GoalRow> =
        snapshot.goals.iter().map(|goal| (goal.id, goal)).collect();

    let mut project_priorities = HashMap::new();
    let mut visiting_projects = HashSet::new();
    for project in &snapshot.projects {
        project_priority(
            project.id,
            &projects_by_id,
            &mut project_priorities,
            &mut visiting_projects,
        );
    }

    let stage_priorities: HashMap<Uuid, i16> = snapshot
        .stages
        .iter()
        .map(|stage| {
            let priority = stage.priority.unwrap_or_else(|| {
                project_priorities
                    .get(&stage.project_id)
                    .copied()
                    .unwrap_or(3)
            });
            (stage.id, priority)
        })
        .collect();

    let mut goal_priorities = HashMap::new();
    let mut visiting_goals = HashSet::new();
    for goal in &snapshot.goals {
        goal_priority(
            goal.id,
            &goals_by_id,
            &stage_priorities,
            &project_priorities,
            &mut goal_priorities,
            &mut visiting_goals,
        );
    }

    let task_priorities: HashMap<Uuid, i16> = snapshot
        .tasks
        .iter()
        .map(|task| {
            let priority = task.priority.unwrap_or_else(|| {
                task.goal_id
                    .and_then(|goal_id| goal_priorities.get(&goal_id).copied())
                    .or_else(|| project_priorities.get(&task.project_id).copied())
                    .unwrap_or(3)
            });
            (task.id, priority)
        })
        .collect();

    Priorities {
        projects: project_priorities,
        stages: stage_priorities,
        goals: goal_priorities,
        tasks: task_priorities,
    }
}

fn progress_maps(
    snapshot: &Snapshot,
) -> (HashMap<Uuid, GoalProgress>, HashMap<Uuid, GoalProgress>) {
    let goal_rows: HashMap<Uuid, GoalRow> = snapshot
        .goals
        .iter()
        .cloned()
        .map(|goal| (goal.id, goal))
        .collect();
    let mut children_by_parent: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for goal in &snapshot.goals {
        if let Some(parent_id) = goal.parent_goal_id {
            children_by_parent
                .entry(parent_id)
                .or_default()
                .push(goal.id);
        }
    }
    let mut tasks_by_goal: HashMap<Uuid, Vec<TaskRow>> = HashMap::new();
    for task in &snapshot.tasks {
        if let Some(goal_id) = task.goal_id {
            tasks_by_goal.entry(goal_id).or_default().push(task.clone());
        }
    }
    let mut checklist_by_goal: HashMap<Uuid, Vec<ChecklistItemRow>> = HashMap::new();
    for item in &snapshot.checklist_items {
        checklist_by_goal
            .entry(item.goal_id)
            .or_default()
            .push(item.clone());
    }
    let mut latest_exam_by_goal: HashMap<Uuid, ExamAttemptRow> = HashMap::new();
    for attempt in &snapshot.exam_attempts {
        latest_exam_by_goal
            .entry(attempt.goal_id)
            .or_insert_with(|| attempt.clone());
    }

    let context = ProgressContext {
        goals: &goal_rows,
        children_by_parent: &children_by_parent,
        tasks_by_goal: &tasks_by_goal,
        checklist_by_goal: &checklist_by_goal,
        latest_exam_by_goal: &latest_exam_by_goal,
        ai_estimates: &snapshot.ai_estimates,
        mastery_progress: &snapshot.goal_mastery_progress,
    };
    let mut goal_progress = HashMap::new();
    let mut visiting = HashSet::new();
    for goal in &snapshot.goals {
        compute_goal_progress(goal.id, &context, &mut goal_progress, &mut visiting);
    }

    let mut stage_progress = HashMap::new();
    for stage in &snapshot.stages {
        let owned: Vec<(bool, f64, GoalProgress)> = snapshot
            .goals
            .iter()
            .filter(|goal| goal.stage_id == Some(stage.id))
            .map(|goal| {
                (
                    goal.is_required,
                    goal.weight,
                    goal_progress
                        .get(&goal.id)
                        .cloned()
                        .unwrap_or_else(GoalProgress::unknown),
                )
            })
            .collect();
        let progress = rollup_progress(
            owned
                .iter()
                .map(|(required, weight, progress)| (*required, *weight, Some(progress))),
        );
        stage_progress.insert(stage.id, progress);
    }

    (goal_progress, stage_progress)
}

fn compute_project_progress(
    project_id: Uuid,
    snapshot: &Snapshot,
    goal_progress: &HashMap<Uuid, GoalProgress>,
    stage_progress: &HashMap<Uuid, GoalProgress>,
    memo: &mut HashMap<Uuid, GoalProgress>,
    visiting: &mut HashSet<Uuid>,
) -> GoalProgress {
    if let Some(progress) = memo.get(&project_id) {
        return progress.clone();
    }
    if !visiting.insert(project_id) {
        return GoalProgress::unknown();
    }

    let mut owned: Vec<(bool, f64, GoalProgress)> = Vec::new();
    for goal in &snapshot.goals {
        if goal.project_id == project_id && goal.parent_goal_id.is_none() && goal.stage_id.is_none()
        {
            owned.push((
                goal.is_required,
                goal.weight,
                goal_progress
                    .get(&goal.id)
                    .cloned()
                    .unwrap_or_else(GoalProgress::unknown),
            ));
        }
    }
    for stage in &snapshot.stages {
        if stage.project_id == project_id {
            owned.push((
                stage.is_required,
                stage.weight,
                stage_progress
                    .get(&stage.id)
                    .cloned()
                    .unwrap_or_else(GoalProgress::unknown),
            ));
        }
    }
    for child in &snapshot.projects {
        if child.parent_project_id == Some(project_id) && child.is_required {
            owned.push((
                child.is_required,
                child.weight,
                compute_project_progress(
                    child.id,
                    snapshot,
                    goal_progress,
                    stage_progress,
                    memo,
                    visiting,
                ),
            ));
        }
    }

    let progress = rollup_progress(
        owned
            .iter()
            .map(|(required, weight, progress)| (*required, *weight, Some(progress))),
    );
    visiting.remove(&project_id);
    memo.insert(project_id, progress.clone());
    progress
}

fn project_progress_maps(
    snapshot: &Snapshot,
    goal_progress: &HashMap<Uuid, GoalProgress>,
    stage_progress: &HashMap<Uuid, GoalProgress>,
) -> HashMap<Uuid, GoalProgress> {
    let mut memo = HashMap::new();
    let mut visiting = HashSet::new();
    for project in &snapshot.projects {
        compute_project_progress(
            project.id,
            snapshot,
            goal_progress,
            stage_progress,
            &mut memo,
            &mut visiting,
        );
    }
    memo
}

fn project_model(row: &ProjectRow, priorities: &HashMap<Uuid, i16>) -> Project {
    Project {
        id: row.id,
        name: row.name.clone(),
        description: row.description.clone(),
        outcome: row.outcome.clone(),
        current_level: row.current_level.clone(),
        weekly_minutes: row.weekly_minutes,
        status: row.status.clone(),
        ai_excluded: row.ai_excluded,
        project_type: row.project_type.clone(),
        parent_project_id: row.parent_project_id,
        start_date: row.start_date,
        due_date: row.due_date,
        priority: row.priority,
        is_required: row.is_required,
        weight: row.weight,
        template_id: row.template_id,
        template_version: row.template_version,
        effective_priority: priorities.get(&row.id).copied().unwrap_or(3),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn stage_model(row: &StageRow, priorities: &Priorities, progress: GoalProgress) -> Stage {
    Stage {
        id: row.id,
        project_id: row.project_id,
        name: row.name.clone(),
        description: row.description.clone(),
        position: row.position,
        start_date: row.start_date,
        due_date: row.due_date,
        priority: row.priority,
        is_required: row.is_required,
        weight: row.weight,
        effective_priority: priorities.stages.get(&row.id).copied().unwrap_or(3),
        progress,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn goal_model(
    row: &GoalRow,
    snapshot: &Snapshot,
    priorities: &Priorities,
    goal_progress: &HashMap<Uuid, GoalProgress>,
) -> Goal {
    Goal {
        id: row.id,
        project_id: row.project_id,
        stage_id: row.stage_id,
        parent_goal_id: row.parent_goal_id,
        title: row.title.clone(),
        description: row.description.clone(),
        criterion_type: row.criterion_type.clone(),
        priority: row.priority,
        is_required: row.is_required,
        weight: row.weight,
        due_date: row.due_date,
        target_value: row.target_value,
        current_value: row.current_value,
        unit: row.unit.clone(),
        completed_at: row.completed_at,
        completion_snapshot: row.completion_snapshot.clone(),
        effective_priority: priorities.goals.get(&row.id).copied().unwrap_or(3),
        progress: goal_progress
            .get(&row.id)
            .cloned()
            .unwrap_or_else(GoalProgress::unknown),
        knowledge_points: snapshot
            .goal_knowledge_points
            .get(&row.id)
            .cloned()
            .unwrap_or_default(),
        checklist_items: snapshot
            .checklist_items
            .iter()
            .filter(|item| item.goal_id == row.id)
            .map(|item| GoalChecklistItem {
                id: item.id,
                goal_id: item.goal_id,
                title: item.title.clone(),
                is_required: item.is_required,
                weight: item.weight,
                done: item.done,
                position: item.position,
                created_at: item.created_at,
                updated_at: item.updated_at,
            })
            .collect(),
        exam_attempts: snapshot
            .exam_attempts
            .iter()
            .filter(|attempt| attempt.goal_id == row.id)
            .map(|attempt| GoalExamAttempt {
                id: attempt.id,
                goal_id: attempt.goal_id,
                title: attempt.title.clone(),
                score_percent: attempt.score_percent,
                passed: attempt.passed,
                taken_on: attempt.taken_on,
                created_at: attempt.created_at,
            })
            .collect(),
        checkpoints: snapshot
            .checkpoints
            .iter()
            .filter(|checkpoint| checkpoint.goal_id == row.id)
            .map(|checkpoint| GoalCheckpoint {
                id: checkpoint.id,
                goal_id: checkpoint.goal_id,
                title: checkpoint.title.clone(),
                due_date: checkpoint.due_date,
                note: checkpoint.note.clone(),
                created_at: checkpoint.created_at,
                updated_at: checkpoint.updated_at,
            })
            .collect(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn task_model(row: &TaskRow, snapshot: &Snapshot, priorities: &Priorities) -> Task {
    let mut depends_on_task_ids: Vec<Uuid> = snapshot
        .dependencies
        .iter()
        .filter(|dependency| dependency.task_id == row.id)
        .map(|dependency| dependency.depends_on_task_id)
        .collect();
    depends_on_task_ids.sort();

    Task {
        id: row.id,
        project_id: row.project_id,
        goal_id: row.goal_id,
        title: row.title.clone(),
        notes: row.notes.clone(),
        resume_point: row.resume_point.clone(),
        completed_at: row.completed_at,
        priority: row.priority,
        estimated_minutes: row.estimated_minutes,
        buffer_minutes: row.buffer_minutes,
        is_required: row.is_required,
        weight: row.weight,
        split_at: row.split_at,
        split_from_task_id: row.split_from_task_id,
        effective_priority: priorities.tasks.get(&row.id).copied().unwrap_or(3),
        actual_minutes: snapshot.focus_minutes.get(&row.id).copied().unwrap_or(0),
        depends_on_task_ids,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// Build project models (without progress; list views only need effective priority).
pub(super) fn build_projects(snapshot: &Snapshot) -> Vec<Project> {
    let priorities = compute_priorities(snapshot);
    snapshot
        .projects
        .iter()
        .map(|row| project_model(row, &priorities.projects))
        .collect()
}

/// Cross-project goal progress list used by the stats module.
pub(super) fn build_goal_overviews(snapshot: &Snapshot) -> Vec<GoalOverview> {
    let goal_progress = progress_maps(snapshot).0;
    let projects: HashMap<Uuid, &str> = snapshot
        .projects
        .iter()
        .map(|project| (project.id, project.name.as_str()))
        .collect();
    let mut rows: Vec<(&GoalRow, GoalProgress)> = snapshot
        .goals
        .iter()
        .map(|goal| {
            (
                goal,
                goal_progress
                    .get(&goal.id)
                    .cloned()
                    .unwrap_or_else(GoalProgress::unknown),
            )
        })
        .collect();
    rows.sort_by(|(left, _), (right, _)| {
        let left_name = projects.get(&left.project_id).copied().unwrap_or("");
        let right_name = projects.get(&right.project_id).copied().unwrap_or("");
        left_name
            .cmp(right_name)
            .then_with(|| left.created_at.cmp(&right.created_at))
            .then_with(|| left.id.cmp(&right.id))
    });
    rows.into_iter()
        .map(|(goal, progress)| GoalOverview {
            project_id: goal.project_id,
            project_name: projects
                .get(&goal.project_id)
                .copied()
                .unwrap_or("")
                .to_owned(),
            goal_id: goal.id,
            title: goal.title.clone(),
            progress,
        })
        .collect()
}

pub(super) fn build_project_ref(snapshot: &Snapshot, project_id: Uuid) -> Option<ProjectRef> {
    snapshot
        .projects
        .iter()
        .find(|project| project.id == project_id)
        .map(|project| ProjectRef {
            id: project.id,
            name: project.name.clone(),
        })
}

pub(super) fn build_project_detail(snapshot: &Snapshot, project_id: Uuid) -> Option<ProjectDetail> {
    let project_row = snapshot
        .projects
        .iter()
        .find(|project| project.id == project_id)?;
    let goal_progress = progress_maps(snapshot).0;
    let stage_progress = progress_maps(snapshot).1;
    let priorities = compute_priorities(snapshot);
    let project_progress = project_progress_maps(snapshot, &goal_progress, &stage_progress);

    let project = project_model(project_row, &priorities.projects);
    let stages = snapshot
        .stages
        .iter()
        .filter(|stage| stage.project_id == project_id)
        .map(|stage| {
            stage_model(
                stage,
                &priorities,
                stage_progress
                    .get(&stage.id)
                    .cloned()
                    .unwrap_or_else(GoalProgress::unknown),
            )
        })
        .collect();
    let goals = snapshot
        .goals
        .iter()
        .filter(|goal| goal.project_id == project_id)
        .map(|goal| goal_model(goal, snapshot, &priorities, &goal_progress))
        .collect();
    let tasks = snapshot
        .tasks
        .iter()
        .filter(|task| task.project_id == project_id)
        .map(|task| task_model(task, snapshot, &priorities))
        .collect();
    let subprojects = snapshot
        .projects
        .iter()
        .filter(|child| child.parent_project_id == Some(project_id))
        .map(|child| project_model(child, &priorities.projects))
        .collect();

    Some(ProjectDetail {
        project,
        stages,
        goals,
        tasks,
        subprojects,
        project_progress: project_progress
            .get(&project_id)
            .cloned()
            .unwrap_or_else(GoalProgress::unknown),
    })
}

pub(super) fn build_stage(snapshot: &Snapshot, stage_id: Uuid) -> Option<Stage> {
    let row = snapshot.stages.iter().find(|stage| stage.id == stage_id)?;
    let (_, stage_progress) = progress_maps(snapshot);
    let priorities = compute_priorities(snapshot);
    Some(stage_model(
        row,
        &priorities,
        stage_progress
            .get(&stage_id)
            .cloned()
            .unwrap_or_else(GoalProgress::unknown),
    ))
}

pub(super) fn build_goal(snapshot: &Snapshot, goal_id: Uuid) -> Option<Goal> {
    let row = snapshot.goals.iter().find(|goal| goal.id == goal_id)?;
    let goal_progress = progress_maps(snapshot).0;
    let priorities = compute_priorities(snapshot);
    Some(goal_model(row, snapshot, &priorities, &goal_progress))
}

pub(super) fn build_task(snapshot: &Snapshot, task_id: Uuid) -> Option<Task> {
    let row = snapshot.tasks.iter().find(|task| task.id == task_id)?;
    let priorities = compute_priorities(snapshot);
    Some(task_model(row, snapshot, &priorities))
}
