import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { formatTime } from "../../shared/lib/date";
import { ConfirmDialog, Modal } from "../../shared/ui/Modal";
import { useAuth } from "../auth/AuthProvider";
import { listProjects } from "../projects/api";
import {
  badgeClass,
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallDangerButtonClass,
} from "../../shared/ui/styles";
import {
  cancelFocus,
  completeFocus,
  getCurrentFocus,
  pauseFocus,
  resumeFocus,
  type CompleteFocusInput,
  type CompleteFocusOutcome,
  type FocusSession,
} from "./api";

const OUTCOMES: Array<{
  value: CompleteFocusOutcome;
  label: string;
  description: string;
  submitLabel: string;
}> = [
  {
    value: "completed",
    label: "完成了",
    description: "标记任务完成，并写入这次学习记录",
    submitLabel: "完成并保存",
  },
  {
    value: "continue",
    label: "下次继续",
    description: "任务保持未完成，记下下次从哪继续",
    submitLabel: "保存并记下起点",
  },
  {
    value: "stuck",
    label: "卡住了",
    description: "记下疑问，之后集中处理",
    submitLabel: "保存并记下疑问",
  },
  {
    value: "note_only",
    label: "只补记",
    description: "只写入学习记录，不改任务状态",
    submitLabel: "只记一笔",
  },
];

function elapsedSeconds(session: FocusSession): number {
  const pausedAt = session.pausedAt ? new Date(session.pausedAt).getTime() : null;
  const end = pausedAt ?? Date.now();
  const wall = Math.max(0, Math.floor((end - new Date(session.startedAt).getTime()) / 1000));
  return Math.max(0, wall - session.pausedSeconds);
}

export function formatDuration(totalSeconds: number): string {
  const safe = Math.max(0, Math.floor(totalSeconds));
  const hours = Math.floor(safe / 3600);
  const minutes = Math.floor((safe % 3600) / 60);
  const seconds = safe % 60;
  return [hours, minutes, seconds].map((value) => String(value).padStart(2, "0")).join(":");
}

