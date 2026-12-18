use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::model::GoalProgress;
use super::repo::{ChecklistItemRow, ExamAttemptRow, GoalRow, TaskRow};

/// Read-only data required to compute goal progress for one account.
pub struct ProgressContext<'a> {
    pub goals: &'a HashMap<Uuid, GoalRow>,
    pub children_by_parent: &'a HashMap<Uuid, Vec<Uuid>>,
    pub tasks_by_goal: &'a HashMap<Uuid, Vec<TaskRow>>,
    pub checklist_by_goal: &'a HashMap<Uuid, Vec<ChecklistItemRow>>,
    pub latest_exam_by_goal: &'a HashMap<Uuid, ExamAttemptRow>,
    pub ai_estimates: &'a HashMap<Uuid, i32>,
    pub mastery_progress: &'a HashMap<Uuid, GoalProgress>,
}

/// Compute goal progress with memoization and cycle protection.
pub fn compute_goal_progress(
    goal_id: Uuid,
    context: &ProgressContext<'_>,
    memo: &mut HashMap<Uuid, GoalProgress>,
    visiting: &mut HashSet<Uuid>,
) -> GoalProgress {
    if let Some(progress) = memo.get(&goal_id) {
        return progress.clone();
    }
    let Some(goal) = context.goals.get(&goal_id) else {
        return GoalProgress::unknown();
    };
    if !visiting.insert(goal_id) {
        return GoalProgress::unknown();
    }

    let progress = match goal.criterion_type.as_str() {
        "checklist" => checklist_progress(goal, context, memo, visiting),
        "artifact" => artifact_progress(goal, context, memo, visiting),
        "quantity" => quantity_progress(goal),
        "exam" => exam_progress(goal, context),
        "ai_judgment" => ai_judgment_progress(goal, context),
        "mastery" => context
            .mastery_progress
            .get(&goal.id)
            .cloned()
            .unwrap_or_else(GoalProgress::unknown),
        _ => GoalProgress::unknown(),
    };

    visiting.remove(&goal_id);
    memo.insert(goal_id, progress.clone());
    progress
}

fn checklist_progress(
    goal: &GoalRow,
    context: &ProgressContext<'_>,
    memo: &mut HashMap<Uuid, GoalProgress>,
    visiting: &mut HashSet<Uuid>,
) -> GoalProgress {
    let mut weighted_sum = 0.0_f64;
    let mut known_weight = 0.0_f64;
    let mut known_count = 0_i64;
    let mut total_count = 0_i64;
    let mut done_count = 0_i64;
    let mut all_complete = true;
    let mut ai_estimated = false;

    if let Some(child_ids) = context.children_by_parent.get(&goal.id) {
        for child_id in child_ids {
            let Some(child) = context.goals.get(child_id) else {
                continue;
            };
            if !child.is_required {
                continue;
            }
            total_count += 1;
            let child_progress = compute_goal_progress(*child_id, context, memo, visiting);
            if let Some(percent) = child_progress.percent {
                known_count += 1;
                known_weight += child.weight;
                weighted_sum += child.weight * f64::from(percent);
                ai_estimated = ai_estimated || child_progress.ai_estimated;
            }
            if child.completed_at.is_some() {
                done_count += 1;
            } else {
                all_complete = false;
            }
        }
    }

    if let Some(tasks) = context.tasks_by_goal.get(&goal.id) {
        for task in tasks {
            if !task.is_required || task.split_at.is_some() {
                continue;
            }
            total_count += 1;
            known_count += 1;
            known_weight += task.weight;
            let completed = task.completed_at.is_some();
            if completed {
                weighted_sum += task.weight * 100.0;
                done_count += 1;
            } else {
                all_complete = false;
            }
        }
    }

    add_checklist_items(
        goal,
        context,
        &mut total_count,
        &mut known_count,
        &mut done_count,
        &mut all_complete,
        &mut known_weight,
        &mut weighted_sum,
    );

    finish_counted_progress(
        goal,
        total_count,
        known_count,
        done_count,
        all_complete,
        known_weight,
        weighted_sum,
        ai_estimated,
    )
}

