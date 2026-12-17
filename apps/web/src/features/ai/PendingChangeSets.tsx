import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  applyChangeSet,
  listChangeSets,
  rejectChangeSet,
  type ChangeSetRow,
} from "./actionsApi";
import { errorMessage } from "../../shared/lib/errors";
import { Alert } from "../../shared/ui/states";
import { primaryButtonClass, secondaryButtonClass } from "../../shared/ui/styles";

const changeTypeLabels: Record<string, string> = {
  plan_item: "计划调整",
  plan: "计划调整",
  goal_progress: "目标进度",
  goal_update: "目标更新",
  tag_entity: "标签归类",
  create_task: "新建任务",
  update_task: "更新任务",
  create_plan_item: "新建计划",
  update_plan_item: "调整计划",
  delete_goal: "删除目标",
  archive_project: "归档项目",
};

function changeSetTitle(row: ChangeSetRow): string {
  return changeTypeLabels[row.changeType] ?? row.changeType;
}

function summaryOf(payload: unknown): string | null {
  if (payload && typeof payload === "object" && "summary" in payload) {
    const summary = (payload as { summary?: unknown }).summary;
    if (typeof summary === "string" && summary.trim()) {
      return summary;
    }
  }
  return null;
}

export function PendingChangeSets({ projectId }: { projectId: string }) {
  const queryClient = useQueryClient();
  const queryKey = ["ai", "change-sets", projectId, "pending"];
  const query = useQuery({
    queryKey,
    queryFn: () => listChangeSets(projectId, "pending"),
  });
  const refresh = () => {
    void queryClient.invalidateQueries({ queryKey: ["ai", "change-sets", projectId] });
    void queryClient.invalidateQueries({ queryKey: ["project", projectId] });
  };
  const apply = useMutation({
    mutationFn: (id: string) => applyChangeSet(projectId, id),
    onSuccess: refresh,
  });
  const reject = useMutation({
    mutationFn: (id: string) => rejectChangeSet(projectId, id),
    onSuccess: refresh,
  });
  const pending = query.data?.items ?? [];
  const error = apply.error ?? reject.error;
  const busy = apply.isPending || reject.isPending;

  if (query.isPending || pending.length === 0) {
    return null;
  }

  return (
    <div className="mx-5 mb-3 rounded-xl border border-amber-200 bg-amber-50/70 px-4 py-3">
      <p className="text-xs font-semibold text-amber-900">
        AI 待确认变更（{pending.length}）
      </p>
      {error ? (
        <div className="mt-2">
          <Alert>{errorMessage(error)}</Alert>
        </div>
      ) : null}
      <ul className="mt-2 space-y-2">
        {pending.map((row) => {
          const summary = summaryOf(row.payload);
          return (
            <li
              key={row.id}
              className="rounded-lg border border-amber-200/80 bg-white px-3 py-2"
            >
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span className="text-xs font-semibold text-slate-800">
                  {changeSetTitle(row)}
                </span>
                <span className="text-[11px] text-slate-400">
                  过期时间 {new Date(row.expiresAt).toLocaleString()}
                </span>
              </div>
              {summary ? (
                <p className="mt-1 whitespace-pre-wrap break-words text-xs leading-5 text-slate-600">
                  {summary}
                </p>
              ) : (
                <p className="mt-1 text-xs text-slate-500">
                  该变更需要你确认后才会写入。应用前系统会再次检查冲突与版本。
                </p>
              )}
              <div className="mt-2 flex gap-2">
                <button
                  type="button"
                  className={primaryButtonClass}
                  disabled={busy}
                  onClick={() => apply.mutate(row.id)}
                >
                  应用
                </button>
                <button
                  type="button"
                  className={secondaryButtonClass}
                  disabled={busy}
                  onClick={() => reject.mutate(row.id)}
                >
                  拒绝
                </button>
              </div>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
