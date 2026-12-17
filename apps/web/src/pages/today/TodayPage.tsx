import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import {
  cancelPlanItem,
  completePlanItem,
  getPlan,
  updatePlanItem,
  type PlanItem,
} from "../../features/planning/api";
import { getArchive } from "../../features/records/api";
import { getOverviewStats } from "../../features/stats/api";
import { addDays, formatMinutes, formatTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { MetricCard } from "../../shared/ui/MetricCard";
import { PageHeader } from "../../shared/ui/PageHeader";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
  smallDangerButtonClass,
} from "../../shared/ui/styles";
import { AddPlanDialog } from "./AddPlanDialog";

function formatPercent(percent: number | null): string {
  return percent === null ? "—" : `${percent}%`;
}

export function TodayPage() {
  const { user, currentLearningDate } = useAuth();
  const queryClient = useQueryClient();
  const today = currentLearningDate ?? "";
  const [arrangeOpen, setArrangeOpen] = useState(false);
  const [planError, setPlanError] = useState<string | null>(null);

  const statsQuery = useQuery({
    queryKey: ["stats", "overview"],
    queryFn: getOverviewStats,
    enabled: Boolean(today),
  });
  const planQuery = useQuery({
    queryKey: ["plan", today],
    queryFn: () => getPlan({ date: today }),
    enabled: Boolean(today),
  });
  const archiveQuery = useQuery({
    queryKey: ["archive", today],
    queryFn: () => getArchive(today),
    enabled: Boolean(today),
  });

  const planAction = useMutation({
    mutationFn: async (input: { kind: "complete" | "postpone" | "cancel"; item: PlanItem }) => {
      if (input.kind === "complete") {
        await completePlanItem(input.item.id);
      } else if (input.kind === "postpone") {
        await updatePlanItem(input.item.id, addDays(today, 1));
      } else {
        await cancelPlanItem(input.item.id);
      }
    },
    onSuccess: async () => {
      setPlanError(null);
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["plan"] }),
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["project"] }),
        queryClient.invalidateQueries({ queryKey: ["projectStats"] }),
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
      ]);
    },
    onError: (caught) => setPlanError(errorMessage(caught)),
  });

  if (!today) {
    return <LoadingState label="正在确定当前学习日…" />;
  }

  const items = planQuery.data?.items ?? [];
  const archive = archiveQuery.data;
  const entryCount = archive?.sections.reduce((sum, section) => sum + section.entries.length, 0) ?? 0;

  function renderPlanItem(item: PlanItem) {
    const pending = planAction.isPending && planAction.variables?.item.id === item.id;
    const done = item.status === "done";

    return (
      <li
        key={item.id}
        className="flex flex-col gap-3 rounded-xl border border-slate-200 px-4 py-3 sm:flex-row sm:items-center sm:justify-between"
      >
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-600">
              {item.project.name}
            </span>
            <p
              className={`text-sm font-medium ${
                done ? "text-slate-400 line-through" : "text-slate-900"
              }`}
            >
              {item.task.title}
            </p>
            {done ? (
              <span className="text-xs text-emerald-700">
                已完成{formatTime(item.completedAt ?? item.updatedAt, user?.timezone ?? "UTC")}
              </span>
            ) : (
              <span className="text-xs text-amber-700">待完成</span>
            )}
          </div>
        </div>
        {!done ? (
          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              disabled={pending}
              onClick={() => planAction.mutate({ kind: "complete", item })}
              className={primaryButtonClass}
            >
              {pending ? "处理中…" : "完成"}
            </button>
            <button
              type="button"
              disabled={pending}
              onClick={() => planAction.mutate({ kind: "postpone", item })}
              className={smallButtonClass}
            >
              顺延到次日
            </button>
            <button
              type="button"
              disabled={pending}
              onClick={() => planAction.mutate({ kind: "cancel", item })}
              className={smallDangerButtonClass}
            >
              取消安排
            </button>
          </div>
        ) : null}
      </li>
    );
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="今日"
        description={
          user
            ? `${user.displayName}，当前学习日为 ${today}（${user.timezone}）。`
            : undefined
        }
        actions={
          <>
            <Link to="/records/new" className={primaryButtonClass}>
              记一笔
            </Link>
            <Link to="/projects" className={secondaryButtonClass}>
              项目
            </Link>
          </>
        }
      />

      {statsQuery.isPending ? (
        <div className="grid gap-4 sm:grid-cols-3">
          <LoadingState /><LoadingState /><LoadingState />
        </div>
      ) : statsQuery.isError ? (
        <ErrorState message={errorMessage(statsQuery.error)} onRetry={() => void statsQuery.refetch()} />
      ) : (
        <section className="grid gap-4 sm:grid-cols-3">
          <MetricCard label="本周学习时长" value={formatMinutes(statsQuery.data.week.totalMinutes)} />
          <MetricCard
            label="本周计划完成率"
            value={formatPercent(statsQuery.data.week.planCompletion.percent)}
            hint={
              statsQuery.data.week.planCompletion.planned > 0
                ? `${statsQuery.data.week.planCompletion.done} / ${statsQuery.data.week.planCompletion.planned} 项完成`
                : "本周还没有计划项"
            }
          />
          <MetricCard label="近 7 天活跃天数" value={`${statsQuery.data.activeDays7} 天`} />
        </section>
      )}

      <div className="grid gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
        <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 className="text-lg font-semibold text-slate-950">今日计划</h2>
              <p className="mt-0.5 text-sm text-slate-500">{today}</p>
            </div>
            <button
              type="button"
              onClick={() => setArrangeOpen(true)}
              className={secondaryButtonClass}
            >
              安排任务
            </button>
          </div>

          <div className="mt-4 space-y-3">
            {planError ? <Alert>{planError}</Alert> : null}
            {planQuery.isPending ? (
              <LoadingState label="加载今日计划…" />
            ) : planQuery.isError ? (
              <ErrorState message={errorMessage(planQuery.error)} onRetry={() => void planQuery.refetch()} />
            ) : items.length === 0 ? (
              <EmptyState
                title="还没有今日计划"
                description="从项目里选一个未完成任务，把它安排到今天。"
                action={
                  <button
                    type="button"
                    onClick={() => setArrangeOpen(true)}
                    className={primaryButtonClass}
                  >
                    安排任务
                  </button>
                }
              />
            ) : (
              <ul className="space-y-3">{items.map(renderPlanItem)}</ul>
            )}
          </div>
        </section>

        <div className="space-y-6">
          <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
            <h2 className="text-lg font-semibold text-slate-950">今日记录</h2>
            {archiveQuery.isPending ? (
              <div className="mt-4"><LoadingState label="加载今日记录…" /></div>
            ) : archiveQuery.isError ? (
              <div className="mt-4">
                <ErrorState message={errorMessage(archiveQuery.error)} onRetry={() => void archiveQuery.refetch()} />
              </div>
            ) : (
              <>
                <p className="mt-4 text-3xl font-semibold tracking-tight text-slate-950">
                  {formatMinutes(archive?.totalMinutes ?? 0)}
                </p>
                <p className="mt-1 text-sm text-slate-500">
                  {entryCount} 条内容 · 已按项目归档
                </p>
                <div className="mt-4 flex flex-wrap gap-2">
                  <Link to={`/archives/${today}`} className={primaryButtonClass}>
                    查看今日档案
                  </Link>
                  <Link to="/records/new" className={secondaryButtonClass}>
                    记一笔
                  </Link>
                </div>
              </>
            )}
          </section>

          <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
            <h2 className="text-lg font-semibold text-slate-950">今日提示</h2>
            <p className="mt-2 text-sm leading-6 text-slate-600">
              学习日以账户时区 {user?.timezone ?? "—"} 的 04:00 为分界；当前学习日由服务端返回，不会随设备时区变化。
            </p>
            <div className="mt-4 grid gap-2 text-sm">
              <Link to="/stats" className="font-medium text-emerald-700 hover:underline">
                查看全部统计 →
              </Link>
              <Link to="/projects" className="font-medium text-emerald-700 hover:underline">
                管理项目与目标 →
              </Link>
            </div>
          </section>
        </div>
      </div>

      <AddPlanDialog
        open={arrangeOpen}
        today={today}
        onClose={() => setArrangeOpen(false)}
      />
    </div>
  );
}
