import { useEffect, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { inputClass, selectClass, textareaClass } from "../../shared/ui/styles";
import {
  createTask,
  updateTask,
  type CreateTaskInput,
  type Goal,
  type Task,
} from "./api";

export function TaskDialog({
  open,
  projectId,
  goals,
  task,
  onClose,
}: {
  open: boolean;
  projectId: string;
  goals: Goal[];
  task?: Task;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [title, setTitle] = useState("");
  const [notes, setNotes] = useState("");
  const [goalId, setGoalId] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) {
      return;
    }
    setTitle(task?.title ?? "");
    setNotes(task?.notes ?? "");
    setGoalId(task?.goalId ?? "");
    setError(null);
  }, [open, task]);

  const mutation = useMutation({
    mutationFn: (input: CreateTaskInput) =>
      task ? updateTask(task.id, input) : createTask(projectId, input),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["project", projectId] }),
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["projectStats", projectId] }),
        queryClient.invalidateQueries({ queryKey: ["plan"] }),
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
      ]);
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

    setError(null);
    mutation.mutate({
      title: trimmedTitle,
      notes: notes.trim(),
      goalId: goalId || null,
    });
  }

  return (
    <FormModal
      open={open}
      title={task ? "编辑任务" : "新建任务"}
      description={
        task
          ? "任务完成状态只能通过今日计划完成，不在此处直接更改。"
          : "任务可以关联到一个目标，也可以先独立创建。"
      }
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
          placeholder="例如：阅读 1.2 节并做 10 道练习题"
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
          className={textareaClass}
        />
      </div>
      <div>
        <label htmlFor="task-goal" className="mb-1.5 block text-sm font-medium text-slate-700">
          所属目标（可选）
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
    </FormModal>
  );
}
