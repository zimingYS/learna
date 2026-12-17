import { useAuth } from "../auth/AuthProvider";
import { formatDateTime } from "../../shared/lib/date";
import { badgeClass, smallButtonClass } from "../../shared/ui/styles";
import type { Task } from "./api";

export function ProjectTaskRow({
  task,
  goalTitle,
  planned,
  pending,
  onEdit,
  onAddToPlan,
}: {
  task: Task;
  goalTitle: string | null;
  planned: boolean;
  pending: boolean;
  onEdit: (task: Task) => void;
  onAddToPlan: (task: Task) => void;
}) {
  const { user } = useAuth();
  const timezone = user?.timezone ?? "UTC";
  const completed = Boolean(task.completedAt);

  return (
    <li className="flex flex-col gap-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:flex-row sm:items-start sm:justify-between">
      <div className="min-w-0">
        <div className="flex flex-wrap items-center gap-2">
          <p className={`text-sm font-medium ${completed ? "text-slate-400 line-through" : "text-slate-950"}`}>
            {task.title}
          </p>
          {completed ? (
            <span className={`${badgeClass} bg-emerald-100 text-emerald-800`}>已完成</span>
          ) : (
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>待完成</span>
          )}
          {planned && !completed ? (
            <span className={`${badgeClass} bg-sky-100 text-sky-800`}>已安排今日</span>
          ) : null}
        </div>
        <p className="mt-1 text-xs text-slate-500">
          {goalTitle ? `目标：${goalTitle}` : "未归属目标"}
          {completed && task.completedAt ? ` · 完成于 ${formatDateTime(task.completedAt, timezone)}` : ""}
        </p>
        {task.notes ? (
          <p className="mt-2 line-clamp-2 text-xs leading-5 text-slate-500">{task.notes}</p>
        ) : null}
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <button type="button" onClick={() => onEdit(task)} className={smallButtonClass}>
          编辑
        </button>
        {!completed ? (
          <button
            type="button"
            disabled={planned || pending}
            onClick={() => onAddToPlan(task)}
            className={smallButtonClass}
          >
            {planned ? "已安排今日" : pending ? "安排中…" : "加入今日计划"}
          </button>
        ) : null}
      </div>
    </li>
  );
}
