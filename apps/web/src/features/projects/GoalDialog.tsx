import { useEffect, useMemo, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { inputClass, selectClass, smallButtonClass, textareaClass } from "../../shared/ui/styles";
import { invalidateProjectQueries } from "./cache";
import {
  createGoal,
  updateGoal,
  type CreateGoalInput,
  type CriterionType,
  type Goal,
  type Stage,
  type UpdateGoalInput,
} from "./api";
import { criterionTypeHelp, criterionTypeLabels } from "./labels";

const criterionTypes: CriterionType[] = [
  "checklist",
  "quantity",
  "exam",
  "artifact",
  "mastery",
  "ai_judgment",
];

function descendantIds(goalId: string, goals: Goal[]): Set<string> {
  const ids = new Set<string>();
  const stack = [goalId];
  while (stack.length > 0) {
    const current = stack.pop()!;
    for (const goal of goals) {
      if (goal.parentGoalId === current && !ids.has(goal.id)) {
        ids.add(goal.id);
        stack.push(goal.id);
      }
    }
  }
  return ids;
}

export function GoalDialog({
  open,
  projectId,
  goals,
  stages,
  goal,
  defaultParentGoalId,
  defaultStageId,
  onClose,
}: {
  open: boolean;
  projectId: string;
  goals: Goal[];
  stages: Stage[];
  goal?: Goal;
  defaultParentGoalId?: string | null;
  defaultStageId?: string | null;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [criterionType, setCriterionType] = useState<CriterionType>("checklist");
  const [parentGoalId, setParentGoalId] = useState("");
  const [stageId, setStageId] = useState("");
  const [priority, setPriority] = useState("");
  const [dueDate, setDueDate] = useState("");
  const [targetValue, setTargetValue] = useState("");
  const [currentValue, setCurrentValue] = useState("");
  const [unit, setUnit] = useState("");
  const [isRequired, setIsRequired] = useState(true);
  const [weight, setWeight] = useState("1");
  const [checklistItems, setChecklistItems] = useState<string[]>([]);
  const [newChecklistItem, setNewChecklistItem] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setTitle(goal?.title ?? "");
    setDescription(goal?.description ?? "");
    setCriterionType(goal?.criterionType ?? "checklist");
    setParentGoalId(goal?.parentGoalId ?? defaultParentGoalId ?? "");
    setStageId(goal?.stageId ?? defaultStageId ?? "");
    setPriority(goal?.priority == null ? "" : String(goal.priority));
    setDueDate(goal?.dueDate ?? "");
    setTargetValue(goal?.targetValue == null ? "" : String(goal.targetValue));
    setCurrentValue(goal?.currentValue == null ? "" : String(goal.currentValue));
    setUnit(goal?.unit ?? "");
    setIsRequired(goal?.isRequired ?? true);
    setWeight(String(goal?.weight ?? 1));
    setChecklistItems([]);
    setNewChecklistItem("");
    setError(null);
  }, [defaultParentGoalId, defaultStageId, goal, open]);

  const parentCandidates = useMemo(() => {
    const blocked = goal ? descendantIds(goal.id, goals) : new Set<string>();
    if (goal) blocked.add(goal.id);
    return goals.filter((candidate) => !blocked.has(candidate.id));
  }, [goal, goals]);

  const mutation = useMutation({
    mutationFn: (payload: CreateGoalInput | UpdateGoalInput) =>
      goal
        ? updateGoal(goal.id, payload as UpdateGoalInput)
        : createGoal(projectId, payload as CreateGoalInput),
    onSuccess: async () => {
      await invalidateProjectQueries(queryClient, projectId);
      onClose();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function addChecklistItem() {
    const trimmed = newChecklistItem.trim();
    if (!trimmed) return;
    if (trimmed.length > 200) {
      setError("清单项标题最多 200 个字符。");
      return;
    }
    setChecklistItems((items) => [...items, trimmed]);
    setNewChecklistItem("");
    setError(null);
  }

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
    const numericWeight = Number(weight);
    if (weight.trim() === "" || !Number.isFinite(numericWeight) || numericWeight <= 0) {
      setError("权重必须是大于 0 的数字。");
      return;
    }
    if (parentGoalId && stageId) {
      setError("目标只能选择父目标或阶段之一。");
      return;
    }

    let target: number | null = null;
    let current: number | null = null;
    let unitValue: string | null = null;
    if (criterionType === "quantity") {
      target = Number(targetValue);
      if (targetValue.trim() === "" || !Number.isFinite(target) || target <= 0) {
        setError("数量目标的目标值必须大于 0。");
        return;
      }
      current = currentValue.trim() === "" ? 0 : Number(currentValue);
      if (!Number.isFinite(current) || current < 0) {
        setError("数量目标的当前值不能小于 0。");
        return;
      }
      unitValue = unit.trim() || null;
      if (unitValue && unitValue.length > 20) {
        setError("单位最多 20 个字符。");
        return;
      }
    }

    const common = {
      title: trimmedTitle,
      description: description.trim(),
      criterionType,
      parentGoalId: parentGoalId || null,
      stageId: stageId || null,
      priority: priority === "" ? null : Number(priority),
      dueDate: dueDate || null,
      targetValue: target,
      currentValue: current,
      unit: unitValue,
      isRequired,
      weight: numericWeight,
    };

    setError(null);
    if (goal) {
      mutation.mutate(common satisfies UpdateGoalInput);
    } else {
      const payload: CreateGoalInput = { ...common };
      if (
        (criterionType === "checklist" || criterionType === "artifact") &&
        checklistItems.length > 0
      ) {
        payload.checklistItems = checklistItems.map((itemTitle) => ({
          title: itemTitle,
          isRequired: true,
          weight: 1,
        }));
      }
      mutation.mutate(payload);
    }
  }

  const parentName = (candidate: Goal): string => {
    const parent = candidate.parentGoalId
      ? goals.find((item) => item.id === candidate.parentGoalId)
      : null;
    return parent ? `${candidate.title}（属于：${parent.title}）` : candidate.title;
  };

  const supportsChecklist = criterionType === "checklist" || criterionType === "artifact";

  return (
    <FormModal
      open={open}
      title={goal ? "编辑目标" : "新建目标"}
      description={
        goal
          ? "进度由目标标准自动计算；完成与重开需要你确认。清单项、考试和检查点在目标卡片中管理。"
          : "先确定怎样才算完成（标准），再让任务、子目标或清单为它提供证据。"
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
          maxLength={5000}
          className={textareaClass}
        />
      </div>

      <div className="grid gap-4 sm:grid-cols-2">
        <div>
          <label htmlFor="goal-criterion" className="mb-1.5 block text-sm font-medium text-slate-700">
            完成标准
          </label>
          <select
            id="goal-criterion"
            value={criterionType}
            onChange={(event) => setCriterionType(event.target.value as CriterionType)}
            className={selectClass}
          >
            {criterionTypes.map((value) => (
              <option key={value} value={value}>
                {criterionTypeLabels[value]}
              </option>
            ))}
          </select>
          <p className="mt-1.5 text-xs leading-5 text-slate-500">
            {criterionTypeHelp[criterionType]}
          </p>
        </div>
        <div>
          <label htmlFor="goal-due-date" className="mb-1.5 block text-sm font-medium text-slate-700">
            截止日期（可选）
          </label>
          <input
            id="goal-due-date"
            type="date"
            value={dueDate}
            onChange={(event) => setDueDate(event.target.value)}
            className={inputClass}
          />
        </div>
      </div>

      {criterionType === "quantity" ? (
        <div className="grid gap-4 rounded-xl border border-emerald-100 bg-emerald-50/50 p-4 sm:grid-cols-3">
          <div>
            <label htmlFor="goal-target" className="mb-1.5 block text-sm font-medium text-slate-700">
              目标值
            </label>
            <input
              id="goal-target"
              type="number"
              min={0.01}
              step="any"
              value={targetValue}
              onChange={(event) => setTargetValue(event.target.value)}
              required
              className={inputClass}
            />
          </div>
          <div>
            <label htmlFor="goal-current" className="mb-1.5 block text-sm font-medium text-slate-700">
              当前值
            </label>
            <input
              id="goal-current"
              type="number"
              min={0}
              step="any"
              value={currentValue}
              onChange={(event) => setCurrentValue(event.target.value)}
              className={inputClass}
            />
          </div>
          <div>
            <label htmlFor="goal-unit" className="mb-1.5 block text-sm font-medium text-slate-700">
              单位（可选）
            </label>
            <input
              id="goal-unit"
              value={unit}
              onChange={(event) => setUnit(event.target.value)}
              maxLength={20}
              placeholder="页 / 题 / 小时"
              className={inputClass}
            />
          </div>
        </div>
      ) : null}

      <div className="grid gap-4 sm:grid-cols-2">
        <div>
          <label htmlFor="goal-parent" className="mb-1.5 block text-sm font-medium text-slate-700">
            父目标（可选）
          </label>
          <select
            id="goal-parent"
            value={parentGoalId}
            onChange={(event) => {
              setParentGoalId(event.target.value);
              if (event.target.value) setStageId("");
            }}
            className={selectClass}
          >
            <option value="">无（顶层目标）</option>
            {parentCandidates.map((candidate) => (
              <option key={candidate.id} value={candidate.id}>
                {parentName(candidate)}
              </option>
            ))}
          </select>
        </div>
        <div>
          <label htmlFor="goal-stage" className="mb-1.5 block text-sm font-medium text-slate-700">
            所属阶段（可选）
          </label>
          <select
            id="goal-stage"
            value={stageId}
            onChange={(event) => {
              setStageId(event.target.value);
              if (event.target.value) setParentGoalId("");
            }}
            className={selectClass}
          >
            <option value="">不归属阶段</option>
            {stages.map((stage) => (
              <option key={stage.id} value={stage.id}>
                {stage.name}
              </option>
            ))}
          </select>
          <p className="mt-1 text-xs text-slate-500">父目标与阶段二选一。</p>
        </div>
      </div>

      {!goal && supportsChecklist ? (
        <div className="rounded-xl border border-slate-200 bg-slate-50/60 p-4">
          <p className="text-sm font-medium text-slate-700">初始清单项（可选）</p>
          <p className="mt-1 text-xs text-slate-500">
            后续可以在目标卡片中勾选完成或继续添加。
          </p>
          {checklistItems.length > 0 ? (
            <ul className="mt-2 space-y-1.5">
              {checklistItems.map((item, index) => (
                <li key={`${item}-${index}`} className="flex items-center justify-between gap-2 text-sm">
                  <span className="min-w-0 break-words">{item}</span>
                  <button
                    type="button"
                    onClick={() =>
                      setChecklistItems((items) => items.filter((_, itemIndex) => itemIndex !== index))
                    }
                    className={smallButtonClass}
                  >
                    移除
                  </button>
                </li>
              ))}
            </ul>
          ) : null}
          <div className="mt-3 flex flex-wrap items-center gap-2">
            <input
              value={newChecklistItem}
              onChange={(event) => setNewChecklistItem(event.target.value)}
              maxLength={200}
              placeholder="例如：看完第 1–3 章"
              className={`${inputClass} min-w-0 flex-1`}
              aria-label="新增清单项"
            />
            <button
              type="button"
              onClick={addChecklistItem}
              disabled={!newChecklistItem.trim()}
              className={smallButtonClass}
            >
              添加清单项
            </button>
          </div>
        </div>
      ) : null}

      <div className="grid gap-4 sm:grid-cols-3">
        <div>
          <label htmlFor="goal-priority" className="mb-1.5 block text-sm font-medium text-slate-700">
            优先级
          </label>
          <select
            id="goal-priority"
            value={priority}
            onChange={(event) => setPriority(event.target.value)}
            className={selectClass}
          >
            <option value="">继承上级</option>
            {[1, 2, 3, 4, 5].map((value) => (
              <option key={value} value={value}>
                P{value}
              </option>
            ))}
          </select>
        </div>
        <div>
          <label htmlFor="goal-weight" className="mb-1.5 block text-sm font-medium text-slate-700">
            权重（参与平均）
          </label>
          <input
            id="goal-weight"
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
            必需目标（计入完成与进度）
          </label>
        </div>
      </div>
    </FormModal>
  );
}
