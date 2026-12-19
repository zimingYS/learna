import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useParams } from "react-router-dom";

import { GoalAiEvaluations } from "../../features/ai/GoalAiEvaluations";
import { ProjectAiControls } from "../../features/ai/ProjectAiControls";
import { useAuth } from "../../features/auth/AuthProvider";
import { createPlanItem, getPlan } from "../../features/planning/api";
import { ProjectMasterySection } from "../../features/mastery/ProjectMasterySection";
import {
  getProject,
  listProjects,
  updateProject,
  type Goal,
  type Stage,
  type Task,
} from "../../features/projects/api";
import { invalidateProjectQueries } from "../../features/projects/cache";
import { GoalDialog } from "../../features/projects/GoalDialog";
import { ProjectCreateDialog } from "../../features/projects/ProjectCreateDialog";
import { ProjectEditDialog } from "../../features/projects/ProjectEditDialog";
import { ProjectGoalCard } from "../../features/projects/ProjectGoalCard";
import { ProjectHeader } from "../../features/projects/ProjectHeader";
import { summarizeProjectNextStep } from "../../features/projects/nextStep";
import { ProjectPrivacySection } from "../../features/privacy/ProjectPrivacySection";
import { ProjectTaskRow } from "../../features/projects/ProjectTaskRow";
import { ProjectReportsSection } from "../../features/reports/ProjectReportsSection";
import { StageCard } from "../../features/projects/StageCard";
import { StageDialog } from "../../features/projects/StageDialog";
import { TaskDialog } from "../../features/projects/TaskDialog";
import { TaskSplitDialog } from "../../features/projects/TaskSplitDialog";
import { projectTypeLabels } from "../../features/projects/labels";
import { getProjectStats } from "../../features/stats/api";
import { EntityTags } from "../../features/tags/EntityTags";
import { TemplateEditorDialog } from "../../features/templates/TemplateEditorDialog";
import { formatDateTime, formatMinutes } from "../../shared/lib/date";
import { errorMessage, notFoundMessage } from "../../shared/lib/errors";
import { MetricCard } from "../../shared/ui/MetricCard";
import { ProgressBar, ProjectStatusBadge } from "../../shared/ui/StatusBadge";
import {
  Alert,
  EmptyState,
  ErrorState,
  LoadingState,
} from "../../shared/ui/states";
import {
  badgeClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
} from "../../shared/ui/styles";

function formatPlanPercent(percent: number | null): string {
  return percent === null ? "—" : `${percent}%`;
}

const projectSections = [
  { id: "project-overview", label: "概览" },
  { id: "project-stages", label: "阶段" },
  { id: "project-goals", label: "目标" },
  { id: "project-tasks", label: "任务" },
  { id: "project-mastery", label: "掌握度" },
  { id: "project-insights", label: "隐私与报告" },
  { id: "project-ai", label: "AI" },
] as const;

