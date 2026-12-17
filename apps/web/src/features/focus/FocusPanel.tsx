import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { formatTime } from "../../shared/lib/date";
import { useAuth } from "../auth/AuthProvider";
import { badgeClass, cardClass, inputClass, primaryButtonClass, smallDangerButtonClass } from "../../shared/ui/styles";
import { cancelFocus, completeFocus, getCurrentFocus, type FocusSession } from "./api";

function elapsedSeconds(session: FocusSession): number {
  return Math.max(0, Math.floor((Date.now() - new Date(session.startedAt).getTime()) / 1000));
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
  const [minutes, setMinutes] = useState("");
  const [note, setNote] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [lastRecordMinutes, setLastRecordMinutes] = useState<number | null>(null);
  const [, setTick] = useState(0);

  const focusQuery = useQuery({
    queryKey: ["focus", "current"],
    queryFn: getCurrentFocus,
    refetchInterval: 60_000,
  });

  const session = focusQuery.data ?? null;

  useEffect(() => {
    if (!session) return;
    setMinutes(String(Math.max(1, Math.round(elapsedSeconds(session) / 60))));
    setNote("");
    setError(null);
    setLastRecordMinutes(null);
    const timer = window.setInterval(() => setTick((value) => value + 1), 1000);
    return () => window.clearInterval(timer);
  }, [session?.id]);

  const invalidateAfterFocus = async () => {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["focus"] }),
      queryClient.invalidateQueries({ queryKey: ["plan"] }),
      queryClient.invalidateQueries({ queryKey: ["stats"] }),
      queryClient.invalidateQueries({ queryKey: ["archive"] }),
      queryClient.invalidateQueries({ queryKey: ["projects"] }),
    ]);
  };

  const completeMutation = useMutation({
    mutationFn: async (session: FocusSession) => {
      const parsed = Number(minutes);
      if (minutes.trim() === "" || !Number.isInteger(parsed) || parsed < 1 || parsed > 1440) {
        throw new Error("专注分钟数必须是 1–1440 的整数。");
      }
      return completeFocus(session.id, {
        minutes: parsed,
        note: note.trim() || null,
      });
    },
    onSuccess: async (response) => {
      setError(null);
      setLastRecordMinutes(response.record.totalMinutes);
      await invalidateAfterFocus();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  const cancelMutation = useMutation({
    mutationFn: (sessionId: string) => cancelFocus(sessionId),
    onSuccess: async () => {
      setError(null);
      await invalidateAfterFocus();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  if (focusQuery.isLoading) {
    return (
      <section className={cardClass}>
        <p className="text-sm text-slate-500">正在读取专注会话…</p>
      </section>
    );
  }

  if (!session) {
    return (
      <section className={`${cardClass} border-sky-100 bg-sky-50/60`}>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-sm font-semibold text-slate-950">专注计时</h2>
          <span className={`${badgeClass} bg-white text-slate-600`}>未开始</span>
        </div>
        <p className="mt-2 text-xs leading-5 text-slate-600">
          在今日计划或项目任务中点击「计时 / 番茄」，完成后会在这里写入一条学习记录；取消专注不会写入记录。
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

  return (
    <section className={`${cardClass} border-sky-200`}>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <p className="text-xs font-semibold uppercase tracking-[0.15em] text-sky-700">
            {session.mode === "pomodoro" ? "番茄钟进行中" : "计时进行中"}
          </p>
          <h2 className="mt-1 text-base font-semibold text-slate-950">{session.taskTitle}</h2>
          <p className="mt-1 text-xs text-slate-500">
            {session.projectName} · 开始于 {formatTime(session.startedAt, timezone)}
          </p>
        </div>
        <p className="font-mono text-3xl font-semibold tracking-tight text-slate-950">
          {formatDuration(elapsed)}
        </p>
      </div>

      <div className="mt-4 grid gap-3 sm:grid-cols-[160px_1fr_auto] sm:items-end">
        <div>
          <label htmlFor="focus-minutes" className="mb-1 block text-xs font-medium text-slate-600">
            记录分钟数（默认按实际用时）
          </label>
          <input
            id="focus-minutes"
            type="number"
            min={1}
            max={1440}
            value={minutes}
            onChange={(event) => setMinutes(event.target.value)}
            className={inputClass}
          />
        </div>
        <div>
          <label htmlFor="focus-note" className="mb-1 block text-xs font-medium text-slate-600">
            记录说明（可选）
          </label>
          <input
            id="focus-note"
            value={note}
            onChange={(event) => setNote(event.target.value)}
            maxLength={5000}
            placeholder="例如：复习第三章并整理错题"
            className={inputClass}
          />
        </div>
        <button
          type="button"
          onClick={() => completeMutation.mutate(session)}
          disabled={completeMutation.isPending}
          className={primaryButtonClass}
        >
          {completeMutation.isPending ? "保存中…" : "完成并记一笔"}
        </button>
      </div>

      <div className="mt-3 flex flex-wrap items-center gap-2">
        <button
          type="button"
          onClick={() => cancelMutation.mutate(session.id)}
          disabled={cancelMutation.isPending}
          className={smallDangerButtonClass}
        >
          {cancelMutation.isPending ? "取消中…" : "取消专注（不写记录）"}
        </button>
        <span className="text-xs text-slate-500">
          每个账户同时只能进行一个专注会话。
        </span>
      </div>

      {error ? (
        <p role="alert" className="mt-3 rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-xs text-rose-800">
          {error}
        </p>
      ) : null}
    </section>
  );
}
