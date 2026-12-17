import { useEffect, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { ProgressBar } from "../../shared/ui/StatusBadge";
import { inputClass, smallButtonClass } from "../../shared/ui/styles";
import { updateGoal, type Goal } from "./api";

function formatPercent(percent: number): string {
  return `${Math.round(percent)}%`;
}

export function ProjectGoalCard({
  goal,
  onEdit,
}: {
  goal: Goal;
  onEdit: (goal: Goal) => void;
}) {
  const queryClient = useQueryClient();
  const [manualValue, setManualValue] = useState(
    String(goal.manualPercent ?? Math.round(goal.progress.percent)),
  );
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setManualValue(String(goal.manualPercent ?? Math.round(goal.progress.percent)));
    setError(null);
  }, [goal]);

  const manualMutation = useMutation({
    mutationFn: (manualPercent: number) => updateGoal(goal.id, { manualPercent }),
    onSuccess: async () => {
      setError(null);
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["project", goal.projectId] }),
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["projectStats", goal.projectId] }),
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
      ]);
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function handleManualSave() {
    const value = Number(manualValue);
    if (manualValue.trim() === "" || !Number.isInteger(value) || value < 0 || value > 100) {
      setError("手动进度必须是 0–100 的整数。");
      return;
    }
    setError(null);
    manualMutation.mutate(value);
  }

  return (
    <article className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <h3 className="break-words text-sm font-semibold text-slate-950">{goal.title}</h3>
          {goal.description ? (
            <p className="mt-1 break-words text-xs leading-5 text-slate-500">
              {goal.description}
            </p>
          ) : null}
        </div>
        <button type="button" onClick={() => onEdit(goal)} className={smallButtonClass}>
          编辑
        </button>
      </div>

      <div className="mt-4 space-y-2">
        <div className="flex items-center justify-between gap-3 text-xs text-slate-500">
          <span>
            {goal.progressMode === "task_count"
              ? `已完成 ${goal.progress.done ?? 0} / ${goal.progress.total ?? 0} 个任务`
              : "手动进度"}
          </span>
          <span className="font-medium text-slate-700">
            {formatPercent(goal.progress.percent)}
          </span>
        </div>
        <ProgressBar percent={goal.progress.percent} />
      </div>

      {goal.progressMode === "manual_percent" ? (
        <div className="mt-3 flex flex-wrap items-center gap-2">
          <label className="sr-only" htmlFor={`goal-manual-${goal.id}`}>
            手动进度百分比
          </label>
          <input
            id={`goal-manual-${goal.id}`}
            type="number"
            min={0}
            max={100}
            step={1}
            value={manualValue}
            onChange={(event) => setManualValue(event.target.value)}
            className={`${inputClass} w-24 py-1.5`}
          />
          <span className="text-xs text-slate-500">%</span>
          <button
            type="button"
            onClick={handleManualSave}
            disabled={manualMutation.isPending}
            className={smallButtonClass}
          >
            {manualMutation.isPending ? "保存中…" : "更新进度"}
          </button>
        </div>
      ) : null}

      {error ? (
        <p role="alert" className="mt-2 text-xs leading-5 text-rose-700">
          {error}
        </p>
      ) : null}
    </article>
  );
}