export function ProjectDetailPage() {
  const { projectId = "" } = useParams();
  const { currentLearningDate, user } = useAuth();
  const queryClient = useQueryClient();
  const timezone = user?.timezone ?? "UTC";
  const today = currentLearningDate ?? "";

  const [editOpen, setEditOpen] = useState(false);
  const [goalDialog, setGoalDialog] = useState<{
    goal?: Goal;
    defaultParentGoalId?: string | null;
    defaultStageId?: string | null;
  } | null>(null);
  const [taskDialog, setTaskDialog] = useState<{
    task?: Task;
    defaultGoalId?: string | null;
  } | null>(null);
  const [stageDialog, setStageDialog] = useState<{ stage?: Stage } | null>(null);
  const [splitTask, setSplitTask] = useState<Task | null>(null);
  const [createSubOpen, setCreateSubOpen] = useState(false);
  const [templateOpen, setTemplateOpen] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);

  const projectQuery = useQuery({
    queryKey: ["project", projectId],
    queryFn: () => getProject(projectId),
    enabled: Boolean(projectId),
  });
  const statsQuery = useQuery({
    queryKey: ["projectStats", projectId],
    queryFn: () => getProjectStats(projectId),
    enabled: Boolean(projectId),
  });
  const planQuery = useQuery({
    queryKey: ["plan", today, projectId],
    queryFn: () => getPlan({ date: today, projectId }),
    enabled: Boolean(projectId && today),
  });
  const projectsQuery = useQuery({
    queryKey: ["projects", "all"],
    queryFn: () => listProjects(),
    enabled: Boolean(projectId),
  });

  async function invalidateProject(): Promise<void> {
    await invalidateProjectQueries(queryClient, projectId);
  }

  const aiToggle = useMutation({
    mutationFn: (aiExcluded: boolean) => updateProject(projectId, { aiExcluded }),
    onSuccess: async () => {
      setActionError(null);
      await invalidateProject();
    },
    onError: (caught) => setActionError(errorMessage(caught)),
  });

  const addToPlan = useMutation({
    mutationFn: (taskId: string) => createPlanItem(taskId, today),
    onSuccess: async () => {
      setActionError(null);
      await invalidateProject();
    },
    onError: (caught) => setActionError(errorMessage(caught)),
  });

  if (!projectId) {
    return (
      <div className="space-y-4">
        <ErrorState message="项目地址无效。" />
        <Link to="/projects" className={secondaryButtonClass}>
          返回项目列表
        </Link>
      </div>
    );
  }

  if (projectQuery.isPending) {
    return <LoadingState label="加载项目…" />;
  }

  if (projectQuery.isError) {
    return (
      <div className="space-y-4">
        <ErrorState
          message={notFoundMessage(projectQuery.error)}
          onRetry={() => void projectQuery.refetch()}
        />
        <Link to="/projects" className={secondaryButtonClass}>
          返回项目列表
        </Link>
      </div>
    );
  }

  const { project, stages, goals, tasks, subprojects, projectProgress } =
    projectQuery.data;
  const goalTitles = new Map(goals.map((goal) => [goal.id, goal.title]));
  const taskTitles = new Map(tasks.map((task) => [task.id, task.title]));
  const stageNames = new Map(stages.map((stage) => [stage.id, stage.name]));
  const parent = projectsQuery.data?.find(
    (item) => item.id === project.parentProjectId,
  );
  const plannedTaskIds = new Set(
    (planQuery.data?.items ?? [])
      .filter((item) => item.status === "planned")
      .map((item) => item.task.id),
  );

  const orderedGoals = [...goals].sort(
    (a, b) =>
      a.effectivePriority - b.effectivePriority ||
      a.title.localeCompare(b.title, "zh-CN"),
  );
  const goalsById = new Map(orderedGoals.map((goal) => [goal.id, goal]));
  const goalChildren = new Map<string | null, Goal[]>();
  for (const goal of orderedGoals) {
    const parentId =
      goal.parentGoalId && goalsById.has(goal.parentGoalId)
        ? goal.parentGoalId
        : null;
    const siblings = goalChildren.get(parentId) ?? [];
    siblings.push(goal);
    goalChildren.set(parentId, siblings);
  }

  const orderedStages = [...stages].sort(
    (a, b) => a.position - b.position || a.name.localeCompare(b.name, "zh-CN"),
  );
  const orderedTasks = [...tasks].sort(
    (a, b) =>
      Number(Boolean(a.completedAt)) - Number(Boolean(b.completedAt)) ||
      a.effectivePriority - b.effectivePriority ||
      a.title.localeCompare(b.title, "zh-CN"),
  );
  const stats = statsQuery.data;
  const {
    nextTask,
    nextStage,
    blockedCount,
    remainingTaskCount,
    latestCompletedTask,
  } = summarizeProjectNextStep(stages, goals, tasks, plannedTaskIds);

  function handleAddToPlan(task: Task) {
    if (!today) {
      setActionError("尚未取得当前学习日，请稍后重试。");
      return;
    }
    setActionError(null);
    addToPlan.mutate(task.id);
  }

  function renderGoal(goal: Goal, depth: number) {
    const childGoals = goalChildren.get(goal.id) ?? [];
    return (
      <div
        key={goal.id}
        className={depth > 0 ? "ml-4 border-l border-slate-200 pl-4" : ""}
      >
        <ProjectGoalCard
          goal={goal}
          stageName={goal.stageId ? (stageNames.get(goal.stageId) ?? null) : null}
          onEdit={(selected) => setGoalDialog({ goal: selected })}
          onAddSubgoal={(selected) =>
            setGoalDialog({ defaultParentGoalId: selected.id })
          }
        />
        {childGoals.length > 0 ? (
          <div className="mt-3 space-y-3">
            {childGoals.map((child) => renderGoal(child, depth + 1))}
          </div>
        ) : null}
      </div>
    );
  }

  const rootGoals = goalChildren.get(null) ?? [];

  return (
    <div className="space-y-6">
      <ProjectHeader
        project={project}
        projectProgress={projectProgress}
        parentName={parent?.name ?? null}
        actions={
          <>
            <label className="flex items-center gap-2 rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm text-slate-700">
              <input
                type="checkbox"
                checked={project.aiExcluded}
                disabled={aiToggle.isPending}
                onChange={(event) => {
                  setActionError(null);
                  aiToggle.mutate(event.target.checked);
                }}
                className="h-4 w-4 rounded border-slate-300 text-emerald-600"
              />
              不参与 AI
            </label>
            <button
              type="button"
              onClick={() => setEditOpen(true)}
              className={smallButtonClass}
            >
              编辑项目
            </button>
            <button
              type="button"
              onClick={() => setCreateSubOpen(true)}
              className={smallButtonClass}
            >
              新建子项目
            </button>
            <button
              type="button"
              onClick={() => setTemplateOpen(true)}
              className={smallButtonClass}
            >
              另存为模板
            </button>
          </>
        }
      />

      <section className="flex flex-wrap items-center gap-2">
        <span className="text-xs text-slate-500">项目标签</span>
        <EntityTags
          entityType="project"
          entityId={projectId}
          projectId={projectId}
        />
      </section>

      {actionError ? <Alert>{actionError}</Alert> : null}
      {planQuery.isError ? (
        <Alert tone="info">
          今日计划未加载成功，安排按钮仍可重试；请稍后刷新。
        </Alert>
      ) : null}

      <section
        id="project-overview"
        className="relative scroll-mt-32 overflow-hidden rounded-2xl border border-emerald-200/80 bg-white p-5 shadow-sm md:scroll-mt-20"
      >
        <div
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-0 top-0 h-0.5 bg-gradient-to-r from-emerald-500 via-emerald-400/60 to-transparent"
        />
        <div className="flex flex-col gap-4 lg:flex-row lg:items-start lg:justify-between">
          <div className="min-w-0">
            <p className="text-[11px] font-semibold uppercase tracking-[0.16em] text-emerald-700">
              下一步
            </p>
            {nextTask ? (
              <>
                <div className="mt-2 flex flex-wrap items-center gap-2">
                  <h2 className="text-xl font-semibold tracking-tight text-slate-950">
                    {nextTask.title}
                  </h2>
                  {nextTask.resumePoint.trim() ? (
                    <span className={`${badgeClass} bg-amber-100 text-amber-800`}>
                      上次停在这里
                    </span>
                  ) : null}
                  {plannedTaskIds.has(nextTask.id) ? (
                    <span className={`${badgeClass} bg-sky-100 text-sky-800`}>
                      已安排今日
                    </span>
                  ) : null}
                </div>
                <p className="mt-2 text-sm leading-6 text-slate-600">
                  {nextStage ? `当前阶段：${nextStage.name}` : "尚未设置阶段"}
                  {nextTask.estimatedMinutes != null
                    ? ` · 预计 ${formatMinutes(nextTask.estimatedMinutes)}`
                    : " · 还没估时"}
                </p>
                {nextTask.resumePoint.trim() ? (
                  <p className="mt-3 max-w-2xl rounded-xl bg-amber-50 px-3 py-2 text-sm leading-6 text-amber-900">
                    上次停在这里：
                    <span className="whitespace-pre-wrap">{nextTask.resumePoint}</span>
                  </p>
                ) : null}
                {nextTask.notes ? (
                  <p className="mt-2 line-clamp-2 max-w-2xl text-xs leading-5 text-slate-500">
                    {nextTask.notes}
                  </p>
                ) : null}
                <div className="mt-4 flex flex-wrap items-center gap-2">
                  {plannedTaskIds.has(nextTask.id) ? (
                    <Link to="/" className={secondaryButtonClass}>
                      去今日开始
                    </Link>
                  ) : (
                    <button
                      type="button"
                      disabled={addToPlan.isPending}
                      onClick={() => handleAddToPlan(nextTask)}
                      className={primaryButtonClass}
                    >
                      {addToPlan.isPending && addToPlan.variables === nextTask.id
                        ? "安排中…"
                        : "加入今日计划"}
                    </button>
                  )}
                  <a href="#project-tasks" className={smallButtonClass}>
                    查看全部任务
                  </a>
                </div>
              </>
            ) : remainingTaskCount > 0 ? (
              <>
                <h2 className="mt-2 text-xl font-semibold tracking-tight text-slate-950">
                  下一步被前置任务阻塞
                </h2>
                <p className="mt-2 text-sm leading-6 text-slate-600">
                  还有 {blockedCount} 项任务等待前置任务完成；完成后这里会自动给出下一项。
                </p>
                <div className="mt-4">
                  <a href="#project-tasks" className={smallButtonClass}>
                    查看任务
                  </a>
                </div>
              </>
            ) : (
              <>
                <h2 className="mt-2 text-xl font-semibold tracking-tight text-slate-950">
                  {tasks.length === 0 ? "还没有下一步" : "任务都已完成"}
                </h2>
                <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-600">
                  {tasks.length === 0
                    ? "先把目标拆成一个今天能开始的小任务，再把它加入今日计划。"
                    : "可以确认目标是否达成，或者再拆一个下一步继续推进。"}
                </p>
                <div className="mt-4 flex flex-wrap items-center gap-2">
                  <button
                    type="button"
                    onClick={() => setTaskDialog({})}
                    className={primaryButtonClass}
                  >
                    新建任务
                  </button>
                  {tasks.length > 0 ? (
                    <a href="#project-goals" className={smallButtonClass}>
                      查看目标
                    </a>
                  ) : null}
                </div>
              </>
            )}
          </div>
          {latestCompletedTask ? (
            <div className="shrink-0 border-t border-slate-100 pt-3 text-xs text-slate-500 lg:max-w-56 lg:border-l lg:border-t-0 lg:pl-5 lg:pt-0">
              <p className="font-medium text-slate-700">最近完成</p>
              <p className="mt-1 line-clamp-2 leading-5">{latestCompletedTask.title}</p>
              {latestCompletedTask.completedAt ? (
                <p className="mt-1 text-slate-400">
                  {formatDateTime(latestCompletedTask.completedAt, timezone)}
                </p>
              ) : null}
            </div>
          ) : null}
        </div>
      </section>

      <nav
        aria-label="项目分区"
        className="sticky top-14 z-10 -mx-1 flex items-center gap-1 overflow-x-auto rounded-xl border border-slate-200 bg-white/95 px-1.5 py-1.5 shadow-sm backdrop-blur md:top-2"
      >
        <span className="hidden shrink-0 px-2 text-[11px] font-semibold uppercase tracking-[0.16em] text-slate-400 sm:inline">
          跳转
        </span>
        {projectSections.map((section) => (
          <a
            key={section.id}
            href={`#${section.id}`}
            className="inline-flex shrink-0 items-center rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-600 transition-colors hover:bg-slate-100 hover:text-slate-950 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2"
          >
            {section.label}
          </a>
        ))}
      </nav>

      <section aria-label="项目统计" className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        {statsQuery.isPending ? (
          Array.from({ length: 4 }, (_, index) => <LoadingState key={index} />)
        ) : statsQuery.isError ? (
          <div className="sm:col-span-2 xl:col-span-4">
            <ErrorState
              message={errorMessage(statsQuery.error)}
              onRetry={() => void statsQuery.refetch()}
            />
          </div>
        ) : (
          <>
            <MetricCard
              label="本周学习时长"
              value={formatMinutes(stats?.week.totalMinutes ?? 0)}
            />
            <MetricCard
              label="近 30 天学习时长"
              value={formatMinutes(stats?.last30Days.totalMinutes ?? 0)}
            />
            <MetricCard
              label="本周计划完成率"
              value={formatPlanPercent(stats?.week.planCompletion.percent ?? null)}
              hint={
                stats && stats.week.planCompletion.planned > 0
                  ? `${stats.week.planCompletion.done} / ${stats.week.planCompletion.planned} 项完成`
                  : "本周还没有计划项"
              }
            />
            <MetricCard
              label="近 7 天活跃天数"
              value={`${stats?.activeDays7 ?? 0} 天`}
            />
          </>
        )}
      </section>

      {subprojects.length > 0 ? (
        <section className="space-y-3">
          <div>
            <h2 className="text-lg font-semibold text-slate-950">子项目</h2>
            <p className="mt-0.5 text-sm text-slate-500">
              当前项目包含的独立学习项目。
            </p>
          </div>
          <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
            {subprojects.map((child) => (
              <Link
                key={child.id}
                to={`/projects/${child.id}`}
                className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm transition-colors hover:border-emerald-300"
              >
                <div className="flex flex-wrap items-center gap-2">
                  <h3 className="break-words text-sm font-semibold text-slate-950">
                    {child.name}
                  </h3>
                  <ProjectStatusBadge status={child.status} />
                </div>
                <p className="mt-1 text-xs text-slate-500">
                  {projectTypeLabels[child.projectType]}
                  {child.isRequired ? " · 必需" : " · 可选"}
                </p>
                {child.description ? (
                  <p className="mt-2 line-clamp-2 text-xs leading-5 text-slate-500">
                    {child.description}
                  </p>
                ) : null}
                <div className="mt-3">
                  <ProgressBar percent={null} />
                  <p className="mt-1 text-xs text-slate-400">
                    点击查看子项目目标与进度
                  </p>
                </div>
              </Link>
            ))}
          </div>
        </section>
      ) : null}

      <section
        id="project-stages"
        className="scroll-mt-32 space-y-3 md:scroll-mt-20"
      >
        <div className="flex flex-wrap items-end justify-between gap-3">
          <div>
            <h2 className="text-lg font-semibold text-slate-950">阶段</h2>
            <p className="mt-0.5 text-sm text-slate-500">
              阶段把目标分组；阶段进度按其中必需目标的权重计算。
            </p>
          </div>
          <button
            type="button"
            onClick={() => setStageDialog({})}
            className={secondaryButtonClass}
          >
            新建阶段
          </button>
        </div>
        {orderedStages.length === 0 ? (
          <EmptyState
            title="还没有阶段"
            description="长期目标通常按阶段推进；不设置阶段也可以直接创建目标。"
            action={
              <button
                type="button"
                onClick={() => setStageDialog({})}
                className={secondaryButtonClass}
              >
                新建阶段
              </button>
            }
          />
        ) : (
          <div className="grid gap-3 xl:grid-cols-2">
            {orderedStages.map((stage) => (
              <StageCard
                key={stage.id}
                stage={stage}
                goalCount={goals.filter((goal) => goal.stageId === stage.id).length}
                onEdit={(selected) => setStageDialog({ stage: selected })}
                onAddGoal={(selected) =>
                  setGoalDialog({ defaultStageId: selected.id })
                }
              />
            ))}
          </div>
        )}
      </section>

      <section
        id="project-goals"
        className="scroll-mt-32 space-y-3 md:scroll-mt-20"
      >
        <div className="flex flex-wrap items-end justify-between gap-3">
          <div>
            <h2 className="text-lg font-semibold text-slate-950">目标</h2>
            <p className="mt-0.5 text-sm text-slate-500">
              支持子目标、六类判定标准、权重与完成收口；未知标准不计入平均。
            </p>
          </div>
          <button
            type="button"
            onClick={() => setGoalDialog({})}
            className={primaryButtonClass}
          >
            新建目标
          </button>
        </div>
        {rootGoals.length === 0 ? (
          <EmptyState
            title="还没有目标"
            description="先定一个可衡量的目标，再把任务关联到它。"
            action={
              <button
                type="button"
                onClick={() => setGoalDialog({})}
                className={primaryButtonClass}
              >
                新建目标
              </button>
            }
          />
        ) : (
          <div className="space-y-3">{rootGoals.map((goal) => renderGoal(goal, 0))}</div>
        )}
      </section>

      <section
        id="project-tasks"
        className="scroll-mt-32 space-y-3 md:scroll-mt-20"
      >
        <div className="flex flex-wrap items-end justify-between gap-3">
          <div>
            <h2 className="text-lg font-semibold text-slate-950">任务</h2>
            <p className="mt-0.5 text-sm text-slate-500">
              任务只记录完成 / 未完成；完成状态通过计划项推进；支持估时、依赖、拆分与专注。
            </p>
          </div>
          <button
            type="button"
            onClick={() => setTaskDialog({})}
            className={primaryButtonClass}
          >
            新建任务
          </button>
        </div>
        {orderedTasks.length === 0 ? (
          <EmptyState
            title="还没有任务"
            description="把目标拆成能在一次学习中完成的任务，然后加入今日计划。"
            action={
              <button
                type="button"
                onClick={() => setTaskDialog({})}
                className={primaryButtonClass}
              >
                新建任务
              </button>
            }
          />
        ) : (
          <ul className="space-y-3">
            {orderedTasks.map((task) => (
              <ProjectTaskRow
                key={task.id}
                task={task}
                goalTitle={
                  task.goalId ? (goalTitles.get(task.goalId) ?? null) : null
                }
                planned={plannedTaskIds.has(task.id)}
                pending={addToPlan.isPending && addToPlan.variables === task.id}
                dependencyTitles={task.dependsOnTaskIds.map(
                  (taskId) => taskTitles.get(taskId) ?? taskId,
                )}
                onEdit={(selected) => setTaskDialog({ task: selected })}
                onAddToPlan={handleAddToPlan}
                onSplit={(selected) => setSplitTask(selected)}
              />
            ))}
          </ul>
        )}
      </section>

      <div id="project-mastery" className="scroll-mt-32 md:scroll-mt-20">
        <ProjectMasterySection projectId={projectId} goals={goals} />
      </div>

      <div
        id="project-insights"
        className="grid scroll-mt-32 gap-6 md:scroll-mt-20 xl:grid-cols-2"
      >
        <ProjectPrivacySection projectId={projectId} />
        <ProjectReportsSection projectId={projectId} />
      </div>

      <div id="project-ai" className="scroll-mt-32 space-y-6 md:scroll-mt-20">
        <GoalAiEvaluations projectId={projectId} goals={goals} />
        <ProjectAiControls projectId={projectId} />
      </div>

      <ProjectEditDialog
        open={editOpen}
        project={project}
        onClose={() => setEditOpen(false)}
      />
      <GoalDialog
        open={goalDialog !== null}
        projectId={projectId}
        goals={goals}
        stages={stages}
        goal={goalDialog?.goal}
        defaultParentGoalId={goalDialog?.defaultParentGoalId}
        defaultStageId={goalDialog?.defaultStageId}
        onClose={() => setGoalDialog(null)}
      />
      <TaskDialog
        open={taskDialog !== null}
        projectId={projectId}
        goals={goals}
        tasks={tasks}
        task={taskDialog?.task}
        defaultGoalId={taskDialog?.defaultGoalId}
        onClose={() => setTaskDialog(null)}
      />
      <StageDialog
        open={stageDialog !== null}
        projectId={projectId}
        stage={stageDialog?.stage}
        onClose={() => setStageDialog(null)}
      />
      {splitTask ? (
        <TaskSplitDialog
          open
          projectId={projectId}
          task={splitTask}
          onClose={() => setSplitTask(null)}
        />
      ) : null}
      <ProjectCreateDialog
        open={createSubOpen}
        fixedParentProjectId={projectId}
        onClose={() => setCreateSubOpen(false)}
      />
      <TemplateEditorDialog
        open={templateOpen}
        sourceProjectId={projectId}
        sourceProjectName={project.name}
        onClose={() => setTemplateOpen(false)}
      />
    </div>
  );
}
