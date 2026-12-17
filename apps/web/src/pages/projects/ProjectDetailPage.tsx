import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useParams } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import { createPlanItem, getPlan } from "../../features/planning/api";
import {
  getProject,
  updateProject,
  type Goal,
  type Task,
} from "../../features/projects/api";
import { GoalDialog } from "../../features/projects/GoalDialog";
import { ProjectEditDialog } from "../../features/projects/ProjectEditDialog";
import { ProjectGoalCard } from "../../features/projects/ProjectGoalCard";
import { ProjectHeader } from "../../features/projects/ProjectHeader";
import { ProjectTaskRow } from "../../features/projects/ProjectTaskRow";
import { TaskDialog } from "../../features/projects/TaskDialog";
import { getProjectStats } from "../../features/stats/api";
import { formatMinutes } from "../../shared/lib/date";
import { errorMessage, notFoundMessage } from "../../shared/lib/errors";
import { MetricCard } from "../../shared/ui/MetricCard";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
} from "../../shared/ui/styles";

function formatPercent(percent: number | null): string {
  return percent === null ? "—" : `${percent}%`;
}

export function ProjectDetailPage() {
  const { projectId = "" } = useParams();
  const { currentLearningDate } = useAuth();
  const queryClient = useQueryClient();
  const today = currentLearningDate ?? "";

  const [editOpen, setEditOpen] = useState(false);
  const [goalDialog, setGoalDialog] = useState<{ goal?: Goal } | null>(null);
  const [taskDialog, setTaskDialog] = useState<{ task?: Task } | null>(null);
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

  async function invalidateProject() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["projects"] }),
      queryClient.invalidateQueries({ queryKey: ["project", projectId] }),
      queryClient.invalidateQueries({ queryKey: ["projectStats", projectId] }),
      queryClient.invalidateQueries({ queryKey: ["plan"] }),
      queryClient.invalidateQueries({ queryKey: ["stats"] }),
    ]);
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
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["plan"] }),
        queryClient.invalidateQueries({ queryKey: ["projectStats", projectId] }),
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
      ]);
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

  const { project, goals, tasks } = projectQuery.data;
  const goalTitles = new Map(goals.map((goal) => [goal.id, goal.title]));
  const plannedTaskIds = new Set(
    (planQuery.data?.items ?? [])
      .filter((item) => item.status === "planned")
      .map((item) => item.task.id),
  );
  const stats = statsQuery.data;

  function handleAddToPlan(task: Task) {
    if (!today) {
      setActionError("尚未取得当前学习日，请稍后重试。");
      return;
    }
    setActionError(null);
    addToPlan.mutate(task.id);
  }

  return (
    <div className="space-y-6">
      <ProjectHeader
        project={project}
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
          </>
        }
      />

      {actionError ? <Alert>{actionError}</Alert> : null}
      {planQuery.isError ? (
        <Alert tone="info">今日计划未加载成功，安排按钮仍可重试；请稍后刷新。</Alert>
      ) : null}

      <section className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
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
            <MetricCard label="本周学习时长" value={formatMinutes(stats?.week.totalMinutes ?? 0)} />
            <MetricCard label="近 30 天学习时长" value={formatMinutes(stats?.last30Days.totalMinutes ?? 0)} />
            <MetricCard
              label="本周计划完成率"
              value={formatPercent(stats?.week.planCompletion.percent ?? null)}
              hint={
                stats && stats.week.planCompletion.planned > 0
                  ? `${stats.week.planCompletion.done} / ${stats.week.planCompletion.planned} 项完成`
                  : "本周还没有计划项"
              }
            />
            <MetricCard label="近 7 天活跃天数" value={`${stats?.activeDays7 ?? 0} 天`} />
          </>
        )}
      </section>

      <section className="space-y-3">
        <div className="flex flex-wrap items-end justify-between gap-3">
          <div>
            <h2 className="text-lg font-semibold text-slate-950">目标</h2>
            <p className="mt-0.5 text-sm text-slate-500">
              目标进度按任务完成数自动计算，或使用手动百分比。
            </p>
          </div>
          <button type="button" onClick={() => setGoalDialog({})} className={primaryButtonClass}>
            新建目标
          </button>
        </div>
        {goals.length === 0 ? (
          <EmptyState
            title="还没有目标"
            description="先定一个可衡量的目标，再把任务关联到它。"
            action={
              <button type="button" onClick={() => setGoalDialog({})} className={primaryButtonClass}>
                新建目标
              </button>
            }
          />
        ) : (
          <div className="grid gap-3 xl:grid-cols-2">
            {goals.map((goal) => (
              <ProjectGoalCard
                key={goal.id}
                goal={goal}
                onEdit={(selected) => setGoalDialog({ goal: selected })}
              />
            ))}
          </div>
        )}
      </section>

      <section className="space-y-3">
        <div className="flex flex-wrap items-end justify-between gap-3">
          <div>
            <h2 className="text-lg font-semibold text-slate-950">任务</h2>
            <p className="mt-0.5 text-sm text-slate-500">
              完成状态只通过今日计划完成；任务本身不提供直接删除。
            </p>
          </div>
          <button type="button" onClick={() => setTaskDialog({})} className={primaryButtonClass}>
            新建任务
          </button>
        </div>
        {tasks.length === 0 ? (
          <EmptyState
            title="还没有任务"
            description="把目标拆成能在一次学习中完成的任务，然后加入今日计划。"
            action={
              <button type="button" onClick={() => setTaskDialog({})} className={primaryButtonClass}>
                新建任务
              </button>
            }
          />
        ) : (
          <ul className="space-y-3">
            {tasks.map((task) => (
              <ProjectTaskRow
                key={task.id}
                task={task}
                goalTitle={task.goalId ? (goalTitles.get(task.goalId) ?? null) : null}
                planned={plannedTaskIds.has(task.id)}
                pending={addToPlan.isPending && addToPlan.variables === task.id}
                onEdit={(selected) => setTaskDialog({ task: selected })}
                onAddToPlan={handleAddToPlan}
              />
            ))}
          </ul>
        )}
      </section>

      <ProjectEditDialog
        open={editOpen}
        project={project}
        onClose={() => setEditOpen(false)}
      />
      <GoalDialog
        open={goalDialog !== null}
        projectId={projectId}
        goal={goalDialog?.goal}
        onClose={() => setGoalDialog(null)}
      />
      <TaskDialog
        open={taskDialog !== null}
        projectId={projectId}
        goals={goals}
        task={taskDialog?.task}
        onClose={() => setTaskDialog(null)}
      />
    </div>
  );
}