export function FocusPanel() {
  const { user } = useAuth();
  const timezone = user?.timezone ?? "UTC";
  const queryClient = useQueryClient();
  const [finishOpen, setFinishOpen] = useState(false);
  const [outcome, setOutcome] = useState<CompleteFocusOutcome>("completed");
  const [minutes, setMinutes] = useState("");
  const [note, setNote] = useState("");
  const [stopPoint, setStopPoint] = useState("");
  const [question, setQuestion] = useState("");
  const [projectId, setProjectId] = useState("");
  const [requestId, setRequestId] = useState<string | null>(null);
  const [formError, setFormError] = useState<string | null>(null);
  const [panelError, setPanelError] = useState<string | null>(null);
  const [cancelOpen, setCancelOpen] = useState(false);
  const [cancelError, setCancelError] = useState<string | null>(null);
  const [lastRecordMinutes, setLastRecordMinutes] = useState<number | null>(null);
  const [, setTick] = useState(0);

  const focusQuery = useQuery({
    queryKey: ["focus", "current"],
    queryFn: getCurrentFocus,
    refetchInterval: 60_000,
  });
  const session = focusQuery.data ?? null;

  const projectsQuery = useQuery({
    queryKey: ["focus", "projects"],
    queryFn: () => listProjects(),
    enabled: finishOpen && outcome === "note_only",
  });
  const projects = projectsQuery.data ?? [];

  useEffect(() => {
    if (!session) {
      setFinishOpen(false);
      setCancelOpen(false);
      return;
    }
    const timer = window.setInterval(() => setTick((value) => value + 1), 1000);
    return () => window.clearInterval(timer);
  }, [session?.id, session]);

  const invalidateAfterFocus = async () => {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["focus"] }),
      queryClient.invalidateQueries({ queryKey: ["plan"] }),
      queryClient.invalidateQueries({ queryKey: ["stats"] }),
      queryClient.invalidateQueries({ queryKey: ["archive"] }),
      queryClient.invalidateQueries({ queryKey: ["projects"] }),
    ]);
  };

  const pauseMutation = useMutation({
    mutationFn: (sessionId: string) => pauseFocus(sessionId),
    onSuccess: async () => {
      setPanelError(null);
      await queryClient.invalidateQueries({ queryKey: ["focus"] });
    },
    onError: (caught) => setPanelError(errorMessage(caught)),
  });

  const resumeMutation = useMutation({
    mutationFn: (sessionId: string) => resumeFocus(sessionId),
    onSuccess: async () => {
      setPanelError(null);
      await queryClient.invalidateQueries({ queryKey: ["focus"] });
    },
    onError: (caught) => setPanelError(errorMessage(caught)),
  });

  const finishMutation = useMutation({
    mutationFn: (payload: { sessionId: string; input: CompleteFocusInput }) =>
      completeFocus(payload.sessionId, payload.input),
    onSuccess: async (response) => {
      setFinishOpen(false);
      setFormError(null);
      setLastRecordMinutes(response.record.totalMinutes);
      await invalidateAfterFocus();
    },
    onError: (caught) => setFormError(errorMessage(caught)),
  });

  const cancelMutation = useMutation({
    mutationFn: (sessionId: string) => cancelFocus(sessionId),
    onSuccess: async () => {
      setCancelOpen(false);
      setCancelError(null);
      setPanelError(null);
      await invalidateAfterFocus();
    },
    onError: (caught) => setCancelError(errorMessage(caught)),
  });

  function markEdited() {
    setRequestId(null);
    setFormError(null);
  }

  function openFinishDialog() {
    if (!session) return;
    setOutcome(session.dependenciesMet ? "completed" : "continue");
    setMinutes(String(Math.max(1, Math.ceil(elapsedSeconds(session) / 60))));
    setNote("");
    setStopPoint("");
    setQuestion("");
    setProjectId(session.projectId);
    setRequestId(null);
    setFormError(null);
    setFinishOpen(true);
  }

  function handleFinishSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!session) return;

    if (outcome === "completed" && !session.dependenciesMet) {
      setFormError("前置任务尚未完成，暂时不能把这项任务标为完成。");
      return;
    }
    if (outcome === "continue" && !stopPoint.trim()) {
      setFormError("请写下下次继续的起点。");
      return;
    }
    if (outcome === "stuck" && !question.trim()) {
      setFormError("请写下卡住的问题。");
      return;
    }

    let parsedMinutes: number | null = null;
    if (minutes.trim() !== "") {
      const value = Number(minutes);
      if (!Number.isInteger(value) || value < 1 || value > 1440) {
        setFormError("记录时长必须是 1–1440 的整数分钟。");
        return;
      }
      parsedMinutes = value;
    }

    const id = requestId ?? crypto.randomUUID();
    if (!requestId) setRequestId(id);
    setFormError(null);

    const input: CompleteFocusInput = {
      requestId: id,
      outcome,
      minutes: parsedMinutes,
      note: note.trim() || null,
    };
    if (outcome === "continue") input.stopPoint = stopPoint.trim();
    if (outcome === "stuck") input.question = question.trim();
    if (outcome === "note_only") input.projectId = projectId || null;
    finishMutation.mutate({ sessionId: session.id, input });
  }

  if (focusQuery.isLoading) {
    return (
      <section className={cardClass}>
        <p className="text-sm text-slate-500">正在读取专注会话…</p>
      </section>
    );
  }

  if (!session) {
    return (
      <section className={cardClass}>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-sm font-semibold text-slate-950">专注计时</h2>
          <span className={`${badgeClass} bg-white text-slate-600`}>未开始</span>
        </div>
        <p className="mt-2 text-xs leading-5 text-slate-600">
          在今日主任务或任务列表中点击「开始专注」，完成后会在这里写入一条学习记录。暂停的时间不会计入，放弃专注不会写入记录。
        </p>
        {lastRecordMinutes != null ? (
          <p className="mt-2 text-xs text-emerald-700">
            已完成本次专注并写入 {lastRecordMinutes} 分钟学习记录。
          </p>
        ) : null}
      </section>
    );
  }

  const elapsed = elapsedSeconds(session);
  const isPaused = session.pausedAt != null;
  const activeOutcome = OUTCOMES.find((item) => item.value === outcome) ?? OUTCOMES[0];

  return (
    <>
      <section className={`${cardClass} ${isPaused ? "border-amber-200" : "border-sky-200"}`}>
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="min-w-0">
            <p
              className={`text-xs font-semibold uppercase tracking-[0.15em] ${
                isPaused ? "text-amber-700" : "text-sky-700"
              }`}
            >
              {isPaused
                ? "已暂停"
                : session.mode === "pomodoro"
                  ? "番茄钟进行中"
                  : "计时进行中"}
            </p>
            <h2 className="mt-1 break-words text-base font-semibold text-slate-950">
              {session.taskTitle}
            </h2>
            <p className="mt-1 text-xs text-slate-500">
              {session.projectName} · 开始于 {formatTime(session.startedAt, timezone)}
            </p>
          </div>
          <p className="font-mono text-3xl font-semibold tabular-nums tracking-tight text-slate-950">
            {formatDuration(elapsed)}
          </p>
        </div>

        {session.taskNotes.trim() ? (
          <p className="mt-3 max-h-32 overflow-y-auto whitespace-pre-wrap rounded-xl bg-slate-50 px-3 py-2 text-xs leading-5 text-slate-600">
            {session.taskNotes}
          </p>
        ) : null}

        {isPaused ? (
          <p className="mt-3 text-xs text-amber-800">
            计时已暂停，已暂停的时间不会计入本次学习记录。
          </p>
        ) : null}

        <div className="mt-4 flex flex-wrap gap-2">
          {isPaused ? (
            <button
              type="button"
              onClick={() => resumeMutation.mutate(session.id)}
              disabled={resumeMutation.isPending}
              className={secondaryButtonClass}
            >
              {resumeMutation.isPending ? "继续中…" : "继续计时"}
            </button>
          ) : (
            <button
              type="button"
              onClick={() => pauseMutation.mutate(session.id)}
              disabled={pauseMutation.isPending}
              className={secondaryButtonClass}
            >
              {pauseMutation.isPending ? "暂停中…" : "暂停"}
            </button>
          )}
          <button type="button" onClick={openFinishDialog} className={primaryButtonClass}>
            {isPaused ? "结束专注" : "结束并记一笔"}
          </button>
        </div>

        <div className="mt-3 flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => {
              setCancelError(null);
              setCancelOpen(true);
            }}
            className={smallDangerButtonClass}
          >
            放弃本次计时
          </button>
          <span className="text-xs text-slate-500">
            每个账户同时只能进行一个专注会话。
          </span>
        </div>

        {panelError ? (
          <p
            role="alert"
            className="mt-3 rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-xs text-rose-800"
          >
            {panelError}
          </p>
        ) : null}
      </section>

      <Modal
        open={finishOpen && session != null}
        title="结束专注"
        description={`${session.taskTitle} · ${formatDuration(elapsed)}`}
        onClose={() => {
          if (!finishMutation.isPending) setFinishOpen(false);
        }}
        size="lg"
      >
        <form onSubmit={handleFinishSubmit} className="space-y-4">
          {formError ? (
            <div
              role="alert"
              className="rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-sm text-rose-800"
            >
              {formError}
            </div>
          ) : null}

          <fieldset>
            <legend className="text-sm font-medium text-slate-700">这次的结果</legend>
            {!session.dependenciesMet ? (
              <p className="mt-2 rounded-xl border border-amber-200 bg-amber-50 px-3 py-2 text-xs text-amber-800">
                前置任务尚未完成，暂时不能选择「完成了」。
              </p>
            ) : null}
            <div className="mt-2 grid gap-2 sm:grid-cols-2">
              {OUTCOMES.map((option) => {
                const disabled = option.value === "completed" && !session.dependenciesMet;
                const selected = outcome === option.value;
                return (
                  <label
                    key={option.value}
                    className={`flex cursor-pointer items-start gap-2.5 rounded-xl border px-3 py-2.5 transition ${
                      selected
                        ? "border-emerald-600 bg-emerald-50/70"
                        : "border-slate-200 hover:border-slate-300"
                    } ${disabled ? "cursor-not-allowed opacity-50" : ""}`}
                  >
                    <input
                      type="radio"
                      name="focus-outcome"
                      value={option.value}
                      checked={selected}
                      disabled={disabled || finishMutation.isPending}
                      onChange={() => {
                        setOutcome(option.value);
                        markEdited();
                      }}
                      className="mt-0.5 h-4 w-4 accent-emerald-600"
                    />
                    <span>
                      <span className="block text-sm font-semibold text-slate-900">
                        {option.label}
                      </span>
                      <span className="mt-0.5 block text-xs leading-5 text-slate-500">
                        {option.description}
                      </span>
                    </span>
                  </label>
                );
              })}
            </div>
          </fieldset>

          {outcome === "continue" ? (
            <div>
              <label htmlFor="focus-stop-point" className="mb-1 block text-sm font-medium text-slate-700">
                下次从哪里继续
              </label>
              <textarea
                id="focus-stop-point"
                rows={2}
                maxLength={1000}
                value={stopPoint}
                onChange={(event) => {
                  setStopPoint(event.target.value);
                  markEdited();
                }}
                disabled={finishMutation.isPending}
                placeholder="例如：第二个测试用例还没写，下次从这里接着写。"
                className={inputClass}
              />
            </div>
          ) : null}

          {outcome === "stuck" ? (
            <div>
              <label htmlFor="focus-question" className="mb-1 block text-sm font-medium text-slate-700">
                卡在哪里
              </label>
              <textarea
                id="focus-question"
                rows={2}
                maxLength={2000}
                value={question}
                onChange={(event) => {
                  setQuestion(event.target.value);
                  markEdited();
                }}
                disabled={finishMutation.isPending}
                placeholder="写下你最想先弄明白的问题，例如：为什么这里必须用可变借用？"
                className={inputClass}
              />
            </div>
          ) : null}

          {outcome === "note_only" ? (
            <div>
              <label htmlFor="focus-project" className="mb-1 block text-sm font-medium text-slate-700">
                记到哪个项目
              </label>
              {projectsQuery.isPending ? (
                <p className="text-xs text-slate-500">正在加载项目…</p>
              ) : projectsQuery.isError ? (
                <p className="text-xs text-amber-800">
                  项目列表加载失败，本次会记到当前任务所在项目。
                </p>
              ) : (
                <select
                  id="focus-project"
                  value={projectId}
                  onChange={(event) => {
                    setProjectId(event.target.value);
                    markEdited();
                  }}
                  disabled={finishMutation.isPending}
                  className={inputClass}
                >
                  <option value="">当前任务所在项目</option>
                  {projects.map((project) => (
                    <option key={project.id} value={project.id}>
                      {project.name}
                    </option>
                  ))}
                </select>
              )}
            </div>
          ) : null}

          <div className="grid gap-3 sm:grid-cols-[10rem_minmax(0,1fr)]">
            <div>
              <label htmlFor="focus-minutes" className="mb-1 block text-sm font-medium text-slate-700">
                记录时长（分钟）
              </label>
              <input
                id="focus-minutes"
                type="number"
                min={1}
                max={1440}
                inputMode="numeric"
                value={minutes}
                onChange={(event) => {
                  setMinutes(event.target.value);
                  markEdited();
                }}
                disabled={finishMutation.isPending}
                placeholder="按实际时长"
                className={inputClass}
              />
            </div>
            <div>
              <label htmlFor="focus-note" className="mb-1 block text-sm font-medium text-slate-700">
                记录说明（可选）
              </label>
              <textarea
                id="focus-note"
                rows={2}
                maxLength={5000}
                value={note}
                onChange={(event) => {
                  setNote(event.target.value);
                  markEdited();
                }}
                disabled={finishMutation.isPending}
                placeholder="例如：复习第三章并整理错题。"
                className={inputClass}
              />
            </div>
          </div>

          <p className="text-xs leading-5 text-slate-500">
            留空记录时长时，会按本次实际专注时间（扣除暂停）自动取整。
          </p>

          <div className="flex flex-wrap justify-end gap-2 border-t border-slate-100 pt-4">
            <button
              type="button"
              onClick={() => setFinishOpen(false)}
              disabled={finishMutation.isPending}
              className={secondaryButtonClass}
            >
              取消
            </button>
            <button type="submit" disabled={finishMutation.isPending} className={primaryButtonClass}>
              {finishMutation.isPending ? "保存中…" : activeOutcome.submitLabel}
            </button>
          </div>
        </form>
      </Modal>

      <ConfirmDialog
        open={cancelOpen}
        title="放弃本次专注？"
        message="放弃后不会写入学习记录，已用时间也不会保存。"
        confirmLabel="放弃计时"
        pending={cancelMutation.isPending}
        error={cancelError}
        onCancel={() => setCancelOpen(false)}
        onConfirm={() => cancelMutation.mutate(session.id)}
      />
    </>
  );
}
