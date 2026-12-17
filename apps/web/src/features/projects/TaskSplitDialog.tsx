import { useEffect, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { inputClass, smallButtonClass, smallDangerButtonClass, textareaClass } from "../../shared/ui/styles";
import { invalidateProjectQueries } from "./cache";
import { splitTask, type SplitTaskPart, type Task } from "./api";

interface PartDraft {
  title: string;
  estimatedMinutes: string;
  bufferMinutes: string;
  notes: string;
}

function initialPart(title: string, index: number, original: Task): PartDraft {
  return {
    title: `${title}（部分 ${index + 1}）`,
    estimatedMinutes:
      original.estimatedMinutes != null
        ? String(Math.max(1, Math.round(original.estimatedMinutes / 2)))
        : "",
    bufferMinutes: String(original.bufferMinutes),
    notes: "",
  };
}

export function TaskSplitDialog({
  open,
  projectId,
  task,
  onClose,
}: {
  open: boolean;
  projectId: string;
  task: Task;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [parts, setParts] = useState<PartDraft[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setParts([
      initialPart(task.title, 0, task),
      initialPart(task.title, 1, task),
    ]);
    setError(null);
  }, [open, task]);

  const mutation = useMutation({
    mutationFn: async () => {
      if (parts.length < 2) throw new Error("拆分至少需要两个新任务。");
      const built: SplitTaskPart[] = parts.map((part, index) => {
        const title = part.title.trim();
        if (!title) throw new Error(`第 ${index + 1} 个任务标题不能为空。`);
        if (title.length > 200) throw new Error(`第 ${index + 1} 个任务标题最多 200 个字符。`);
        let estimatedMinutes: number | null = null;
        if (part.estimatedMinutes.trim() !== "") {
          const value = Number(part.estimatedMinutes);
          if (!Number.isInteger(value) || value <= 0) {
            throw new Error(`第 ${index + 1} 个任务的估时必须是正整数。`);
          }
          estimatedMinutes = value;
        }
        const buffer = Number(part.bufferMinutes || "0");
        if (!Number.isInteger(buffer) || buffer < 0) {
          throw new Error(`第 ${index + 1} 个任务的缓冲必须是非负整数。`);
        }
        return {
          title,
          notes: part.notes.trim() || undefined,
          estimatedMinutes,
          bufferMinutes: buffer,
        };
      });
      return splitTask(task.id, { tasks: built });
    },
    onSuccess: async () => {
      await invalidateProjectQueries(queryClient, projectId);
      onClose();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function updatePart(index: number, patch: Partial<PartDraft>) {
    setParts((current) =>
      current.map((part, partIndex) => (partIndex === index ? { ...part, ...patch } : part)),
    );
  }

  return (
    <FormModal
      open={open}
      title="拆分任务"
      description="原任务会保留为已拆分并停止参与进度；新任务继承原任务的优先级、权重与依赖关系，原有后续任务会改为依赖所有新任务。"
      onClose={onClose}
      onSubmit={() => mutation.mutate()}
      submitLabel="确认拆分"
      pending={mutation.isPending}
      error={error}
    >
      <div className="space-y-3">
        {parts.map((part, index) => (
          <div key={index} className="rounded-xl border border-slate-200 bg-slate-50/60 p-3">
            <div className="flex items-center justify-between gap-2">
              <p className="text-xs font-semibold text-slate-600">新任务 {index + 1}</p>
              {parts.length > 2 ? (
                <button
                  type="button"
                  onClick={() => setParts((current) => current.filter((_, partIndex) => partIndex !== index))}
                  className={smallDangerButtonClass}
                >
                  移除
                </button>
              ) : null}
            </div>
            <label className="mt-2 block text-xs font-medium text-slate-600" htmlFor={`split-title-${index}`}>
              标题
            </label>
            <input
              id={`split-title-${index}`}
              value={part.title}
              onChange={(event) => updatePart(index, { title: event.target.value })}
              maxLength={200}
              className={inputClass}
            />
            <div className="mt-2 grid gap-2 sm:grid-cols-2">
              <div>
                <label className="mb-1 block text-xs font-medium text-slate-600" htmlFor={`split-estimate-${index}`}>
                  估时（分钟，可选）
                </label>
                <input
                  id={`split-estimate-${index}`}
                  type="number"
                  min={1}
                  step={1}
                  value={part.estimatedMinutes}
                  onChange={(event) => updatePart(index, { estimatedMinutes: event.target.value })}
                  className={inputClass}
                />
              </div>
              <div>
                <label className="mb-1 block text-xs font-medium text-slate-600" htmlFor={`split-buffer-${index}`}>
                  缓冲（分钟）
                </label>
                <input
                  id={`split-buffer-${index}`}
                  type="number"
                  min={0}
                  step={1}
                  value={part.bufferMinutes}
                  onChange={(event) => updatePart(index, { bufferMinutes: event.target.value })}
                  className={inputClass}
                />
              </div>
            </div>
            <label className="mt-2 block text-xs font-medium text-slate-600" htmlFor={`split-notes-${index}`}>
              备注（可选）
            </label>
            <textarea
              id={`split-notes-${index}`}
              value={part.notes}
              onChange={(event) => updatePart(index, { notes: event.target.value })}
              rows={2}
              maxLength={5000}
              className={textareaClass}
            />
          </div>
        ))}
        <button
          type="button"
          onClick={() =>
            setParts((current) => [
              ...current,
              { title: `${task.title}（部分 ${current.length + 1}）`, estimatedMinutes: "", bufferMinutes: "0", notes: "" },
            ])
          }
          className={smallButtonClass}
        >
          ＋ 再加一个任务
        </button>
      </div>
    </FormModal>
  );
}
