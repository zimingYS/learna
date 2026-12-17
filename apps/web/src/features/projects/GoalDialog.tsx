import { useEffect, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { inputClass, selectClass, textareaClass } from "../../shared/ui/styles";
import {
  createGoal,
  updateGoal,
  type CreateGoalInput,
  type Goal,
  type ProgressMode,
} from "./api";

export function GoalDialog({
  open,
  projectId,
  goal,
  onClose,
}: {
  open: boolean;
  projectId: string;
  goal?: Goal;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [progressMode, setProgressMode] = useState<ProgressMode>("task_count");
  const [manualPercent, setManualPercent] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) {
      return;
    }
    setTitle(goal?.title ?? "");
    setDescription(goal?.description ?? "");
    setProgressMode(goal?.progressMode ?? "task_count");
    setManualPercent(
      goal?.progressMode === "manual_percent" && goal.manualPercent !== null
        ? String(goal.manualPercent)
        : "",
    );
    setError(null);
  }, [goal, open]);

  const mutation = useMutation({
    mutationFn: (input: CreateGoalInput) =>
      goal ? updateGoal(goal.id, input) : createGoal(projectId, input),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["project", projectId] }),
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["projectStats", projectId] }),
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
      ]);
      onClose();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function handleSubmit() {
    const trimmedTitle = title.trim();
    if (!trimmedTitle) {
      setError("目标标题不能为空。");
      return;
    }
    if (trimmedTitle.length > 200) {
      setError("目标标题最多 200 个字符。");
      return;
    }

    let percent: number | null = null;
    if (progressMode === "manual_percent") {
      const parsed = Number(manualPercent);
      if (
        manualPercent.trim() === "" ||
        !Number.isInteger(parsed) ||
        parsed < 0 ||
        parsed > 100
      ) {
        setError("手动进度必须是 0–100 的整数。");
        return;
      }
      percent = parsed;
    }

    setError(null);
    mutation.mutate({
      title: trimmedTitle,
      description: description.trim(),
      progressMode,
      manualPercent: percent,
    });
  }

  return (
    <FormModal
      open={open}
      title={goal ? "编辑目标" : "新建目标"}
      description={
        goal
          ? "调整目标标题、描述或进度方式。任务完成数进度由任务状态自动计算。"
          : "目标用于描述一段可衡量的学习成果。"
      }
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel={goal ? "保存目标" : "创建目标"}
      pending={mutation.isPending}
      error={error}
    >
      <div>
        <label htmlFor="goal-title" className="mb-1.5 block text-sm font-medium text-slate-700">
          标题
        </label>
        <input
          id="goal-title"
          value={title}
          onChange={(event) => setTitle(event.target.value)}
          maxLength={200}
          placeholder="例如：完成线性代数第一轮复习"
          required
          className={inputClass}
        />
      </div>
      <div>
        <label htmlFor="goal-description" className="mb-1.5 block text-sm font-medium text-slate-700">
          描述（可选）
        </label>
        <textarea
          id="goal-description"
          value={description}
          onChange={(event) => setDescription(event.target.value)}
          rows={2}
          className={textareaClass}
        />
      </div>
      <div>
        <label htmlFor="goal-progress-mode" className="mb-1.5 block text-sm font-medium text-slate-700">
          进度方式
        </label>
        <select
          id="goal-progress-mode"
          value={progressMode}
          onChange={(event) => setProgressMode(event.target.value as ProgressMode)}
          className={selectClass}
        >
          <option value="task_count">按任务完成数自动计算</option>
          <option value="manual_percent">手动填写百分比</option>
        </select>
      </div>
      {progressMode === "manual_percent" ? (
        <div>
          <label htmlFor="goal-manual-percent" className="mb-1.5 block text-sm font-medium text-slate-700">
            手动进度（0–100）
          </label>
          <input
            id="goal-manual-percent"
            type="number"
            min={0}
            max={100}
            step={1}
            value={manualPercent}
            onChange={(event) => setManualPercent(event.target.value)}
            required
            className={inputClass}
          />
        </div>
      ) : null}
    </FormModal>
  );
}
