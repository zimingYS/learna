import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, ErrorState, LoadingState } from "../../shared/ui/states";
import { primaryButtonClass, smallButtonClass } from "../../shared/ui/styles";

import {
  createVacation,
  deleteVacation,
  getReminderSettings,
  listVacations,
  updateReminderSettings,
  type ReminderSettings,
} from "./api";

function ToggleRow({
  label,
  description,
  checked,
  disabled,
  onChange,
}: {
  label: string;
  description: string;
  checked: boolean;
  disabled: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <label className="flex items-start gap-3 rounded-xl border border-slate-200 p-3 text-sm">
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
        className="mt-0.5 h-4 w-4 rounded border-slate-300 text-emerald-600"
      />
      <span>
        <span className="block font-medium text-slate-800">{label}</span>
        <span className="block text-xs leading-5 text-slate-500">{description}</span>
      </span>
    </label>
  );
}

export function ReminderSection() {
  const queryClient = useQueryClient();
  const [form, setForm] = useState<ReminderSettings | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const settingsQuery = useQuery({
    queryKey: ["reminderSettings"],
    queryFn: getReminderSettings,
  });
  useEffect(() => {
    if (settingsQuery.data) {
      setForm(settingsQuery.data);
    }
  }, [settingsQuery.data]);
  const mutation = useMutation({
    mutationFn: (input: ReminderSettings) => updateReminderSettings(input),
    onSuccess: async (data) => {
      setForm(data);
      setSuccess("提醒设置已保存。");
      await queryClient.invalidateQueries({ queryKey: ["reminderSettings"] });
    },
  });

  const patch = (input: Partial<ReminderSettings>) => {
    setForm((current) => (current ? { ...current, ...input } : current));
  };

  return (
    <section className="max-w-2xl rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
      <h2 className="text-base font-semibold text-slate-950">提醒</h2>
      <p className="mt-1 text-sm leading-6 text-slate-600">
        所有提醒只在本应用内展示。默认每日简报开启，任务提醒默认关闭；勿扰时段内的普通提醒会被抑制。
      </p>
      {success ? <Alert tone="success">{success}</Alert> : null}
      {mutation.isError ? <Alert>{errorMessage(mutation.error)}</Alert> : null}
      {settingsQuery.isPending ? <LoadingState /> : null}
      {settingsQuery.isError ? (
        <ErrorState message={errorMessage(settingsQuery.error)} onRetry={() => void settingsQuery.refetch()} />
      ) : null}
      {form ? (
        <div className="mt-4 space-y-3">
          <ToggleRow
            label="每日学习简报"
            description="在学习日开始后生成一份包含今日计划的站内简报。"
            checked={form.dailyBriefEnabled}
            disabled={mutation.isPending}
            onChange={(checked) => patch({ dailyBriefEnabled: checked })}
          />
          <ToggleRow
            label="任务开始前提醒"
            description="在计划的开始时间前提醒你（需要任务有具体时间）。"
            checked={form.taskRemindersEnabled}
            disabled={mutation.isPending}
            onChange={(checked) => patch({ taskRemindersEnabled: checked })}
          />
          <ToggleRow
            label="截止前 24 小时提醒"
            description="目标或任务临近硬截止时提前一天提醒。"
            checked={form.deadlineT24}
            disabled={mutation.isPending}
            onChange={(checked) => patch({ deadlineT24: checked })}
          />
          <ToggleRow
            label="截止前 2 小时提醒"
            description="临近硬截止的最后提醒。"
            checked={form.deadlineT2}
            disabled={mutation.isPending}
            onChange={(checked) => patch({ deadlineT2: checked })}
          />
          <div className="grid gap-3 sm:grid-cols-2">
            <label className="text-sm text-slate-700">
              每日简报时间
              <input
                type="time"
                value={form.dailyBriefTime}
                disabled={mutation.isPending}
                onChange={(event) => patch({ dailyBriefTime: event.target.value })}
                className="mt-1 w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"
              />
            </label>
            <label className="text-sm text-slate-700">
              提前提醒（分钟）
              <input
                type="number"
                min={0}
                max={1440}
                value={form.taskReminderLeadMinutes}
                disabled={mutation.isPending}
                onChange={(event) =>
                  patch({ taskReminderLeadMinutes: Number(event.target.value) || 0 })
                }
                className="mt-1 w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"
              />
            </label>
            <label className="text-sm text-slate-700">
              勿扰开始
              <input
                type="time"
                value={form.quietStart}
                disabled={mutation.isPending}
                onChange={(event) => patch({ quietStart: event.target.value })}
                className="mt-1 w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"
              />
            </label>
            <label className="text-sm text-slate-700">
              勿扰结束
              <input
                type="time"
                value={form.quietEnd}
                disabled={mutation.isPending}
                onChange={(event) => patch({ quietEnd: event.target.value })}
                className="mt-1 w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"
              />
            </label>
          </div>
          <ToggleRow
            label="硬截止穿透勿扰"
            description="允许硬截止提醒在勿扰时段内送达（默认关闭）。"
            checked={form.hardDeadlineDuringQuiet}
            disabled={mutation.isPending}
            onChange={(checked) => patch({ hardDeadlineDuringQuiet: checked })}
          />
          <ToggleRow
            label="硬截止穿透假期"
            description="假期期间仍然提醒硬截止（默认关闭）。"
            checked={form.hardDeadlineDuringVacation}
            disabled={mutation.isPending}
            onChange={(checked) => patch({ hardDeadlineDuringVacation: checked })}
          />
          <button
            type="button"
            disabled={mutation.isPending}
            onClick={() => {
              setSuccess(null);
              mutation.mutate(form);
            }}
            className={primaryButtonClass}
          >
            保存提醒设置
          </button>
        </div>
      ) : null}
      <VacationManager />
    </section>
  );
}

