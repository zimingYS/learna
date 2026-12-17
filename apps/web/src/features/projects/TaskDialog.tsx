import { useEffect, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { inputClass, selectClass, textareaClass } from "../../shared/ui/styles";
import { invalidateProjectQueries } from "./cache";
import {
  createTask,
  updateTask,
  type CreateTaskInput,
  type Goal,
  type Task,
  type UpdateTaskInput,
} from "./api";

export function TaskDialog({
  open,
  projectId,
  goals,
  tasks,
  task,
  defaultGoalId,
  onClose,
}: {
  open: boolean;
  projectId: string;
  goals: Goal[];
  tasks: Task[];
  task?: Task;
  defaultGoalId?: string | null;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [title, setTitle] = useState("");
  const [notes, setNotes] = useState("");
  const [goalId, setGoalId] = useState("");
  const [priority, setPriority] = useState("");
  const [estimatedMinutes, setEstimatedMinutes] = useState("");
  const [bufferMinutes, setBufferMinutes] = useState("0");
  const [isRequired, setIsRequired] = useState(true);
  const [weight, setWeight] = useState("1");
  const [dependsOn, setDependsOn] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setTitle(task?.title ?? "");
    setNotes(task?.notes ?? "");
    setGoalId(task?.goalId ?? defaultGoalId ?? "");
    setPriority(task?.priority == null ? "" : String(task.priority));
    setEstimatedMinutes(task?.estimatedMinutes == null ? "" : String(task.estimatedMinutes));
    setBufferMinutes(String(task?.bufferMinutes ?? 0));
    setIsRequired(task?.isRequired ?? true);
    setWeight(String(task?.weight ?? 1));
    setDependsOn(task?.dependsOnTaskIds ?? []);
    setError(null);
  }, [defaultGoalId, open, task]);

  const dependencyCandidates = tasks.filter((candidate) => candidate.id !== task?.id);

  const mutation = useMutation({
    mutationFn: (payload: CreateTaskInput | UpdateTaskInput) =>
      task
        ? updateTask(task.id, payload as UpdateTaskInput)
        : createTask(projectId, payload as CreateTaskInput),
    onSuccess: async () => {
      await invalidateProjectQueries(queryClient, projectId);
      onClose();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function handleSubmit() {
    const trimmedTitle = title.trim();
    if (!trimmedTitle) {
      setError("任务标题不能为空。");
      return;
    }
    if (trimmedTitle.length > 200) {
      setError("任务标题最多 200 个字符。");
      return;
    }
    let estimated: number | null = null;
    if (estimatedMinutes.trim() !== "") {
      const value = Number(estimatedMinutes);
      if (!Number.isInteger(value) || value <= 0) {
        setError("估时必须是大于 0 的整数（分钟）。");
        return;
      }
      estimated = value;
    }
    const buffer = Number(bufferMinutes || "0");
    if (!Number.isInteger(buffer) || buffer < 0) {
      setError("缓冲时间必须是非负整数（分钟）。");
      return;
    }
    const numericWeight = Number(weight);
    if (weight.trim() === "" || !Number.isFinite(numericWeight) || numericWeight <= 0) {
      setError("权重必须是大于 0 的数字。");
      return;
    }

    const payload = {
      title: trimmedTitle,
      notes: notes.trim(),
      goalId: goalId || null,
      priority: priority === "" ? null : Number(priority),
      estimatedMinutes: estimated,
      bufferMinutes: buffer,
      isRequired,
      weight: numericWeight,
      dependsOnTaskIds: dependsOn,
    };

    setError(null);
    mutation.mutate(payload);
  }

  return (
    <FormModal
      open={open}
      title={task ? "编辑任务" : "新建任务"}
      description="任务只有完成 / 未完成两种状态；完成由今日计划或依赖满足后的计划项触发，专注记录会自动累计实际用时。"
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel={task ? "保存任务" : "创建任务"}
      pending={mutation.isPending}
      error={error}
    >
      <div>
        <label htmlFor="task-title" className="mb-1.5 block text-sm font-medium text-slate-700">
          标题
        </label>
        <input
          id="task-title"
          value={title}
          onChange={(event) => setTitle(event.target.value)}
          maxLength={200}
          placeholder="例如：完成第三章例题"
          required
          className={inputClass}
        />
      </div>
      <div>
        <label htmlFor="task-notes" className="mb-1.5 block text-sm font-medium text-slate-700">
          备注（可选）
        </label>
        <textarea
          id="task-notes"
          value={notes}
          onChange={(event) => setNotes(event.target.value)}
          rows={2}
          maxLength={5000}
          className={textareaClass}
        />
      </div>
      <div>
        <label htmlFor="task-goal" className="mb-1.5 block text-sm font-medium text-slate-700">
          归属目标
        </label>
        <select
          id="task-goal"
          value={goalId}
          onChange={(event) => setGoalId(event.target.value)}
          className={selectClass}
        >
          <option value="">不归属目标</option>
          {goals.map((goal) => (
            <option key={goal.id} value={goal.id}>
              {goal.title}
            </option>
          ))}
        </select>
      </div>

      <div className="grid gap-4 sm:grid-cols-2">
        <div>
          <label htmlFor="task-estimate" className="mb-1.5 block text-sm font-medium text-slate-700">
            估时（分钟，可选）
          </label>
          <input
            id="task-estimate"
            type="number"
            min={1}
            step={1}
            value={estimatedMinutes}
            onChange={(event) => setEstimatedMinutes(event.target.value)}
            className={inputClass}
          />
        </div>
        <div>
          <label htmlFor="task-buffer" className="mb-1.5 block text-sm font-medium text-slate-700">
            缓冲（分钟）
          </label>
          <input
            id="task-buffer"
            type="number"
            min={0}
            step={1}
            value={bufferMinutes}
            onChange={(event) => setBufferMinutes(event.target.value)}
            className={inputClass}
          />
        </div>
      </div>

      <div className="grid gap-4 sm:grid-cols-3">
        <div>
          <label htmlFor="task-priority" className="mb-1.5 block text-sm font-medium text-slate-700">
            优先级
          </label>
          <select
            id="task-priority"
            value={priority}
            onChange={(event) => setPriority(event.target.value)}
            className={selectClass}
          >
            <option value="">继承目标 / 项目</option>
            {[1, 2, 3, 4, 5].map((value) => (
              <option key={value} value={value}>
                P{value}
              </option>
            ))}
          </select>
        </div>
        <div>
          <label htmlFor="task-weight" className="mb-1.5 block text-sm font-medium text-slate-700">
            权重
          </label>
          <input
            id="task-weight"
            type="number"
            min={0.01}
            step="0.1"
            value={weight}
            onChange={(event) => setWeight(event.target.value)}
            className={inputClass}
          />
        </div>
        <div className="flex items-end pb-2">
          <label className="flex items-center gap-2 text-sm font-medium text-slate-700">
            <input
              type="checkbox"
              checked={isRequired}
              onChange={(event) => setIsRequired(event.target.checked)}
              className="h-4 w-4 rounded border-slate-300 text-emerald-600 focus:ring-emerald-500"
            />
            必需任务
          </label>
        </div>
      </div>

      <fieldset>
        <legend className="mb-1.5 text-sm font-medium text-slate-700">
          前置依赖（可选）
        </legend>
        <p className="mb-2 text-xs leading-5 text-slate-500">
          只能依赖同一项目的任务；所有前置任务完成后，今日计划中的该任务才能标记完成。
        </p>
        {dependencyCandidates.length === 0 ? (
          <p className="rounded-xl border border-dashed border-slate-200 px-3 py-2 text-xs text-slate-500">
            当前没有其他任务可作为依赖。
          </p>
        ) : (
          <div className="max-h-40 space-y-1 overflow-y-auto rounded-xl border border-slate-200 p-2">
            {dependencyCandidates.map((candidate) => (
              <label
                key={candidate.id}
                className="flex items-start gap-2 rounded-lg px-2 py-1.5 text-xs hover:bg-slate-50"
              >
                <input
                  type="checkbox"
                  checked={dependsOn.includes(candidate.id)}
                  onChange={(event) => {
                    if (event.target.checked) {
                      setDependsOn((current) => [...current, candidate.id]);
                    } else {
                      setDependsOn((current) =>
                        current.filter((id) => id !== candidate.id),
                      );
                    }
                  }}
                  className="mt-0.5 h-4 w-4 rounded border-slate-300 text-emerald-600 focus:ring-emerald-500"
                />
                <span className="min-w-0 break-words text-slate-700">
                  {candidate.title}
                  {candidate.completedAt ? "（已完成）" : ""}
                </span>
              </label>
            ))}
          </div>
        )}
      </fieldset>
    </FormModal>
  );
}
