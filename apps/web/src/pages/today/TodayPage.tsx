import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import { FocusPanel } from "../../features/focus/FocusPanel";
import { getCurrentFocus, startFocus, type FocusMode } from "../../features/focus/api";
import {
  cancelPlanItem,
  completePlanItem,
  getPlan,
  pinPlanItem,
  setQaMode,
  unpinPlanItem,
  updatePlanItem,
  type PlanItem,
} from "../../features/planning/api";
import { listQuestions } from "../../features/qa/api";
import { getArchive } from "../../features/records/api";
import { getOverviewStats } from "../../features/stats/api";
import { addDays, formatMinutes, formatTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { Modal } from "../../shared/ui/Modal";
import { PageHeader } from "../../shared/ui/PageHeader";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  badgeClass,
  cardClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
} from "../../shared/ui/styles";
import { AddPlanDialog } from "./AddPlanDialog";

const FOCUS_MODE_STORAGE_KEY = "learna.focusMode";
const menuItemClass =
  "block w-full whitespace-nowrap rounded-lg px-3 py-2 text-left text-sm text-slate-700 transition hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-40";
const menuDangerItemClass = `${menuItemClass} text-rose-700 hover:bg-rose-50`;

type AddPlanMode = "existing" | "new";
type MenuAction = {
  label: string;
  onSelect: () => void;
  disabled?: boolean;
  tone?: "danger";
};

function readStoredFocusMode(): FocusMode {
  if (typeof window === "undefined") return "timer";
  return window.localStorage.getItem(FOCUS_MODE_STORAGE_KEY) === "pomodoro"
    ? "pomodoro"
    : "timer";
}

function focusModeLabel(mode: FocusMode): string {
  return mode === "pomodoro" ? "番茄钟" : "标准计时";
}

function estimateLabel(item: PlanItem): string {
  if (item.task.estimatedMinutes == null) return "还没估时";
  const buffer =
    item.task.bufferMinutes > 0
      ? ` + 缓冲 ${item.task.bufferMinutes} 分钟`
      : "";
  return `估时 ${item.task.estimatedMinutes} 分钟${buffer}`;
}

function priorityLabel(item: PlanItem): string {
  return item.task.priority != null
    ? `P${item.task.priority}`
    : `P${item.task.effectivePriority}`;
}

function recommendationScore(
  item: PlanItem,
  remainingMinutes: number | null,
): number {
  const priority = item.task.effectivePriority ?? 5;
  const estimate = (item.task.estimatedMinutes ?? 30) + item.task.bufferMinutes;
  const fits =
    remainingMinutes != null &&
    remainingMinutes > 0 &&
    estimate <= remainingMinutes
      ? 12
      : 0;
  const started = item.task.actualMinutes > 0 ? 8 : 0;
  return (6 - priority) * 20 + fits + started;
}

function comparePlanItems(
  a: PlanItem,
  b: PlanItem,
  remainingMinutes: number | null,
): number {
  if (Boolean(a.pinnedAt) !== Boolean(b.pinnedAt)) {
    return a.pinnedAt ? -1 : 1;
  }
  const score =
    recommendationScore(b, remainingMinutes) -
    recommendationScore(a, remainingMinutes);
  if (score !== 0) return score;
  return a.createdAt.localeCompare(b.createdAt);
}

function recommendationReason(
  item: PlanItem,
  remainingMinutes: number | null,
): string {
  if (item.task.actualMinutes > 0) {
    return "上次已经投入过，先接着推进会比重新开始更容易。";
  }
  const estimate = (item.task.estimatedMinutes ?? 30) + item.task.bufferMinutes;
  if (remainingMinutes != null && remainingMinutes > 0 && estimate <= remainingMinutes) {
    return "按优先级和预计用时，它能放进今天的剩余时间。";
  }
  return "按优先级，它是今天最值得先推进的一件事。";
}

function formatPercent(percent: number | null): string {
  return percent === null ? "—" : `${percent}%`;
}