function VacationManager() {
  const queryClient = useQueryClient();
  const [startDate, setStartDate] = useState("");
  const [endDate, setEndDate] = useState("");
  const [note, setNote] = useState("");
  const [error, setError] = useState<string | null>(null);
  const vacationsQuery = useQuery({ queryKey: ["vacations"], queryFn: listVacations });
  const createMutation = useMutation({
    mutationFn: () =>
      createVacation({
        startDate: startDate || undefined,
        endDate: endDate || null,
        note: note.trim() || undefined,
      }),
    onSuccess: async () => {
      setStartDate("");
      setEndDate("");
      setNote("");
      setError(null);
      await queryClient.invalidateQueries({ queryKey: ["vacations"] });
    },
  });
  const deleteMutation = useMutation({
    mutationFn: (id: string) => deleteVacation(id),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["vacations"] });
    },
  });

  return (
    <div className="mt-6 border-t border-slate-200 pt-5">
      <h3 className="text-sm font-semibold text-slate-900">假期</h3>
      <p className="mt-1 text-xs leading-5 text-slate-500">
        假期按学习日（凌晨 4 点）边界计算；开始日期留空表示从今天开始，结束日期留空表示暂不设定结束。
      </p>
      {error || createMutation.isError || deleteMutation.isError ? (
        <Alert>
          {error ?? errorMessage(createMutation.error ?? deleteMutation.error)}
        </Alert>
      ) : null}
      <div className="mt-3 flex flex-wrap items-end gap-2">
        <label className="text-xs text-slate-600">
          开始日期
          <input
            type="date"
            value={startDate}
            onChange={(event) => setStartDate(event.target.value)}
            className="mt-1 block rounded-xl border border-slate-300 px-3 py-2 text-sm"
          />
        </label>
        <label className="text-xs text-slate-600">
          结束日期（可选）
          <input
            type="date"
            value={endDate}
            onChange={(event) => setEndDate(event.target.value)}
            className="mt-1 block rounded-xl border border-slate-300 px-3 py-2 text-sm"
          />
        </label>
        <label className="min-w-40 flex-1 text-xs text-slate-600">
          备注
          <input
            value={note}
            onChange={(event) => setNote(event.target.value)}
            maxLength={200}
            className="mt-1 block w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"
          />
        </label>
        <button
          type="button"
          disabled={createMutation.isPending}
          onClick={() => {
            if (startDate && endDate && endDate < startDate) {
              setError("结束日期不能早于开始日期。");
              return;
            }
            setError(null);
            createMutation.mutate();
          }}
          className={smallButtonClass}
        >
          添加假期
        </button>
      </div>
      {vacationsQuery.isPending ? <LoadingState /> : null}
      {vacationsQuery.isError ? (
        <ErrorState message={errorMessage(vacationsQuery.error)} onRetry={() => void vacationsQuery.refetch()} />
      ) : null}
      {vacationsQuery.data && vacationsQuery.data.items.length === 0 ? (
        <p className="mt-3 text-xs text-slate-500">还没有假期安排。</p>
      ) : null}
      <ul className="mt-3 space-y-2">
        {vacationsQuery.data?.items.map((vacation) => (
          <li
            key={vacation.id}
            className="flex items-center justify-between gap-3 rounded-xl border border-slate-200 p-3 text-sm"
          >
            <span>
              {vacation.startDate} → {vacation.endDate ?? "暂未设定结束"}
              {vacation.note ? <span className="ml-2 text-xs text-slate-500">{vacation.note}</span> : null}
            </span>
            <button
              type="button"
              disabled={deleteMutation.isPending}
              onClick={() => deleteMutation.mutate(vacation.id)}
              className={smallButtonClass}
            >
              删除
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
