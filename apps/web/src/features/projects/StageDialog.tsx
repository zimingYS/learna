import { useEffect, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { inputClass, selectClass, textareaClass } from "../../shared/ui/styles";
import { invalidateProjectQueries } from "./cache";
import {
  createStage,
  updateStage,
  type CreateStageInput,
  type Stage,
  type UpdateStageInput,
} from "./api";

export function StageDialog({
  open,
  projectId,
  stage,
  onClose,
}: {
  open: boolean;
  projectId: string;
  stage?: Stage;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [position, setPosition] = useState("");
  const [startDate, setStartDate] = useState("");
  const [dueDate, setDueDate] = useState("");
  const [priority, setPriority] = useState("");
  const [isRequired, setIsRequired] = useState(true);
  const [weight, setWeight] = useState("1");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setName(stage?.name ?? "");
    setDescription(stage?.description ?? "");
    setPosition(stage ? String(stage.position) : "");
    setStartDate(stage?.startDate ?? "");
    setDueDate(stage?.dueDate ?? "");
    setPriority(stage?.priority == null ? "" : String(stage.priority));
    setIsRequired(stage?.isRequired ?? true);
    setWeight(String(stage?.weight ?? 1));
    setError(null);
  }, [open, stage]);

  const mutation = useMutation({
    mutationFn: (payload: CreateStageInput | UpdateStageInput) =>
      stage
        ? updateStage(stage.id, payload as UpdateStageInput)
        : createStage(projectId, payload as CreateStageInput),
    onSuccess: async () => {
      await invalidateProjectQueries(queryClient, projectId);
      onClose();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function handleSubmit() {
    const trimmedName = name.trim();
    if (!trimmedName) {
      setError("阶段名称不能为空。");
      return;
    }
    if (trimmedName.length > 120) {
      setError("阶段名称最多 120 个字符。");
      return;
    }
    const numericWeight = Number(weight);
    if (weight.trim() === "" || !Number.isFinite(numericWeight) || numericWeight <= 0) {
      setError("权重必须是大于 0 的数字。");
      return;
    }
    let parsedPosition: number | undefined;
    if (position.trim() !== "") {
      const value = Number(position);
      if (!Number.isInteger(value) || value < 0) {
        setError("排序位置必须是非负整数。");
        return;
      }
      parsedPosition = value;
    }

    const common = {
      name: trimmedName,
      description: description.trim(),
      startDate: startDate || null,
      dueDate: dueDate || null,
      priority: priority === "" ? null : Number(priority),
      isRequired,
      weight: numericWeight,
    };

    setError(null);
    if (stage) {
      const payload: UpdateStageInput = { ...common };
      if (parsedPosition !== undefined) payload.position = parsedPosition;
      mutation.mutate(payload);
    } else {
      const payload: CreateStageInput = { ...common };
      if (parsedPosition !== undefined) payload.position = parsedPosition;
      mutation.mutate(payload);
    }
  }

  return (
    <FormModal
      open={open}
      title={stage ? "编辑阶段" : "新建阶段"}
      description="阶段把目标组织成有顺序的一段时间；阶段进度只由必需的直接目标加权汇总。"
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel={stage ? "保存阶段" : "创建阶段"}
      pending={mutation.isPending}
      error={error}
    >
      <div>
        <label htmlFor="stage-name" className="mb-1.5 block text-sm font-medium text-slate-700">
          名称
        </label>
        <input
          id="stage-name"
          value={name}
          onChange={(event) => setName(event.target.value)}
          maxLength={120}
          placeholder="例如：基础阶段"
          required
          className={inputClass}
        />
      </div>
      <div>
        <label htmlFor="stage-description" className="mb-1.5 block text-sm font-medium text-slate-700">
          描述（可选）
        </label>
        <textarea
          id="stage-description"
          value={description}
          onChange={(event) => setDescription(event.target.value)}
          rows={2}
          maxLength={2000}
          className={textareaClass}
        />
      </div>
      <div className="grid gap-4 sm:grid-cols-2">
        <div>
          <label htmlFor="stage-start" className="mb-1.5 block text-sm font-medium text-slate-700">
            开始日期（可选）
          </label>
          <input
            id="stage-start"
            type="date"
            value={startDate}
            onChange={(event) => setStartDate(event.target.value)}
            className={inputClass}
          />
        </div>
        <div>
          <label htmlFor="stage-due" className="mb-1.5 block text-sm font-medium text-slate-700">
            结束日期（可选）
          </label>
          <input
            id="stage-due"
            type="date"
            value={dueDate}
            onChange={(event) => setDueDate(event.target.value)}
            className={inputClass}
          />
        </div>
      </div>
      <div className="grid gap-4 sm:grid-cols-3">
        <div>
          <label htmlFor="stage-priority" className="mb-1.5 block text-sm font-medium text-slate-700">
            优先级
          </label>
          <select
            id="stage-priority"
            value={priority}
            onChange={(event) => setPriority(event.target.value)}
            className={selectClass}
          >
            <option value="">继承项目</option>
            {[1, 2, 3, 4, 5].map((value) => (
              <option key={value} value={value}>
                P{value}
              </option>
            ))}
          </select>
        </div>
        <div>
          <label htmlFor="stage-weight" className="mb-1.5 block text-sm font-medium text-slate-700">
            权重
          </label>
          <input
            id="stage-weight"
            type="number"
            min={0.01}
            step="0.1"
            value={weight}
            onChange={(event) => setWeight(event.target.value)}
            className={inputClass}
          />
        </div>
        <div>
          <label htmlFor="stage-position" className="mb-1.5 block text-sm font-medium text-slate-700">
            排序（可选）
          </label>
          <input
            id="stage-position"
            type="number"
            min={0}
            step={1}
            value={position}
            onChange={(event) => setPosition(event.target.value)}
            placeholder="自动"
            className={inputClass}
          />
        </div>
      </div>
      <label className="flex items-center gap-2 text-sm font-medium text-slate-700">
        <input
          type="checkbox"
          checked={isRequired}
          onChange={(event) => setIsRequired(event.target.checked)}
          className="h-4 w-4 rounded border-slate-300 text-emerald-600 focus:ring-emerald-500"
        />
        必需阶段（计入项目完成情况）
      </label>
    </FormModal>
  );
}
