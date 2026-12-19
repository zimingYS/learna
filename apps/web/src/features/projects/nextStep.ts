import type { Goal, Stage, Task } from "./api";

export interface ProjectNextStepSummary {
  activeStage: Stage | null;
  nextStage: Stage | null;
  nextTask: Task | null;
  blockedCount: number;
  remainingTaskCount: number;
  latestCompletedTask: Task | null;
}

/**
 * Picks the single next task a learner should see for a project.
 * Order: current stage's ready tasks, then any ready task; within the pool prefer
 * a saved resume point, then tasks already in today's plan, then priority.
 */
export function summarizeProjectNextStep(
  stages: Stage[],
  goals: Goal[],
  tasks: Task[],
  plannedTaskIds: ReadonlySet<string>,
): ProjectNextStepSummary {
  const orderedStages = [...stages].sort(
    (a, b) => a.position - b.position || a.name.localeCompare(b.name, "zh-CN"),
  );
  const orderedTasks = [...tasks].sort(
    (a, b) =>
      Number(Boolean(a.completedAt)) - Number(Boolean(b.completedAt)) ||
      a.effectivePriority - b.effectivePriority ||
      a.title.localeCompare(b.title, "zh-CN"),
  );
  const completedTaskIds = new Set(
    tasks.filter((task) => task.completedAt).map((task) => task.id),
  );
  const remainingTasks = orderedTasks.filter((task) => !task.completedAt);
  const readyTasks = remainingTasks.filter((task) =>
    task.dependsOnTaskIds.every((taskId) => completedTaskIds.has(taskId)),
  );
  const blockedCount = remainingTasks.length - readyTasks.length;
  const activeStage = orderedStages.find((stage) => !stage.progress.achieved) ?? null;
  const goalStageIds = new Map(goals.map((goal) => [goal.id, goal.stageId]));
  const stageReadyTasks = activeStage
    ? readyTasks.filter(
        (task) => task.goalId && goalStageIds.get(task.goalId) === activeStage.id,
      )
    : [];
  const nextTask =
    [...(stageReadyTasks.length > 0 ? stageReadyTasks : readyTasks)].sort((a, b) => {
      const aResume = a.resumePoint.trim() ? 0 : 1;
      const bResume = b.resumePoint.trim() ? 0 : 1;
      if (aResume !== bResume) return aResume - bResume;
      const aPlanned = plannedTaskIds.has(a.id) ? 0 : 1;
      const bPlanned = plannedTaskIds.has(b.id) ? 0 : 1;
      if (aPlanned !== bPlanned) return aPlanned - bPlanned;
      return (
        a.effectivePriority - b.effectivePriority ||
        a.title.localeCompare(b.title, "zh-CN")
      );
    })[0] ?? null;
  const nextGoalStageId = nextTask?.goalId ? goalStageIds.get(nextTask.goalId) : null;
  const nextStage =
    orderedStages.find((stage) => stage.id === nextGoalStageId) ?? activeStage;
  const latestCompletedTask =
    [...tasks]
      .filter((task) => task.completedAt)
      .sort((a, b) => (b.completedAt ?? "").localeCompare(a.completedAt ?? ""))[0] ??
    null;

  return {
    activeStage,
    nextStage,
    nextTask,
    blockedCount,
    remainingTaskCount: remainingTasks.length,
    latestCompletedTask,
  };
}