export function TodayPage() {
  const { user, currentLearningDate } = useAuth();
  const queryClient = useQueryClient();
  const today = currentLearningDate ?? "";
  const [arrangeOpen, setArrangeOpen] = useState(false);
  const [arrangeMode, setArrangeMode] = useState<AddPlanMode>("existing");
  const [openMenu, setOpenMenu] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);
  const [qaPreviewOpen, setQaPreviewOpen] = useState(false);
  const [qaError, setQaError] = useState<string | null>(null);
  const [preferredMode, setPreferredMode] =
    useState<FocusMode>(readStoredFocusMode);

  const statsQuery = useQuery({
    queryKey: ["stats", "overview"],
    queryFn: getOverviewStats,
    enabled: Boolean(today),
  });
  const planQuery = useQuery({
    queryKey: ["plan", today],
    queryFn: () => getPlan({ date: today }),
    enabled: Boolean(today),
  });
  const archiveQuery = useQuery({
    queryKey: ["archive", today],
    queryFn: () => getArchive(today),
    enabled: Boolean(today),
  });
  const focusQuery = useQuery({
    queryKey: ["focus", "current"],
    queryFn: getCurrentFocus,
    refetchInterval: 60_000,
    enabled: Boolean(today),
  });
  const openQuestionsQuery = useQuery({
    queryKey: ["qa", "open"],
    queryFn: () => listQuestions({ status: "open" }),
    enabled: Boolean(today),
  });

  const refreshPlanQueries = async () => {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["plan"] }),
      queryClient.invalidateQueries({ queryKey: ["projects"] }),
      queryClient.invalidateQueries({ queryKey: ["project"] }),
      queryClient.invalidateQueries({ queryKey: ["projectStats"] }),
      queryClient.invalidateQueries({ queryKey: ["stats"] }),
      queryClient.invalidateQueries({ queryKey: ["archive"] }),
    ]);
  };

  const planAction = useMutation({
    mutationFn: async (input: {
      kind: "complete" | "postpone" | "cancel";
      item: PlanItem;
      targetDate?: string;
    }) => {
      if (input.kind === "complete") {
        await completePlanItem(input.item.id);
      } else if (input.kind === "postpone") {
        await updatePlanItem(
          input.item.id,
          input.targetDate ?? addDays(today, 1),
        );
      } else {
        await cancelPlanItem(input.item.id);
      }
    },
    onSuccess: async () => {
      setActionError(null);
      await refreshPlanQueries();
    },
    onError: (caught) => setActionError(errorMessage(caught)),
  });

  const pinAction = useMutation({
    mutationFn: (input: { item: PlanItem; pin: boolean }) =>
      input.pin ? pinPlanItem(input.item.id) : unpinPlanItem(input.item.id),
    onSuccess: async () => {
      setActionError(null);
      await refreshPlanQueries();
    },
    onError: (caught) => setActionError(errorMessage(caught)),
  });

  const focusStart = useMutation({
    mutationFn: (input: { taskId: string; mode: FocusMode }) =>
      startFocus(input.taskId, input.mode),
    onSuccess: async () => {
      setActionError(null);
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["focus"] }),
        refreshPlanQueries(),
      ]);
    },
    onError: (caught) => setActionError(errorMessage(caught)),
  });

  const qaModeAction = useMutation({
    mutationFn: (enabled: boolean) => setQaMode(today, enabled),
    onSuccess: async () => {
      setQaError(null);
      setQaPreviewOpen(false);
      await Promise.all([
        refreshPlanQueries(),
        queryClient.invalidateQueries({ queryKey: ["qa"] }),
      ]);
    },
    onError: (caught) => setQaError(errorMessage(caught)),
  });

  if (!today) {
    return <LoadingState label="正在确定当前学习日…" />;
  }

  const qaMode = planQuery.data?.qaMode ?? false;
  const openQuestions = openQuestionsQuery.data?.questions ?? [];
  const items = planQuery.data?.items ?? [];
  const overdueItems = planQuery.data?.overdueItems ?? [];
  const capacity = planQuery.data?.capacity;
  const reviewLoad = planQuery.data?.reviewLoad;
  const archive = archiveQuery.data;
  const activeFocus = focusQuery.data ?? null;
  const entryCount =
    archive?.sections.reduce((sum, section) => sum + section.entries.length, 0) ??
    0;

  const plannedItems = items.filter((item) => item.status === "planned");
  const executableItems = plannedItems.filter((item) => item.dependenciesMet);
  const blockedItems = plannedItems.filter((item) => !item.dependenciesMet);
  const doneItems = items.filter((item) => item.status === "done");
  const remainingBudget = capacity?.configured ? capacity.remainingMinutes : null;
  const sortedExecutable = [...executableItems].sort((a, b) =>
    comparePlanItems(a, b, remainingBudget),
  );
  const pinnedMain = sortedExecutable.find((item) => item.pinnedAt) ?? null;
  const recommendedMain = sortedExecutable[0] ?? null;
  const focusItem = activeFocus
    ? ([...items, ...overdueItems].find(
        (item) => item.task.id === activeFocus.taskId,
      ) ?? null)
    : null;
  const mainItem = activeFocus ? focusItem : pinnedMain ?? recommendedMain;
  const mainSource: "focus" | "pinned" | "recommended" | null = activeFocus
    ? "focus"
    : pinnedMain
      ? "pinned"
      : recommendedMain
        ? "recommended"
        : null;
  const mainItemId = mainItem?.id ?? null;
  const queueItems = plannedItems
    .filter((item) => item.id !== mainItemId)
    .sort((a, b) => {
      if (a.dependenciesMet !== b.dependenciesMet) {
        return a.dependenciesMet ? -1 : 1;
      }
      return comparePlanItems(a, b, remainingBudget);
    });
  const actionBusy =
    planAction.isPending || pinAction.isPending || focusStart.isPending;

  function openArrange(mode: AddPlanMode) {
    setArrangeMode(mode);
    setArrangeOpen(true);
  }

  function startFocusWithMode(item: PlanItem, mode: FocusMode) {
    setActionError(null);
    setPreferredMode(mode);
    window.localStorage.setItem(FOCUS_MODE_STORAGE_KEY, mode);
    focusStart.mutate({ taskId: item.task.id, mode });
  }

  function handleComplete(item: PlanItem) {
    setActionError(null);
    planAction.mutate({ kind: "complete", item });
  }

  function handlePostpone(item: PlanItem, targetDate?: string) {
    setActionError(null);
    planAction.mutate({ kind: "postpone", item, targetDate });
  }

  function handleCancel(item: PlanItem) {
    setActionError(null);
    planAction.mutate({ kind: "cancel", item });
  }

  function handlePin(item: PlanItem, pin: boolean) {
    setActionError(null);
    pinAction.mutate({ item, pin });
  }

  function renderMenu(
    id: string,
    label: string,
    actions: MenuAction[],
    disabled = false,
  ) {
    const open = openMenu === id;
    return (
      <div
        className="relative"
        onBlur={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
            setOpenMenu((current) => (current === id ? null : current));
          }
        }}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            setOpenMenu((current) => (current === id ? null : current));
          }
        }}
      >
        <button
          type="button"
          disabled={disabled}
          aria-haspopup="menu"
          aria-expanded={open}
          onClick={() => setOpenMenu(open ? null : id)}
          className={smallButtonClass}
        >
          {label}
        </button>
        {open ? (
          <div
            role="menu"
            className="absolute right-0 z-20 mt-2 min-w-44 rounded-xl border border-slate-200 bg-white p-1.5 shadow-lg"
          >
            {actions.map((action) => (
              <button
                key={action.label}
                type="button"
                role="menuitem"
                disabled={action.disabled}
                onClick={() => {
                  setOpenMenu(null);
                  action.onSelect();
                }}
                className={
                  action.tone === "danger" ? menuDangerItemClass : menuItemClass
                }
              >
                {action.label}
              </button>
            ))}
          </div>
        ) : null}
      </div>
    );
  }

  function renderPlanItem(item: PlanItem, overdue = false) {
    const pending =
      planAction.isPending && planAction.variables?.item.id === item.id;
    const focusPending =
      focusStart.isPending && focusStart.variables?.taskId === item.task.id;
    const planned = item.status === "planned";
    const blocked = !item.dependenciesMet;
    const rowBusy = actionBusy || pending || focusPending;

    const actions: MenuAction[] = [];
    if (planned) {
      if (overdue) {
        actions.push({
          label: "开始专注",
          onSelect: () => startFocusWithMode(item, preferredMode),
          disabled: blocked || Boolean(activeFocus) || actionBusy,
        });
      } else {
        actions.push({
          label: item.pinnedAt ? "取消主任务" : "设为今日主任务",
          onSelect: () => handlePin(item, !item.pinnedAt),
          disabled:
            pinAction.isPending ||
            planAction.isPending ||
            (!item.pinnedAt && (blocked || activeFocus !== null)),
        });
      }
      actions.push({
        label: "直接完成",
        onSelect: () => handleComplete(item),
        disabled: blocked || planAction.isPending,
      });
      actions.push({
        label: "顺延到次日",
        onSelect: () => handlePostpone(item, addDays(today, 1)),
        disabled: planAction.isPending,
      });
      actions.push({
        label: "取消安排",
        onSelect: () => handleCancel(item),
        disabled: planAction.isPending,
        tone: "danger",
      });
    }

    return (
      <li
        key={item.id}
        className={`rounded-xl border border-slate-200/80 bg-white px-4 py-3 ${
          overdue ? "border-amber-200/70 bg-amber-50/30" : ""
        }`}
      >
        <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-2">
              <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
                {item.project.name}
              </span>
              <p className="text-sm font-medium text-slate-900">
                {item.task.title}
              </p>
              {overdue || item.overdue ? (
                <span className={`${badgeClass} bg-amber-50 text-amber-800`}>
                  逾期
                </span>
              ) : null}
              {blocked ? (
                <span className={`${badgeClass} bg-amber-50 text-amber-800`}>
                  依赖未完成
                </span>
              ) : null}
              {item.pinnedAt && !overdue ? (
                <span className={`${badgeClass} bg-emerald-50 text-emerald-700`}>
                  已置顶
                </span>
              ) : null}
            </div>
            <p className="mt-1.5 text-xs text-slate-500">
              {overdue ? `原计划 ${item.plannedFor} · ` : ""}
              {estimateLabel(item)} · {priorityLabel(item)}
              {item.task.dependsOnTaskIds.length > 0
                ? ` · 前置 ${item.task.dependsOnTaskIds.length} 项`
                : ""}
              {item.task.actualMinutes > 0
                ? ` · 已专注 ${formatMinutes(item.task.actualMinutes)}`
                : ""}
            </p>
            {blocked ? (
              <p className="mt-1.5 text-xs leading-5 text-amber-700">
                需要先完成前置任务，才能完成或设为主任务。
              </p>
            ) : null}
          </div>
          {planned ? (
            <div className="flex shrink-0 flex-wrap items-center gap-2 sm:justify-end">
              {overdue ? (
                <button
                  type="button"
                  disabled={pending || actionBusy}
                  onClick={() => handlePostpone(item, today)}
                  className={smallButtonClass}
                >
                  {pending ? "处理中…" : "移到今天"}
                </button>
              ) : (
                <button
                  type="button"
                  disabled={blocked || Boolean(activeFocus) || rowBusy}
                  title={
                    blocked
                      ? "请先完成前置任务"
                      : activeFocus
                        ? "先完成或取消当前专注"
                        : `按上次方式：${focusModeLabel(preferredMode)}`
                  }
                  onClick={() => startFocusWithMode(item, preferredMode)}
                  className={smallButtonClass}
                >
                  {focusPending ? "启动中…" : "开始专注"}
                </button>
              )}
              {renderMenu(`row-menu-${item.id}`, "更多", actions, rowBusy)}
            </div>
          ) : null}
        </div>
      </li>
    );
  }

  function renderMainSection() {
    if (planQuery.isPending) {
      return (
        <section className={cardClass}>
          <LoadingState label="正在准备今天的主任务…" />
        </section>
      );
    }
    if (planQuery.isError) {
      return (
        <ErrorState
          message={errorMessage(planQuery.error)}
          onRetry={() => void planQuery.refetch()}
        />
      );
    }

    if (activeFocus) {
      return (
        <section
          className={`${cardClass} ${
            activeFocus.pausedAt
              ? "border-amber-200/80 bg-gradient-to-br from-amber-50/60 via-white to-white"
              : "border-emerald-200/80 bg-gradient-to-br from-emerald-50/80 via-white to-white"
          }`}
        >
          <div className="flex flex-col gap-5 lg:flex-row lg:items-center lg:justify-between">
            <div className="min-w-0">
              <div className="flex flex-wrap items-center gap-2">
                <span
                  className={`${badgeClass} ${
                    activeFocus.pausedAt
                      ? "bg-amber-100 text-amber-800"
                      : "bg-emerald-100 text-emerald-800"
                  }`}
                >
                  {activeFocus.pausedAt ? "专注已暂停" : "专注进行中"}
                </span>
                <span className={`${badgeClass} bg-white text-slate-600`}>
                  {activeFocus.projectName}
                </span>
                <span className={`${badgeClass} bg-white text-slate-600`}>
                  {focusModeLabel(activeFocus.mode)}
                </span>
              </div>
              <h2 className="mt-3 break-words text-2xl font-semibold leading-snug tracking-tight text-slate-950">
                {activeFocus.taskTitle}
              </h2>
              <p className="mt-2 text-sm leading-6 text-slate-600">
                开始于 {formatTime(activeFocus.startedAt, user?.timezone ?? "UTC")}
                {activeFocus.pausedAt
                  ? "，计时已暂停；回到当前专注后可以继续计时。"
                  : "，先回到当前专注；结束后会记入今天的学习记录。"}
              </p>
            </div>
            <button
              type="button"
              onClick={() =>
                document
                  .getElementById("today-focus")
                  ?.scrollIntoView({ behavior: "smooth", block: "start" })
              }
              className={primaryButtonClass}
            >
              {activeFocus.pausedAt ? "回到专注" : "继续专注"}
            </button>
          </div>
        </section>
      );
    }

    if (!mainItem || mainSource === null) {
      if (blockedItems.length > 0) {
        return (
          <section className={cardClass}>
            <EmptyState
              title="现在还没有可以开始的任务"
              description="当前计划都还需要先完成前置任务。可以先去项目里处理前置，或者临时加练一项。"
              action={
                <div className="flex flex-wrap justify-center gap-2">
                  <Link to="/projects" className={secondaryButtonClass}>
                    查看项目
                  </Link>
                  <button
                    type="button"
                    onClick={() => openArrange("new")}
                    className={primaryButtonClass}
                  >
                    临时加练
                  </button>
                </div>
              }
            />
          </section>
        );
      }
      if (doneItems.length > 0) {
        return (
          <section className={cardClass}>
            <EmptyState
              title="今天的计划已经全部完成"
              description="可以再安排一项，或者把剩下的时间留给自由练习。"
              action={
                <div className="flex flex-wrap justify-center gap-2">
                  <button
                    type="button"
                    onClick={() => openArrange("existing")}
                    className={primaryButtonClass}
                  >
                    安排新任务
                  </button>
                  <button
                    type="button"
                    onClick={() => openArrange("new")}
                    className={secondaryButtonClass}
                  >
                    临时加练
                  </button>
                </div>
              }
            />
          </section>
        );
      }
      return (
        <section className={cardClass}>
          <EmptyState
            title="今天还没有安排"
            description={
              overdueItems.length > 0
                ? "可以先处理下面的逾期计划，或者从项目里挑选一项，或者临时加练。"
                : "从项目里挑选一项，或者临时加练一件；不用一次把今天排满。"
            }
            action={
              <div className="flex flex-wrap justify-center gap-2">
                <button
                  type="button"
                  onClick={() => openArrange("existing")}
                  className={primaryButtonClass}
                >
                  从项目挑选
                </button>
                <button
                  type="button"
                  onClick={() => openArrange("new")}
                  className={secondaryButtonClass}
                >
                  临时加练
                </button>
              </div>
            }
          />
        </section>
      );
    }

    const pending =
      planAction.isPending && planAction.variables?.item.id === mainItem.id;
    const focusPending =
      focusStart.isPending && focusStart.variables?.taskId === mainItem.task.id;
    const mainBusy =
      pending || focusPending || pinAction.isPending || planAction.isPending || focusStart.isPending;
    const mainActionItems: MenuAction[] = [
      {
        label: mainItem.pinnedAt ? "取消主任务" : "设为今日主任务",
        onSelect: () => handlePin(mainItem, !mainItem.pinnedAt),
        disabled: pinAction.isPending || planAction.isPending,
      },
      {
        label: "顺延到次日",
        onSelect: () => handlePostpone(mainItem, addDays(today, 1)),
        disabled: planAction.isPending,
      },
      {
        label: "取消安排",
        onSelect: () => handleCancel(mainItem),
        disabled: planAction.isPending,
        tone: "danger",
      },
    ];
    const modeActions: MenuAction[] = [
      {
        label: "标准计时",
        onSelect: () => startFocusWithMode(mainItem, "timer"),
        disabled: actionBusy,
      },
      {
        label: "番茄钟",
        onSelect: () => startFocusWithMode(mainItem, "pomodoro"),
        disabled: actionBusy,
      },
    ];

    return (
      <section
        className={`${cardClass} border-emerald-200/80 bg-gradient-to-br from-emerald-50/60 via-white to-white`}
      >
        <div className="flex flex-col gap-5 lg:flex-row lg:items-end lg:justify-between">
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-2">
              <span className={`${badgeClass} bg-emerald-100 text-emerald-800`}>
                {mainSource === "pinned" ? "今天先做这一件" : "建议从这里开始"}
              </span>
              <span className={`${badgeClass} bg-white text-slate-600`}>
                {mainItem.project.name}
              </span>
              <span className={`${badgeClass} bg-white text-slate-600`}>
                {priorityLabel(mainItem)}
              </span>
              {mainItem.pinnedAt ? (
                <span className={`${badgeClass} bg-white text-slate-600`}>
                  已置顶
                </span>
              ) : null}
            </div>
            <h2 className="mt-3 break-words text-2xl font-semibold leading-snug tracking-tight text-slate-950">
              {mainItem.task.title}
            </h2>
            <p className="mt-2 text-sm leading-6 text-slate-600">
              {mainSource === "pinned"
                ? "这是你设为今日主任务的一项，先把它推进。"
                : recommendationReason(mainItem, remainingBudget)}
            </p>
            <p className="mt-2 text-xs text-slate-500">
              {estimateLabel(mainItem)} · {priorityLabel(mainItem)}
              {mainItem.task.actualMinutes > 0
                ? ` · 已专注 ${formatMinutes(mainItem.task.actualMinutes)}`
                : ""}
            </p>
          </div>
          <div className="flex shrink-0 flex-wrap items-center gap-2 lg:justify-end">
            <button
              type="button"
              onClick={() => startFocusWithMode(mainItem, preferredMode)}
              disabled={mainBusy || Boolean(activeFocus)}
              title={`按上次方式：${focusModeLabel(preferredMode)}`}
              className={primaryButtonClass}
            >
              {focusPending ? "启动中…" : "开始专注"}
            </button>
            {renderMenu("main-mode", "计时方式", modeActions, mainBusy)}
            <button
              type="button"
              onClick={() => handleComplete(mainItem)}
              disabled={mainBusy}
              className={smallButtonClass}
            >
              {pending ? "处理中…" : "直接完成"}
            </button>
            {renderMenu("main-more", "更多", mainActionItems, mainBusy)}
          </div>
        </div>
        <p className="mt-3 text-xs text-slate-500">
          开始方式会记住上次选择（{focusModeLabel(preferredMode)}）。
        </p>
      </section>
    );
  }

  const usedMinutes =
    capacity && capacity.configured
      ? Math.max(0, capacity.availableMinutes - capacity.remainingMinutes)
      : 0;

  return (
    <div className="space-y-6">
      <PageHeader
        title="今日"
        description={user ? `${user.displayName}，今天是 ${today}。` : undefined}
        actions={
          qaMode ? undefined : (
            <button
              type="button"
              disabled={planQuery.isPending}
              onClick={() => {
                setQaError(null);
                setQaPreviewOpen(true);
              }}
              className={secondaryButtonClass}
            >
              今天只答疑
            </button>
          )
        }
      />

      {actionError ? <Alert>{actionError}</Alert> : null}
      {qaError && !qaPreviewOpen ? <Alert>{qaError}</Alert> : null}

      {qaMode ? null : renderMainSection()}

      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
        {qaMode ? (
          <section className={cardClass} data-qa-day="true">
            <div className="flex flex-wrap items-start justify-between gap-3">
              <div>
                <span className="inline-flex rounded-full bg-emerald-100 px-2.5 py-1 text-xs font-medium text-emerald-800">
                  答疑日
                </span>
                <h2 className="mt-2 text-lg font-semibold text-slate-950">今天只处理疑问</h2>
                <p className="mt-1 text-sm text-slate-500">
                  任务安排临时收起，原计划和已学记录不会改变；到期复习卡仍保留。
                </p>
              </div>
              <button
                type="button"
                className={secondaryButtonClass}
                disabled={qaModeAction.isPending}
                onClick={() => qaModeAction.mutate(false)}
              >
                恢复学习计划
              </button>
            </div>

            {activeFocus ? (
              <div className="mt-4 rounded-xl border border-sky-200 bg-sky-50/70 px-4 py-3 text-sm text-slate-700">
                你正在专注：<span className="font-medium">{activeFocus.taskTitle}</span>
                ，不会被自动结束。
                <a href="#today-focus" className="ml-1 font-medium text-sky-700 hover:underline">
                  回到专注 →
                </a>
              </div>
            ) : null}

            <div className="mt-5">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <h3 className="text-sm font-semibold text-slate-900">待解决疑问</h3>
                <Link to="/questions" className="text-sm font-medium text-emerald-700 hover:underline">
                  打开待答疑 →
                </Link>
              </div>
              {openQuestionsQuery.isLoading ? (
                <div className="mt-3">
                  <LoadingState label="加载待解决疑问…" />
                </div>
              ) : openQuestionsQuery.isError ? (
                <p className="mt-3 text-sm text-rose-700">疑问暂时读取失败，稍后再试。</p>
              ) : openQuestions.length === 0 ? (
                <p className="mt-3 rounded-xl border border-dashed border-slate-200 bg-slate-50/60 px-4 py-4 text-sm text-slate-500">
                  当前没有待解决的疑问，可以继续复习或恢复学习计划。
                </p>
              ) : (
                <ul className="mt-3 space-y-2">
                  {openQuestions.slice(0, 5).map((question) => (
                    <li key={question.id}>
                      <Link
                        to={`/questions?focus=${question.id}`}
                        className="block rounded-xl border border-slate-200 px-4 py-3 text-sm transition-colors hover:border-emerald-300 hover:bg-emerald-50/30 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2"
                      >
                        <span className="block font-medium text-slate-900">{question.question}</span>
                        <span className="mt-1 block text-xs text-slate-500">
                          {question.projectName}
                          {question.taskTitle ? ` · ${question.taskTitle}` : ""}
                        </span>
                      </Link>
                    </li>
                  ))}
                </ul>
              )}
              {openQuestions.length > 5 ? (
                <p className="mt-2 text-xs text-slate-500">还有 {openQuestions.length - 5} 个疑问，进入待答疑查看全部。</p>
              ) : null}
            </div>

            {reviewLoad ? (
              <div className="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-sky-200 bg-sky-50/70 px-4 py-3 text-sm text-slate-700">
                <span>
                  今日复习包：到期 {reviewLoad.due} 张 · 逾期 {reviewLoad.overdue} 张 · 可学新卡{" "}
                  {reviewLoad.newAvailable} 张 · 预计 {reviewLoad.estimatedMinutes} 分钟
                </span>
                <Link to="/practice" className="font-medium text-sky-700 hover:underline">
                  去复习 →
                </Link>
              </div>
            ) : null}
            <p className="mt-3 text-xs leading-5 text-slate-500">
              只答疑不会修改任务截止日期，也不会伪造复习结果；结束后可以恢复原学习计划。
            </p>
          </section>
        ) : null}
        <section className={qaMode ? "hidden" : cardClass}>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 className="text-lg font-semibold text-slate-950">今日安排</h2>
              <p className="mt-0.5 text-sm text-slate-500">
                {today}
                {plannedItems.length > 0
                  ? ` · ${plannedItems.length} 项待办`
                  : ""}
              </p>
            </div>
            <button
              type="button"
              onClick={() => openArrange("existing")}
              className={secondaryButtonClass}
            >
              添加任务
            </button>
          </div>

          {capacity ? (
            <div className="mt-4 rounded-xl border border-slate-200 bg-slate-50/70 px-4 py-3">
              {capacity.configured ? (
                <>
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <p className="text-sm font-medium text-slate-800">
                      {capacity.remainingMinutes >= 0
                        ? `今天还能安排 ${capacity.remainingMinutes} 分钟`
                        : `今天已超出 ${Math.abs(capacity.remainingMinutes)} 分钟`}
                    </p>
                    <p className="text-xs text-slate-500">
                      今天已学 {formatMinutes(archive?.totalMinutes ?? 0)}
                    </p>
                  </div>
                  <p className="mt-1 text-xs text-slate-500">
                    已安排 {capacity.plannedMinutes} 分钟
                    {reviewLoad
                      ? ` · 预计复习 ${reviewLoad.estimatedMinutes} 分钟`
                      : ""}
                  </p>
                  <div className="mt-2 h-1.5 overflow-hidden rounded-full bg-slate-200">
                    <div
                      className={`h-full rounded-full ${
                        capacity.overloaded ? "bg-rose-500" : "bg-emerald-500"
                      }`}
                      style={{
                        width: `${Math.min(
                          100,
                          capacity.availableMinutes === 0
                            ? 100
                            : (usedMinutes / capacity.availableMinutes) * 100,
                        )}%`,
                      }}
                    />
                  </div>
                  {capacity.overloaded ? (
                    <p className="mt-2 text-xs leading-5 text-rose-700">
                      今天安排已超过可用时间，这只是提醒，不会拦住你继续安排。
                    </p>
                  ) : null}
                </>
              ) : (
                <p className="text-sm text-slate-600">
                  还没有设置每周可用时间。
                  <Link
                    to="/settings"
                    className="ml-1 font-medium text-emerald-700 hover:underline"
                  >
                    设置可用时间 →
                  </Link>
                </p>
              )}
            </div>
          ) : null}

          {reviewLoad ? (
            <div className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-sky-200 bg-sky-50/70 px-4 py-3">
              <p className="text-sm text-slate-700">
                今日复习包：到期 {reviewLoad.due} 张 · 逾期{" "}
                {reviewLoad.overdue} 张 · 可学新卡{" "}
                {reviewLoad.newAvailable} 张 · 预计{" "}
                {reviewLoad.estimatedMinutes} 分钟
              </p>
              <Link
                to="/practice"
                className="text-sm font-medium text-sky-700 hover:underline"
              >
                去复习 →
              </Link>
            </div>
          ) : null}

          <div className="mt-4 space-y-4">
            {planQuery.isPending ? (
              <LoadingState label="加载今日计划…" />
            ) : planQuery.isError ? (
              <ErrorState
                message={errorMessage(planQuery.error)}
                onRetry={() => void planQuery.refetch()}
              />
            ) : (
              <>
                {blockedItems.length > 0 && executableItems.length === 0 ? (
                  <Alert tone="info">
                    当前计划都依赖前置任务；完成前置后，这里才能开始专注或直接完成。
                  </Alert>
                ) : null}

                {queueItems.length > 0 ? (
                  <div className="space-y-2">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <h3 className="text-sm font-semibold text-slate-900">
                        接下来
                      </h3>
                      <span className="text-xs text-slate-500">
                        共 {queueItems.length} 项
                      </span>
                    </div>
                    <ul className="space-y-3">
                      {queueItems.map((item) => renderPlanItem(item))}
                    </ul>
                  </div>
                ) : plannedItems.length > 0 &&
                  doneItems.length === 0 &&
                  overdueItems.length === 0 ? (
                  <p className="rounded-xl border border-dashed border-slate-200 bg-slate-50/60 px-4 py-4 text-sm text-slate-500">
                    今天只有上面的主任务；完成后可以随时再加一项。
                  </p>
                ) : null}

                {plannedItems.length === 0 &&
                doneItems.length === 0 &&
                overdueItems.length === 0 ? (
                  <p className="rounded-xl border border-dashed border-slate-200 bg-slate-50/60 px-4 py-5 text-center text-sm text-slate-500">
                    今天的清单还是空的，先安排一件最重要的小事。
                  </p>
                ) : null}

                {doneItems.length > 0 ? (
                  <details className="rounded-xl border border-slate-200 px-4 py-3 text-sm">
                    <summary className="cursor-pointer font-medium text-slate-700">
                      今日已完成（{doneItems.length} 项）
                    </summary>
                    <ul className="mt-3 space-y-2">
                      {doneItems.map((item) => (
                        <li
                          key={item.id}
                          className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-500"
                        >
                          <span>
                            <span className="font-medium text-slate-500 line-through">
                              {item.task.title}
                            </span>
                            <span className="ml-2 text-slate-400">
                              {item.project.name}
                            </span>
                          </span>
                          <span>
                            完成于{" "}
                            {formatTime(
                              item.completedAt ?? item.updatedAt,
                              user?.timezone ?? "UTC",
                            )}
                          </span>
                        </li>
                      ))}
                    </ul>
                  </details>
                ) : null}

                {overdueItems.length > 0 ? (
                  <div className="space-y-3 border-t border-slate-200 pt-4">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <h3 className="text-sm font-semibold text-slate-900">
                          逾期未完成
                        </h3>
                        <p className="mt-0.5 text-xs text-slate-500">
                          先决定移到今天、顺延，还是取消。
                        </p>
                      </div>
                      <span className="text-xs text-slate-500">
                        共 {overdueItems.length} 项
                      </span>
                    </div>
                    <ul className="space-y-3">
                      {overdueItems.map((item) => renderPlanItem(item, true))}
                    </ul>
                  </div>
                ) : null}
              </>
            )}
          </div>
        </section>

        <div className="space-y-6">
          <div id="today-focus" className="scroll-mt-6">
            <FocusPanel />
          </div>

          <section className={cardClass}>
            <h2 className="text-lg font-semibold text-slate-950">今日记录</h2>
            {archiveQuery.isPending ? (
              <div className="mt-4">
                <LoadingState label="加载今日记录…" />
              </div>
            ) : archiveQuery.isError ? (
              <div className="mt-4">
                <ErrorState
                  message={errorMessage(archiveQuery.error)}
                  onRetry={() => void archiveQuery.refetch()}
                />
              </div>
            ) : (
              <>
                <p className="mt-4 text-3xl font-semibold tracking-tight text-slate-950">
                  {formatMinutes(archive?.totalMinutes ?? 0)}
                </p>
                <p className="mt-1 text-sm text-slate-500">
                  {entryCount} 条内容 · 已按项目归档
                </p>
                <div className="mt-4 flex flex-wrap gap-2">
                  <Link to={`/archives/${today}`} className={primaryButtonClass}>
                    查看今日档案
                  </Link>
                </div>
              </>
            )}
          </section>

          <section className={cardClass}>
            <h2 className="text-lg font-semibold text-slate-950">今日提示</h2>
            <p className="mt-2 text-sm leading-6 text-slate-600">
              依赖未完成的任务不能完成或设为主任务；容量只做提醒。完成专注后会写入一条学习记录。
            </p>
            <div className="mt-4 grid gap-2 text-sm">
              <Link to="/stats" className="font-medium text-emerald-700 hover:underline">
                查看回顾 →
              </Link>
              <Link to="/projects" className="font-medium text-emerald-700 hover:underline">
                管理项目与目标 →
              </Link>
              <Link to="/search" className="font-medium text-emerald-700 hover:underline">
                搜索全部内容 →
              </Link>
            </div>
          </section>
        </div>
      </div>

      <section className={`${cardClass} flex flex-wrap items-center justify-between gap-3 py-4`}>
        {statsQuery.isPending ? (
          <p className="text-sm text-slate-500">正在读取本周回顾…</p>
        ) : statsQuery.isError ? (
          <p className="text-sm text-slate-500">本周回顾暂时读取失败。</p>
        ) : (
          <p className="text-sm text-slate-600">
            本周已学{" "}
            <span className="font-semibold text-slate-900">
              {formatMinutes(statsQuery.data.week.totalMinutes)}
            </span>{" "}
            · 计划完成率{" "}
            <span className="font-semibold text-slate-900">
              {formatPercent(statsQuery.data.week.planCompletion.percent)}
            </span>{" "}
            · 近 7 天活跃{" "}
            <span className="font-semibold text-slate-900">
              {statsQuery.data.activeDays7} 天
            </span>
          </p>
        )}
        <Link to="/stats" className="text-sm font-medium text-emerald-700 hover:underline">
          查看回顾 →
        </Link>
      </section>

      <Modal
        open={qaPreviewOpen}
        title="进入答疑日？"
        description="先集中处理卡住的问题；原来的学习安排不会被删除或改动。"
        size="sm"
        onClose={() => setQaPreviewOpen(false)}
        footer={
          <>
            <button type="button" className={secondaryButtonClass} onClick={() => setQaPreviewOpen(false)}>
              取消
            </button>
            <button
              type="button"
              className={primaryButtonClass}
              disabled={qaModeAction.isPending}
              onClick={() => qaModeAction.mutate(true)}
            >
              {qaModeAction.isPending ? "进入中…" : "进入答疑日"}
            </button>
          </>
        }
      >
        <div className="space-y-3 text-sm text-slate-700">
          <ul className="space-y-2">
            <li>
              保留 <span className="font-semibold text-slate-900">{openQuestions.length}</span> 个待解决疑问
            </li>
            <li>
              临时收起今天的{" "}
              <span className="font-semibold text-slate-900">
                {plannedItems.length + overdueItems.length + doneItems.length}
              </span>{" "}
              项任务安排
            </li>
            <li>
              保留到期复习{" "}
              <span className="font-semibold text-slate-900">
                {reviewLoad ? reviewLoad.due + reviewLoad.overdue : 0}
              </span>{" "}
              张
            </li>
          </ul>
          {activeFocus ? (
            <p className="rounded-xl border border-sky-200 bg-sky-50/70 px-3 py-2 text-xs leading-5 text-slate-600">
              进行中的专注「{activeFocus.taskTitle}」不会被自动结束，你仍可以继续专注。
            </p>
          ) : null}
          <p className="text-xs leading-5 text-slate-500">
            确认前不会写入任何变动；取消后保持原学习计划。恢复计划后，已完成的专注与学习记录仍在。
          </p>
          {qaError ? (
            <p role="alert" className="text-sm text-rose-700">
              {qaError}
            </p>
          ) : null}
        </div>
      </Modal>

      <AddPlanDialog
        open={arrangeOpen}
        today={today}
        initialMode={arrangeMode}
        onClose={() => setArrangeOpen(false)}
      />
    </div>
  );
}
