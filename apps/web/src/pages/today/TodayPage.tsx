import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import { FocusPanel } from "../../features/focus/FocusPanel";
import { startFocus, type FocusMode } from "../../features/focus/api";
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
  badgeClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
  smallDangerButtonClass,
} from "../../shared/ui/styles";
import { AddPlanDialog } from "./AddPlanDialog";

function formatPercent(percent: number | null): string {
  return percent === null ? "—" : `${percent}%`;
}

function planStatusLabel(status: PlanItem["status"]): string {
  if (status === "done") return "已完成";
  if (status === "cancelled") return "已取消";
  return "待完成";
}

export function TodayPage() {
  const { user, currentLearningDate } = useAuth();
  const queryClient = useQueryClient();
  const today = currentLearningDate ?? "";
  const [arrangeOpen, setArrangeOpen] = useState(false);
  const [planError, setPlanError] = useState<string | null>(null);
  const [focusError, setFocusError] = useState<string | null>(null);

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
    mutationFn: async (input: {
      kind: "complete" | "postpone" | "cancel";
      item: PlanItem;
      targetDate?: string;
    }) => {
      if (input.kind === "complete") {
        await completePlanItem(input.item.id);
      } else if (input.kind === "postpone") {
        await updatePlanItem(
          input.item.id,
          input.targetDate ?? addDays(today, 1),
        );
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

  const focusStart = useMutation({
    mutationFn: (input: { taskId: string; mode: FocusMode }) =>
      startFocus(input.taskId, input.mode),
    onSuccess: async () => {
      setFocusError(null);
      await queryClient.invalidateQueries({ queryKey: ["focus"] });
    },
    onError: (caught) => setFocusError(errorMessage(caught)),
  });

  if (!today) {
    return <LoadingState label="正在确定当前学习日…" />;
  }

  const items = planQuery.data?.items ?? [];
  const overdueItems = planQuery.data?.overdueItems ?? [];
  const capacity = planQuery.data?.capacity;
  const archive = archiveQuery.data;
  const entryCount =
    archive?.sections.reduce((sum, section) => sum + section.entries.length, 0) ??
    0;

  function renderPlanItem(item: PlanItem, overdue = false) {
    const pending =
      planAction.isPending && planAction.variables?.item.id === item.id;
    const focusPending =
      focusStart.isPending &&
      focusStart.variables?.taskId === item.task.id;
    const done = item.status === "done";
    const planned = item.status === "planned";
    const blocked = !done && !item.dependenciesMet;

    return (
      <li
        key={item.id}
        className="flex flex-col gap-3 rounded-xl border border-slate-200 px-4 py-3 sm:flex-row sm:items-start sm:justify-between"
      >
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              {item.project.name}
            </span>
            <p
              className={`text-sm font-medium ${
                done ? "text-slate-400 line-through" : "text-slate-900"
              }`}
            >
              {item.task.title}
            </p>
            {overdue || item.overdue ? (
              <span className={`${badgeClass} bg-rose-50 text-rose-700`}>
                逾期
              </span>
            ) : null}
            {blocked ? (
              <span className={`${badgeClass} bg-amber-50 text-amber-800`}>
                依赖未完成
              </span>
            ) : null}
            <span
              className={`text-xs ${
                done
                  ? "text-emerald-700"
                  : item.status === "cancelled"
                    ? "text-slate-400"
                    : "text-amber-700"
              }`}
            >
              {done
                ? `已完成${formatTime(item.completedAt ?? item.updatedAt, user?.timezone ?? "UTC")}`
                : planStatusLabel(item.status)}
            </span>
          </div>
          <p className="mt-1.5 text-xs text-slate-500">
            {overdue ? `原计划 ${item.plannedFor} · ` : ""}
            估时
            {item.task.estimatedMinutes != null
              ? ` ${item.task.estimatedMinutes} 分钟`
              : "未设置"}
            {item.task.bufferMinutes > 0
              ? ` + 缓冲 ${item.task.bufferMinutes} 分钟`
              : ""}
            {item.task.priority != null
              ? ` · P${item.task.priority}`
              : ` · 优先级 P${item.task.effectivePriority}`}
            {item.task.dependsOnTaskIds.length > 0
              ? ` · 前置任务 ${item.task.dependsOnTaskIds.length} 项`
              : ""}
          </p>
          {blocked ? (
            <p className="mt-1.5 text-xs text-amber-700">
              需要先完成该任务的前置任务，才能完成这项计划。
            </p>
          ) : null}
        </div>
        {planned ? (
          <div className="flex shrink-0 flex-wrap items-center gap-2 sm:justify-end">
            <button
              type="button"
              disabled={pending || focusPending || blocked}
              title={blocked ? "请先完成前置任务" : undefined}
              onClick={() =>
                planAction.mutate({ kind: "complete", item })
              }
              className={primaryButtonClass}
            >
              {pending &&
              planAction.variables?.kind === "complete"
                ? "处理中…"
                : "完成"}
            </button>
            <button
              type="button"
              disabled={focusPending}
              onClick={() => {
                setFocusError(null);
                focusStart.mutate({ taskId: item.task.id, mode: "timer" });
              }}
              className={smallButtonClass}
            >
              {focusPending && focusStart.variables?.mode === "timer"
                ? "开始中…"
                : "计时"}
            </button>
            <button
              type="button"
              disabled={focusPending}
              onClick={() => {
                setFocusError(null);
                focusStart.mutate({ taskId: item.task.id, mode: "pomodoro" });
              }}
              className={smallButtonClass}
            >
              {focusPending && focusStart.variables?.mode === "pomodoro"
                ? "开始中…"
                : "番茄"}
            </button>
            {overdue ? (
              <button
                type="button"
                disabled={pending}
                onClick={() =>
                  planAction.mutate({
                    kind: "postpone",
                    item,
                    targetDate: today,
                  })
                }
                className={smallButtonClass}
              >
                移到今天
              </button>
            ) : (
              <button
                type="button"
                disabled={pending}
                onClick={() =>
                  planAction.mutate({ kind: "postpone", item })
                }
                className={smallButtonClass}
              >
                顺延到次日
              </button>
            )}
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
            <Link to="/templates" className={secondaryButtonClass}>
              模板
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

      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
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

          {capacity ? (
            <div className="mt-4 rounded-xl border border-slate-200 bg-slate-50/70 px-4 py-3">
              {capacity.configured ? (
                <>
                  <p className="text-sm font-medium text-slate-800">
                    今日容量：可用 {capacity.availableMinutes} 分钟 · 已安排{" "}
                    {capacity.plannedMinutes} 分钟 ·{" "}
                    {capacity.overloaded
                      ? `超出 ${Math.abs(capacity.remainingMinutes)} 分钟`
                      : `剩余 ${capacity.remainingMinutes} 分钟`}
                  </p>
                  <div className="mt-2 h-1.5 overflow-hidden rounded-full bg-slate-200">
                    <div
                      className={`h-full rounded-full ${
                        capacity.overloaded ? "bg-rose-500" : "bg-emerald-500"
                      }`}
                      style={{
                        width: `${Math.min(
                          100,
                          capacity.availableMinutes === 0
                            ? 100
                            : (capacity.plannedMinutes /
                                capacity.availableMinutes) *
                                100,
                        )}%`,
                      }}
                    />
                  </div>
                  {capacity.overloaded ? (
                    <p className="mt-2 text-xs text-rose-700">
                      今日安排已超过可用时间；这只是一个提示，不会阻止继续安排。
                    </p>
                  ) : null}
                </>
              ) : (
                <p className="text-sm text-slate-600">
                  尚未设置每周可用时间。
                  <Link
                    to="/settings"
                    className="ml-1 font-medium text-emerald-700 hover:underline"
                  >
                    去设置可用时间 →
                  </Link>
                </p>
              )}
            </div>
          ) : null}

          {planQuery.data?.reviewLoad ? (
            <div className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-sky-200 bg-sky-50/70 px-4 py-3">
              <p className="text-sm text-slate-700">
                今日复习包：到期 {planQuery.data.reviewLoad.due} 张 · 逾期{" "}
                {planQuery.data.reviewLoad.overdue} 张 · 可学新卡{" "}
                {planQuery.data.reviewLoad.newAvailable} 张 · 预计{" "}
                {planQuery.data.reviewLoad.estimatedMinutes} 分钟
              </p>
              <Link to="/practice" className="text-sm font-medium text-sky-700 hover:underline">
                去复习 →
              </Link>
            </div>
          ) : null}

          <div className="mt-4 space-y-3">
            {planError ? <Alert>{planError}</Alert> : null}
            {focusError ? <Alert>{focusError}</Alert> : null}
            {planQuery.isPending ? (
              <LoadingState label="加载今日计划…" />
            ) : planQuery.isError ? (
              <ErrorState message={errorMessage(planQuery.error)} onRetry={() => void planQuery.refetch()} />
            ) : items.length === 0 && overdueItems.length === 0 ? (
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
              <>
                {items.length > 0 ? (
                  <ul className="space-y-3">
                    {items.map((item) => renderPlanItem(item))}
                  </ul>
                ) : (
                  <EmptyState
                    title="今天还没有安排"
                    description="可以在下方处理逾期计划，或现在安排一个新任务。"
                  />
                )}

                {overdueItems.length > 0 ? (
                  <div className="space-y-3 border-t border-slate-200 pt-4">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <h3 className="text-sm font-semibold text-slate-900">
                        逾期未完成
                      </h3>
                      <span className="text-xs text-slate-500">
                        共 {overdueItems.length} 项
                      </span>
                    </div>
                    <ul className="space-y-3">
                      {overdueItems.map((item) =>
                        renderPlanItem(item, true),
                      )}
                    </ul>
                  </div>
                ) : null}
              </>
            )}
          </div>
        </section>

        <div className="space-y-6">
          <FocusPanel />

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
            <p className="mt-2 text-xs leading-5 text-slate-500">
              依赖未完成的任务不能勾选完成；容量只做提示。专注计时完成会写入一条学习记录。
            </p>
            <div className="mt-4 grid gap-2 text-sm">
              <Link to="/stats" className="font-medium text-emerald-700 hover:underline">
                查看全部统计 →
              </Link>
              <Link to="/projects" className="font-medium text-emerald-700 hover:underline">
                管理项目与目标 →
              </Link>
              <Link to="/search" className="font-medium text-emerald-700 hover:underline">
                搜索全部内容 →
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
