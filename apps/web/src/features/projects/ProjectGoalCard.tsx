import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { useAuth } from "../auth/AuthProvider";
import { EntityTags } from "../tags/EntityTags";
import { formatDateTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { ConfirmDialog } from "../../shared/ui/Modal";
import { ProgressBar } from "../../shared/ui/StatusBadge";
import { Alert } from "../../shared/ui/states";
import {
  badgeClass,
  inputClass,
  primaryButtonClass,
  smallButtonClass,
  smallDangerButtonClass,
} from "../../shared/ui/styles";
import {
  completeGoal,
  createChecklistItem,
  createCheckpoint,
  createExamAttempt,
  deleteChecklistItem,
  deleteCheckpoint,
  deleteExamAttempt,
  reopenGoal,
  updateChecklistItem,
  updateCheckpoint,
  type CreateExamAttemptInput,
  type Goal,
  type GoalCheckpoint,
  type GoalChecklistItem,
  type UpdateChecklistItemInput,
} from "./api";
import { invalidateProjectQueries } from "./cache";
import {
  criterionTypeHelp,
  criterionTypeLabels,
  effectivePriorityLabel,
  progressCountText,
  progressSummary,
  quantitySummary,
} from "./labels";

function parsePositiveNumber(value: string): number | null {
  const parsed = Number(value);
  return Number.isFinite(parsed) && parsed > 0 ? parsed : null;
}

function supportsChecklist(goal: Goal): boolean {
  return goal.criterionType === "checklist" || goal.criterionType === "artifact";
}

function unsupportedCriterion(goal: Goal): boolean {
  return goal.criterionType === "mastery" || goal.criterionType === "ai_judgment";
}

export function ProjectGoalCard({
  goal,
  stageName,
  onEdit,
  onAddSubgoal,
}: {
  goal: Goal;
  stageName?: string | null;
  onEdit: (goal: Goal) => void;
  onAddSubgoal: (goal: Goal) => void;
}) {
  const queryClient = useQueryClient();
  const { currentLearningDate, user } = useAuth();
  const timezone = user?.timezone ?? "UTC";
  const completed = goal.completedAt != null;

  const [error, setError] = useState<string | null>(null);
  const [confirm, setConfirm] = useState<"complete" | "reopen" | null>(null);
  const [newItemTitle, setNewItemTitle] = useState("");
  const [editingItemId, setEditingItemId] = useState<string | null>(null);
  const [itemDraft, setItemDraft] = useState({
    title: "",
    isRequired: true,
    weight: "1",
  });
  const [newExam, setNewExam] = useState({
    title: "",
    score: "",
    passed: true,
    takenOn: currentLearningDate ?? "",
  });
  const [newCheckpoint, setNewCheckpoint] = useState({
    title: "",
    dueDate: "",
    note: "",
  });
  const [editingCheckpointId, setEditingCheckpointId] = useState<string | null>(
    null,
  );
  const [checkpointDraft, setCheckpointDraft] = useState({
    title: "",
    dueDate: "",
    note: "",
  });

  const refresh = async (): Promise<void> => {
    setError(null);
    await invalidateProjectQueries(queryClient, goal.projectId);
  };
  const fail = (caught: unknown): void => setError(errorMessage(caught));

  const toggleItemMutation = useMutation({
    mutationFn: (input: { itemId: string; done: boolean }) =>
      updateChecklistItem(input.itemId, { done: input.done }),
    onSuccess: refresh,
    onError: fail,
  });
  const addItemMutation = useMutation({
    mutationFn: (title: string) =>
      createChecklistItem(goal.id, { title }),
    onSuccess: async () => {
      setNewItemTitle("");
      await refresh();
    },
    onError: fail,
  });
  const updateItemMutation = useMutation({
    mutationFn: (input: { itemId: string; input: UpdateChecklistItemInput }) =>
      updateChecklistItem(input.itemId, input.input),
    onSuccess: async () => {
      setEditingItemId(null);
      await refresh();
    },
    onError: fail,
  });
  const deleteItemMutation = useMutation({
    mutationFn: (itemId: string) => deleteChecklistItem(itemId),
    onSuccess: refresh,
    onError: fail,
  });

  const addExamMutation = useMutation({
    mutationFn: (input: CreateExamAttemptInput) =>
      createExamAttempt(goal.id, input),
    onSuccess: async () => {
      setNewExam({
        title: "",
        score: "",
        passed: true,
        takenOn: currentLearningDate ?? "",
      });
      await refresh();
    },
    onError: fail,
  });
  const deleteExamMutation = useMutation({
    mutationFn: (attemptId: string) => deleteExamAttempt(attemptId),
    onSuccess: refresh,
    onError: fail,
  });

  const addCheckpointMutation = useMutation({
    mutationFn: (input: { title: string; dueDate: string | null; note: string }) =>
      createCheckpoint(goal.id, input),
    onSuccess: async () => {
      setNewCheckpoint({ title: "", dueDate: "", note: "" });
      await refresh();
    },
    onError: fail,
  });
  const updateCheckpointMutation = useMutation({
    mutationFn: (input: {
      checkpointId: string;
      title: string;
      dueDate: string | null;
      note: string;
    }) =>
      updateCheckpoint(input.checkpointId, {
        title: input.title,
        dueDate: input.dueDate,
        note: input.note,
      }),
    onSuccess: async () => {
      setEditingCheckpointId(null);
      await refresh();
    },
    onError: fail,
  });
  const deleteCheckpointMutation = useMutation({
    mutationFn: (checkpointId: string) => deleteCheckpoint(checkpointId),
    onSuccess: refresh,
    onError: fail,
  });

  const completeMutation = useMutation({
    mutationFn: () => completeGoal(goal.id),
    onSuccess: async () => {
      setConfirm(null);
      await refresh();
    },
    onError: fail,
  });
  const reopenMutation = useMutation({
    mutationFn: () => reopenGoal(goal.id),
    onSuccess: async () => {
      setConfirm(null);
      await refresh();
    },
    onError: fail,
  });

  const handleAddItem = (): void => {
    const title = newItemTitle.trim();
    if (!title) {
      setError("清单项标题不能为空。");
      return;
    }
    if (title.length > 200) {
      setError("清单项标题不能超过 200 个字符。");
      return;
    }
    addItemMutation.mutate(title);
  };

  const startEditItem = (item: GoalChecklistItem): void => {
    setError(null);
    setEditingItemId(item.id);
    setItemDraft({
      title: item.title,
      isRequired: item.isRequired,
      weight: String(item.weight),
    });
  };

  const saveItem = (itemId: string): void => {
    const title = itemDraft.title.trim();
    const weight = parsePositiveNumber(itemDraft.weight);
    if (!title) {
      setError("清单项标题不能为空。");
      return;
    }
    if (title.length > 200) {
      setError("清单项标题不能超过 200 个字符。");
      return;
    }
    if (weight == null) {
      setError("权重必须是大于 0 的数字。");
      return;
    }
    updateItemMutation.mutate({
      itemId,
      input: { title, isRequired: itemDraft.isRequired, weight },
    });
  };

  const handleAddExam = (): void => {
    if (!newExam.takenOn) {
      setError("请选择考试日期。");
      return;
    }
    let scorePercent: number | null = null;
    if (newExam.score.trim() !== "") {
      const parsed = Number(newExam.score);
      if (!Number.isFinite(parsed) || parsed < 0 || parsed > 100) {
        setError("分数百分比必须在 0 到 100 之间。");
        return;
      }
      scorePercent = parsed;
    }
    const title = newExam.title.trim();
    if (title.length > 120) {
      setError("考试名称不能超过 120 个字符。");
      return;
    }
    addExamMutation.mutate({
      passed: newExam.passed,
      takenOn: newExam.takenOn,
      ...(title ? { title } : {}),
      ...(scorePercent != null ? { scorePercent } : {}),
    });
  };

  const handleAddCheckpoint = (): void => {
    const title = newCheckpoint.title.trim();
    if (!title) {
      setError("检查点标题不能为空。");
      return;
    }
    if (title.length > 200) {
      setError("检查点标题不能超过 200 个字符。");
      return;
    }
    addCheckpointMutation.mutate({
      title,
      dueDate: newCheckpoint.dueDate || null,
      note: newCheckpoint.note.trim(),
    });
  };

  const startEditCheckpoint = (checkpoint: GoalCheckpoint): void => {
    setError(null);
    setEditingCheckpointId(checkpoint.id);
    setCheckpointDraft({
      title: checkpoint.title,
      dueDate: checkpoint.dueDate ?? "",
      note: checkpoint.note,
    });
  };

  const saveCheckpoint = (checkpointId: string): void => {
    const title = checkpointDraft.title.trim();
    if (!title) {
      setError("检查点标题不能为空。");
      return;
    }
    if (title.length > 200) {
      setError("检查点标题不能超过 200 个字符。");
      return;
    }
    updateCheckpointMutation.mutate({
      checkpointId,
      title,
      dueDate: checkpointDraft.dueDate || null,
      note: checkpointDraft.note.trim(),
    });
  };

  const unavailable = unsupportedCriterion(goal);
  const completeDisabled = !goal.progress.achieved || unavailable;
  const completeHint = unavailable
    ? "该目标标准在后续版本接入，V0.2 不能确认完成。"
    : "所有必需项完成后才能确认完成。";

  return (
    <article className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h3 className="break-words text-sm font-semibold text-slate-950">
              {goal.title}
            </h3>
            <span className={`${badgeClass} bg-emerald-50 text-emerald-700`}>
              {criterionTypeLabels[goal.criterionType]}
            </span>
            <span
              className={`${badgeClass} ${
                completed
                  ? "bg-emerald-600 text-white"
                  : "bg-white text-slate-600 ring-1 ring-inset ring-slate-200"
              }`}
            >
              {completed ? "已完成" : "进行中"}
            </span>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              {goal.isRequired ? "必需" : "可选"}
            </span>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              权重 {goal.weight}
            </span>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              {effectivePriorityLabel(goal.effectivePriority, goal.priority)}
            </span>
            {stageName ? (
              <span className={`${badgeClass} bg-sky-50 text-sky-700`}>
                阶段 · {stageName}
              </span>
            ) : null}
            {goal.parentGoalId ? (
              <span className={`${badgeClass} bg-amber-50 text-amber-800`}>
                子目标
              </span>
            ) : null}
          </div>
          {goal.description ? (
            <p className="mt-2 whitespace-pre-wrap text-xs leading-5 text-slate-500">
              {goal.description}
            </p>
          ) : null}
          <p className="mt-2 text-xs text-slate-500">
            {goal.dueDate ? `截止 ${goal.dueDate}` : "未设截止日期"}
            {goal.completedAt
              ? ` · 完成于 ${formatDateTime(goal.completedAt, timezone)}`
              : ""}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          {!completed ? (
            <>
              <button
                type="button"
                onClick={() => onEdit(goal)}
                className={smallButtonClass}
              >
                编辑目标
              </button>
              <button
                type="button"
                onClick={() => onAddSubgoal(goal)}
                className={smallButtonClass}
              >
                添加子目标
              </button>
              <button
                type="button"
                onClick={() => {
                  setError(null);
                  setConfirm("complete");
                }}
                disabled={completeDisabled}
                title={completeHint}
                className={primaryButtonClass}
              >
                确认完成
              </button>
            </>
          ) : (
            <button
              type="button"
              onClick={() => {
                setError(null);
                setConfirm("reopen");
              }}
              className={smallButtonClass}
            >
              重开目标
            </button>
          )}
        </div>
      </div>

      <div className="mt-3 space-y-2">
        <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-500">
          <span>{progressSummary(goal.progress)}</span>
          {goal.criterionType === "quantity" ? (
            <span>
              {quantitySummary(
                goal.currentValue,
                goal.targetValue,
                goal.unit,
              )}
            </span>
          ) : (
            <span>{progressCountText(goal.progress)}</span>
          )}
        </div>
        <ProgressBar percent={goal.progress.percent} />
        {goal.progress.pendingConfirmation && !completed ? (
          <p className="text-xs font-medium text-amber-700">
            所有必需项已完成，请确认目标完成。
          </p>
        ) : null}
        {unavailable && !completed ? (
          <p className="text-xs leading-5 text-slate-500">
            {criterionTypeHelp[goal.criterionType]}
          </p>
        ) : null}
      </div>

      <div className="mt-3">
        <EntityTags
          entityType="goal"
          entityId={goal.id}
          projectId={goal.projectId}
          canEdit={!completed}
        />
      </div>

      {error ? (
        <div className="mt-3">
          <Alert>{error}</Alert>
        </div>
      ) : null}

      {supportsChecklist(goal) ? (
        <section className="mt-4 border-t border-slate-100 pt-3">
          <div className="flex items-center justify-between gap-2">
            <h4 className="text-xs font-semibold uppercase tracking-wide text-slate-500">
              清单项
            </h4>
            <span className="text-xs text-slate-400">
              {goal.checklistItems.length} 项
            </span>
          </div>
          {goal.checklistItems.length > 0 ? (
            <ul className="mt-2 space-y-2">
              {goal.checklistItems.map((item) => (
                <li
                  key={item.id}
                  className="rounded-xl border border-slate-200 px-3 py-2"
                >
                  {editingItemId === item.id ? (
                    <div className="space-y-2">
                      <input
                        value={itemDraft.title}
                        onChange={(event) =>
                          setItemDraft((draft) => ({
                            ...draft,
                            title: event.target.value,
                          }))
                        }
                        aria-label="清单项标题"
                        className={inputClass}
                      />
                      <div className="flex flex-wrap items-center gap-3">
                        <label className="flex items-center gap-1.5 text-xs text-slate-600">
                          <input
                            type="checkbox"
                            checked={itemDraft.isRequired}
                            onChange={(event) =>
                              setItemDraft((draft) => ({
                                ...draft,
                                isRequired: event.target.checked,
                              }))
                            }
                            className="h-4 w-4 rounded border-slate-300 text-emerald-600"
                          />
                          必需
                        </label>
                        <label className="flex items-center gap-1.5 text-xs text-slate-600">
                          权重
                          <input
                            type="number"
                            min="0.1"
                            step="0.1"
                            value={itemDraft.weight}
                            onChange={(event) =>
                              setItemDraft((draft) => ({
                                ...draft,
                                weight: event.target.value,
                              }))
                            }
                            className={`${inputClass} w-24 py-1`}
                          />
                        </label>
                        <button
                          type="button"
                          onClick={() => saveItem(item.id)}
                          disabled={updateItemMutation.isPending}
                          className={smallButtonClass}
                        >
                          保存
                        </button>
                        <button
                          type="button"
                          onClick={() => setEditingItemId(null)}
                          className={smallButtonClass}
                        >
                          取消
                        </button>
                      </div>
                    </div>
                  ) : (
                    <div className="flex flex-wrap items-start justify-between gap-2">
                      <label className="flex min-w-0 flex-1 items-start gap-2 text-xs leading-5 text-slate-700">
                        <input
                          type="checkbox"
                          checked={item.done}
                          disabled={completed || toggleItemMutation.isPending}
                          onChange={(event) =>
                            toggleItemMutation.mutate({
                              itemId: item.id,
                              done: event.target.checked,
                            })
                          }
                          className="mt-0.5 h-4 w-4 shrink-0 rounded border-slate-300 text-emerald-600"
                        />
                        <span
                          className={
                            item.done
                              ? "break-words line-through text-slate-400"
                              : "break-words"
                          }
                        >
                          {item.title}
                        </span>
                        <span className={`${badgeClass} bg-slate-100 text-slate-500`}>
                          {item.isRequired ? "必需" : "可选"}
                        </span>
                        <span className={`${badgeClass} bg-slate-100 text-slate-500`}>
                          权重 {item.weight}
                        </span>
                      </label>
                      {!completed ? (
                        <div className="flex shrink-0 gap-1">
                          <button
                            type="button"
                            onClick={() => startEditItem(item)}
                            className={smallButtonClass}
                          >
                            改
                          </button>
                          <button
                            type="button"
                            onClick={() => deleteItemMutation.mutate(item.id)}
                            disabled={deleteItemMutation.isPending}
                            className={smallDangerButtonClass}
                          >
                            删
                          </button>
                        </div>
                      ) : null}
                    </div>
                  )}
                </li>
              ))}
            </ul>
          ) : (
            <p className="mt-2 text-xs text-slate-400">暂无清单项。</p>
          )}
          {!completed ? (
            <div className="mt-2 flex flex-wrap gap-2">
              <label className="sr-only" htmlFor={`new-item-${goal.id}`}>
                新增清单项
              </label>
              <input
                id={`new-item-${goal.id}`}
                value={newItemTitle}
                onChange={(event) => setNewItemTitle(event.target.value)}
                placeholder="新增清单项（默认必需、权重 1）"
                maxLength={200}
                className={`${inputClass} min-w-0 flex-1`}
                onKeyDown={(event) => {
                  if (event.key === "Enter") {
                    event.preventDefault();
                    handleAddItem();
                  }
                }}
              />
              <button
                type="button"
                onClick={handleAddItem}
                disabled={addItemMutation.isPending}
                className={smallButtonClass}
              >
                添加清单项
              </button>
            </div>
          ) : null}
        </section>
      ) : null}

      {goal.criterionType === "exam" ? (
        <section className="mt-4 border-t border-slate-100 pt-3">
          <div className="flex items-center justify-between gap-2">
            <h4 className="text-xs font-semibold uppercase tracking-wide text-slate-500">
              考试记录
            </h4>
            <span className="text-xs text-slate-400">
              以最近一次结果为准
            </span>
          </div>
          {goal.examAttempts.length > 0 ? (
            <ul className="mt-2 space-y-2">
              {goal.examAttempts.map((attempt) => (
                <li
                  key={attempt.id}
                  className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-200 px-3 py-2 text-xs text-slate-600"
                >
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-medium text-slate-800">
                      {attempt.title || "考试"}
                    </span>
                    <span>{attempt.takenOn}</span>
                    <span
                      className={`${badgeClass} ${
                        attempt.passed
                          ? "bg-emerald-100 text-emerald-800"
                          : "bg-rose-100 text-rose-800"
                      }`}
                    >
                      {attempt.passed ? "通过" : "未通过"}
                    </span>
                    {attempt.scorePercent != null ? (
                      <span>{attempt.scorePercent}%</span>
                    ) : null}
                  </div>
                  {!completed ? (
                    <button
                      type="button"
                      onClick={() => deleteExamMutation.mutate(attempt.id)}
                      disabled={deleteExamMutation.isPending}
                      className={smallDangerButtonClass}
                    >
                      删除
                    </button>
                  ) : null}
                </li>
              ))}
            </ul>
          ) : (
            <p className="mt-2 text-xs text-slate-400">暂无考试记录。</p>
          )}
          {!completed ? (
            <div className="mt-2 flex flex-wrap items-end gap-2">
              <label className="min-w-32 flex-1 text-xs text-slate-500">
                名称（可选）
                <input
                  value={newExam.title}
                  onChange={(event) =>
                    setNewExam((draft) => ({
                      ...draft,
                      title: event.target.value,
                    }))
                  }
                  placeholder="例如：第一次模拟"
                  maxLength={120}
                  className={`${inputClass} mt-1`}
                />
              </label>
              <label className="text-xs text-slate-500">
                考试日期
                <input
                  type="date"
                  value={newExam.takenOn}
                  onChange={(event) =>
                    setNewExam((draft) => ({
                      ...draft,
                      takenOn: event.target.value,
                    }))
                  }
                  className={`${inputClass} mt-1 w-36`}
                />
              </label>
              <label className="text-xs text-slate-500">
                分数（0–100）
                <input
                  type="number"
                  min="0"
                  max="100"
                  step="0.1"
                  value={newExam.score}
                  onChange={(event) =>
                    setNewExam((draft) => ({
                      ...draft,
                      score: event.target.value,
                    }))
                  }
                  className={`${inputClass} mt-1 w-28`}
                />
              </label>
              <label className="flex h-10 items-center gap-1.5 text-xs text-slate-600">
                <input
                  type="checkbox"
                  checked={newExam.passed}
                  onChange={(event) =>
                    setNewExam((draft) => ({
                      ...draft,
                      passed: event.target.checked,
                    }))
                  }
                  className="h-4 w-4 rounded border-slate-300 text-emerald-600"
                />
                通过
              </label>
              <button
                type="button"
                onClick={handleAddExam}
                disabled={addExamMutation.isPending}
                className={smallButtonClass}
              >
                添加考试记录
              </button>
            </div>
          ) : null}
        </section>
      ) : null}

      <section className="mt-4 border-t border-slate-100 pt-3">
        <div className="flex items-center justify-between gap-2">
          <h4 className="text-xs font-semibold uppercase tracking-wide text-slate-500">
            检查点
          </h4>
          <span className="text-xs text-slate-400">
            不参与目标进度
          </span>
        </div>
        {goal.checkpoints.length > 0 ? (
          <ul className="mt-2 space-y-2">
            {goal.checkpoints.map((checkpoint) => (
              <li
                key={checkpoint.id}
                className="rounded-xl border border-slate-200 px-3 py-2"
              >
                {editingCheckpointId === checkpoint.id ? (
                  <div className="space-y-2">
                    <input
                      value={checkpointDraft.title}
                      onChange={(event) =>
                        setCheckpointDraft((draft) => ({
                          ...draft,
                          title: event.target.value,
                        }))
                      }
                      aria-label="检查点标题"
                      maxLength={200}
                      className={inputClass}
                    />
                    <div className="flex flex-wrap gap-2">
                      <input
                        type="date"
                        value={checkpointDraft.dueDate}
                        onChange={(event) =>
                          setCheckpointDraft((draft) => ({
                            ...draft,
                            dueDate: event.target.value,
                          }))
                        }
                        aria-label="检查点日期"
                        className={`${inputClass} w-40`}
                      />
                      <input
                        value={checkpointDraft.note}
                        onChange={(event) =>
                          setCheckpointDraft((draft) => ({
                            ...draft,
                            note: event.target.value,
                          }))
                        }
                        aria-label="检查点备注"
                        placeholder="备注"
                        className={`${inputClass} min-w-0 flex-1`}
                      />
                    </div>
                    <div className="flex gap-2">
                      <button
                        type="button"
                        onClick={() => saveCheckpoint(checkpoint.id)}
                        disabled={updateCheckpointMutation.isPending}
                        className={smallButtonClass}
                      >
                        保存
                      </button>
                      <button
                        type="button"
                        onClick={() => setEditingCheckpointId(null)}
                        className={smallButtonClass}
                      >
                        取消
                      </button>
                    </div>
                  </div>
                ) : (
                  <div className="flex flex-wrap items-start justify-between gap-2 text-xs text-slate-600">
                    <div className="min-w-0">
                      <p className="break-words font-medium text-slate-800">
                        {checkpoint.title}
                      </p>
                      <p className="mt-1 text-slate-500">
                        {checkpoint.dueDate
                          ? `截止 ${checkpoint.dueDate}`
                          : "未设日期"}
                        {checkpoint.note ? ` · ${checkpoint.note}` : ""}
                      </p>
                    </div>
                    {!completed ? (
                      <div className="flex gap-1">
                        <button
                          type="button"
                          onClick={() => startEditCheckpoint(checkpoint)}
                          className={smallButtonClass}
                        >
                          改
                        </button>
                        <button
                          type="button"
                          onClick={() =>
                            deleteCheckpointMutation.mutate(checkpoint.id)
                          }
                          disabled={deleteCheckpointMutation.isPending}
                          className={smallDangerButtonClass}
                        >
                          删
                        </button>
                      </div>
                    ) : null}
                  </div>
                )}
              </li>
            ))}
          </ul>
        ) : (
          <p className="mt-2 text-xs text-slate-400">暂无检查点。</p>
        )}
        {!completed ? (
          <div className="mt-2 flex flex-wrap items-end gap-2">
            <label className="min-w-32 flex-1 text-xs text-slate-500">
              标题
              <input
                value={newCheckpoint.title}
                onChange={(event) =>
                  setNewCheckpoint((draft) => ({
                    ...draft,
                    title: event.target.value,
                  }))
                }
                placeholder="例如：完成第一轮复习"
                maxLength={200}
                className={`${inputClass} mt-1`}
              />
            </label>
            <label className="text-xs text-slate-500">
              日期
              <input
                type="date"
                value={newCheckpoint.dueDate}
                onChange={(event) =>
                  setNewCheckpoint((draft) => ({
                    ...draft,
                    dueDate: event.target.value,
                  }))
                }
                className={`${inputClass} mt-1 w-40`}
              />
            </label>
            <label className="min-w-32 flex-1 text-xs text-slate-500">
              备注
              <input
                value={newCheckpoint.note}
                onChange={(event) =>
                  setNewCheckpoint((draft) => ({
                    ...draft,
                    note: event.target.value,
                  }))
                }
                placeholder="可选"
                className={`${inputClass} mt-1`}
              />
            </label>
            <button
              type="button"
              onClick={handleAddCheckpoint}
              disabled={addCheckpointMutation.isPending}
              className={smallButtonClass}
            >
              添加检查点
            </button>
          </div>
        ) : null}
      </section>

      <ConfirmDialog
        open={confirm === "complete"}
        title="确认完成目标"
        message="完成后会保存当前目标结构、清单项与进度快照，并停止编辑该目标。可以在之后重开。"
        confirmLabel="确认完成"
        pending={completeMutation.isPending}
        error={error}
        onCancel={() => setConfirm(null)}
        onConfirm={() => completeMutation.mutate()}
      />
      <ConfirmDialog
        open={confirm === "reopen"}
        title="重开目标"
        message="重开后目标恢复为进行中，可以继续更新清单项、考试记录、检查点与完成确认。"
        confirmLabel="确认重开"
        pending={reopenMutation.isPending}
        error={error}
        onCancel={() => setConfirm(null)}
        onConfirm={() => reopenMutation.mutate()}
      />
    </article>
  );
}
