import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "react-router-dom";

import { useAuth } from "../auth/AuthProvider";
import { startFocus, type FocusMode } from "../focus/api";
import { EntityTags } from "../tags/EntityTags";
import { formatDateTime, formatMinutes } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { ProgressBar } from "../../shared/ui/StatusBadge";
import { badgeClass, smallButtonClass } from "../../shared/ui/styles";
import type { Task } from "./api";
import { effectivePriorityLabel } from "./labels";

export function ProjectTaskRow({
  task,
  goalTitle,
  planned,
  pending,
  dependencyTitles,
  onEdit,
  onAddToPlan,
  onSplit,
}: {
  task: Task;
  goalTitle: string | null;
  planned: boolean;
  pending: boolean;
  dependencyTitles?: string[];
  onEdit: (task: Task) => void;
  onAddToPlan: (task: Task) => void;
  onSplit: (task: Task) => void;
}) {
  const { user } = useAuth();
  const timezone = user?.timezone ?? "UTC";
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const completed = Boolean(task.completedAt);
  const [error, setError] = useState<string | null>(null);

  const focusMutation = useMutation({
    mutationFn: (mode: FocusMode) => startFocus(task.id, mode),
    onSuccess: async () => {
      setError(null);
      await queryClient.invalidateQueries({ queryKey: ["focus"] });
      navigate("/");
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  const canSplit = !completed && !task.splitAt && task.actualMinutes === 0;
  const estimatedLabel =
    task.estimatedMinutes != null
      ? `${formatMinutes(task.estimatedMinutes)}${
          task.bufferMinutes > 0 ? ` + 缓冲 ${task.bufferMinutes} 分钟` : ""
        }`
      : "未估时";

  return (
    <li className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
      <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <p
              className={`text-sm font-medium ${
                completed
                  ? "text-slate-400 line-through"
                  : "text-slate-950"
              }`}
            >
              {task.title}
            </p>
            {completed ? (
              <span className={`${badgeClass} bg-emerald-100 text-emerald-800`}>
                已完成
              </span>
            ) : (
              <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
                待完成
              </span>
            )}
            {planned && !completed ? (
              <span className={`${badgeClass} bg-sky-100 text-sky-800`}>
                已安排今日
              </span>
            ) : null}
            {task.splitAt ? (
              <span className={`${badgeClass} bg-violet-100 text-violet-800`}>
                已拆分
              </span>
            ) : null}
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              {task.isRequired ? "必需" : "可选"}
            </span>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              权重 {task.weight}
            </span>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              {effectivePriorityLabel(task.effectivePriority, task.priority)}
            </span>
          </div>
          <p className="mt-1 text-xs text-slate-500">
            {goalTitle ? `目标：${goalTitle}` : "未归属目标"}
            {task.completedAt
              ? ` · 完成于 ${formatDateTime(task.completedAt, timezone)}`
              : ""}
          </p>
          {task.notes ? (
            <p className="mt-2 whitespace-pre-wrap text-xs leading-5 text-slate-500">
              {task.notes}
            </p>
          ) : null}
          <div className="mt-2 flex flex-wrap items-center gap-2 text-xs text-slate-500">
            <span>估时 {estimatedLabel}</span>
            {task.actualMinutes > 0 ? (
              <span> · 已专注 {formatMinutes(task.actualMinutes)}</span>
            ) : null}
          </div>
          {dependencyTitles && dependencyTitles.length > 0 ? (
            <p className="mt-1 text-xs text-amber-700">
              前置任务：{dependencyTitles.join("、")}
            </p>
          ) : null}
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => onEdit(task)}
            className={smallButtonClass}
          >
            编辑
          </button>
          {!completed ? (
            <>
              <button
                type="button"
                disabled={planned || pending}
                onClick={() => onAddToPlan(task)}
                className={smallButtonClass}
              >
                {planned ? "已安排今日" : pending ? "安排中…" : "加入今日计划"}
              </button>
              <button
                type="button"
                onClick={() => {
                  setError(null);
                  focusMutation.mutate("timer");
                }}
                disabled={focusMutation.isPending}
                className={smallButtonClass}
              >
                {focusMutation.isPending && focusMutation.variables === "timer"
                  ? "启动中…"
                  : "计时"}
              </button>
              <button
                type="button"
                onClick={() => {
                  setError(null);
                  focusMutation.mutate("pomodoro");
                }}
                disabled={focusMutation.isPending}
                className={smallButtonClass}
              >
                {focusMutation.isPending &&
                focusMutation.variables === "pomodoro"
                  ? "启动中…"
                  : "番茄"}
              </button>
              {canSplit ? (
                <button
                  type="button"
                  onClick={() => onSplit(task)}
                  className={smallButtonClass}
                >
                  拆分
                </button>
              ) : null}
            </>
          ) : null}
        </div>
      </div>

      <div className="mt-3 space-y-2">
        <ProgressBar percent={completed ? 100 : 0} tone={completed ? "emerald" : "sky"} />
        <p className="text-xs text-slate-400">
          {completed
            ? "任务已完成"
            : "任务只记录完成 / 未完成；完成后会更新目标进度。"}
        </p>
      </div>

      <div className="mt-3">
        <EntityTags
          entityType="task"
          entityId={task.id}
          projectId={task.projectId}
          canEdit={!completed}
        />
      </div>

      {error ? (
        <p
          role="alert"
          className="mt-3 rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-xs text-rose-800"
        >
          {error}
        </p>
      ) : null}
    </li>
  );
}