fn artifact_progress(
    goal: &GoalRow,
    context: &ProgressContext<'_>,
    _memo: &mut HashMap<Uuid, GoalProgress>,
    _visiting: &mut HashSet<Uuid>,
) -> GoalProgress {
    let mut total_count = 0_i64;
    let mut done_count = 0_i64;
    let mut all_complete = true;
    let mut known_weight = 0.0_f64;
    let mut weighted_sum = 0.0_f64;

    if let Some(items) = context.checklist_by_goal.get(&goal.id) {
        for item in items.iter().filter(|item| item.is_required) {
            total_count += 1;
            known_weight += item.weight;
            if item.done {
                weighted_sum += item.weight * 100.0;
                done_count += 1;
            } else {
                all_complete = false;
            }
        }
    }

    finish_counted_progress(
        goal,
        total_count,
        total_count,
        done_count,
        all_complete,
        known_weight,
        weighted_sum,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn add_checklist_items(
    goal: &GoalRow,
    context: &ProgressContext<'_>,
    total_count: &mut i64,
    known_count: &mut i64,
    done_count: &mut i64,
    all_complete: &mut bool,
    known_weight: &mut f64,
    weighted_sum: &mut f64,
) {
    if let Some(items) = context.checklist_by_goal.get(&goal.id) {
        for item in items.iter().filter(|item| item.is_required) {
            *total_count += 1;
            *known_count += 1;
            *known_weight += item.weight;
            if item.done {
                *weighted_sum += item.weight * 100.0;
                *done_count += 1;
            } else {
                *all_complete = false;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_counted_progress(
    goal: &GoalRow,
    total_count: i64,
    known_count: i64,
    done_count: i64,
    all_complete: bool,
    known_weight: f64,
    weighted_sum: f64,
    ai_estimated: bool,
) -> GoalProgress {
    let percent = if total_count == 0 {
        Some(0)
    } else if known_count == 0 || known_weight <= 0.0 {
        None
    } else {
        Some((weighted_sum / known_weight).round().clamp(0.0, 100.0) as i32)
    };
    let achieved = total_count > 0 && all_complete;
    GoalProgress {
        percent,
        computable_count: known_count,
        total_count,
        done: Some(done_count),
        total: Some(total_count),
        achieved,
        pending_confirmation: achieved && goal.completed_at.is_none(),
        ai_estimated,
    }
}

fn ai_judgment_progress(goal: &GoalRow, context: &ProgressContext<'_>) -> GoalProgress {
    match context.ai_estimates.get(&goal.id) {
        Some(percent) => GoalProgress {
            percent: Some(*percent),
            computable_count: 1,
            total_count: 1,
            done: None,
            total: None,
            achieved: false,
            pending_confirmation: false,
            ai_estimated: true,
        },
        None => GoalProgress::unknown(),
    }
}

fn quantity_progress(goal: &GoalRow) -> GoalProgress {
    let (Some(target), Some(current)) = (goal.target_value, goal.current_value) else {
        return GoalProgress {
            percent: None,
            computable_count: 0,
            total_count: 1,
            done: None,
            total: None,
            achieved: false,
            pending_confirmation: false,
            ai_estimated: false,
        };
    };
    if target <= 0.0 {
        return GoalProgress::unknown();
    }
    let ratio = (current.max(0.0) / target * 100.0).clamp(0.0, 100.0);
    let achieved = current >= target;
    GoalProgress {
        percent: Some(ratio.round() as i32),
        computable_count: 1,
        total_count: 1,
        done: None,
        total: None,
        achieved,
        pending_confirmation: achieved && goal.completed_at.is_none(),
        ai_estimated: false,
    }
}

fn exam_progress(goal: &GoalRow, context: &ProgressContext<'_>) -> GoalProgress {
    let Some(attempt) = context.latest_exam_by_goal.get(&goal.id) else {
        return GoalProgress {
            percent: None,
            computable_count: 0,
            total_count: 1,
            done: None,
            total: None,
            achieved: false,
            pending_confirmation: false,
            ai_estimated: false,
        };
    };
    GoalProgress {
        percent: Some(if attempt.passed { 100 } else { 0 }),
        computable_count: 1,
        total_count: 1,
        done: None,
        total: None,
        achieved: attempt.passed,
        pending_confirmation: attempt.passed && goal.completed_at.is_none(),
        ai_estimated: false,
    }
}

/// Weighted roll-up used for stages and projects.
///
/// Items are `(required?, weight, progress)`. Unknown items count toward the
/// denominator but never enter the weighted average.
pub fn rollup_progress<'a>(
    items: impl IntoIterator<Item = (bool, f64, Option<&'a GoalProgress>)>,
) -> GoalProgress {
    let mut weighted_sum = 0.0_f64;
    let mut known_weight = 0.0_f64;
    let mut computable_count = 0_i64;
    let mut total_count = 0_i64;
    let mut ai_estimated = false;

    for (required, weight, progress) in items {
        if !required {
            continue;
        }
        total_count += 1;
        if let Some(percent) = progress.and_then(|value| value.percent) {
            computable_count += 1;
            known_weight += weight;
            weighted_sum += weight * f64::from(percent);
            if progress.is_some_and(|value| value.ai_estimated) {
                ai_estimated = true;
            }
        }
    }

    let percent = if total_count == 0 {
        Some(0)
    } else if computable_count == 0 || known_weight <= 0.0 {
        None
    } else {
        Some((weighted_sum / known_weight).round().clamp(0.0, 100.0) as i32)
    };

    GoalProgress {
        percent,
        computable_count,
        total_count,
        done: None,
        total: None,
        achieved: false,
        pending_confirmation: false,
        ai_estimated,
    }
}
