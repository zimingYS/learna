import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { ConfirmDialog } from "../../shared/ui/Modal";
import { Alert, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  badgeClass,
  cardClass,
  dangerButtonClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
} from "../../shared/ui/styles";

import {
  deleteAvailability,
  getAvailability,
  updateAvailability,
} from "./api";

const WEEKDAY_LABELS = [
  "周一",
  "周二",
  "周三",
  "周四",
  "周五",
  "周六",
  "周日",
];

export function AvailabilitySection() {
  const queryClient = useQueryClient();
  const query = useQuery({
    queryKey: ["availability"],
    queryFn: getAvailability,
  });
  const [values, setValues] = useState<string[]>(() =>
    Array.from({ length: 7 }, () => "0"),
  );
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [confirmingClear, setConfirmingClear] = useState(false);

  useEffect(() => {
    if (!query.data) {
      return;
    }
    const lookup = new Map(query.data.days.map((day) => [day.weekday, day.minutes]));
    setValues(
      Array.from({ length: 7 }, (_, weekday) => String(lookup.get(weekday) ?? 0)),
    );
  }, [query.data]);

  async function refreshPlanViews() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["availability"] }),
      queryClient.invalidateQueries({ queryKey: ["plan"] }),
    ]);
  }

  const saveMutation = useMutation({
    mutationFn: (days: number[]) =>
      updateAvailability({
        days: days.map((minutes, weekday) => ({ weekday, minutes })),
      }),
    onSuccess: async () => {
      setError(null);
      setSuccess("每周可用时间已保存。");
      await refreshPlanViews();
    },
    onError: (caught) => {
      setSuccess(null);
      setError(errorMessage(caught));
    },
  });

  const clearMutation = useMutation({
    mutationFn: () => deleteAvailability(),
    onSuccess: async () => {
      setConfirmingClear(false);
      setError(null);
      setSuccess("已清除每周可用时间，容量判断将暂停。");
      await refreshPlanViews();
    },
    onError: (caught) => {
      setError(errorMessage(caught));
    },
  });

  const pending = saveMutation.isPending || clearMutation.isPending;

  function updateDay(weekday: number, value: string) {
    setSuccess(null);
    setValues((current) =>
      current.map((item, index) => (index === weekday ? value : item)),
    );
  }

  function handleSave() {
    setError(null);
    setSuccess(null);
    const parsed: number[] = [];
    for (let weekday = 0; weekday < 7; weekday += 1) {
      const raw = values[weekday].trim();
      if (!/^\d+$/.test(raw)) {
        setError(`${WEEKDAY_LABELS[weekday]}需要填写 0–1440 的整数分钟。`);
        return;
      }
      const minutes = Number(raw);
      if (!Number.isInteger(minutes) || minutes < 0 || minutes > 1440) {
        setError(`${WEEKDAY_LABELS[weekday]}需要在 0 到 1440 分钟之间。`);
        return;
      }
      parsed.push(minutes);
    }
    saveMutation.mutate(parsed);
  }

  const totalMinutes = values.reduce((sum, value) => {
    const minutes = Number(value);
    return Number.isFinite(minutes) && minutes >= 0 ? sum + minutes : sum;
  }, 0);

  if (query.isPending) {
    return (
      <section className={cardClass}>
        <LoadingState label="加载每周可用时间…" />
      </section>
    );
  }

  if (query.isError) {
    return (
      <section className={cardClass}>
        <ErrorState
          message={errorMessage(query.error)}
          onRetry={() => {
            void query.refetch();
          }}
        />
      </section>
    );
  }

  return (
    <section className={`${cardClass} max-w-3xl`}>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="text-base font-semibold text-slate-950">每周可用时间</h2>
          <p className="mt-1 text-sm leading-6 text-slate-600">
            用于估算每天可投入的学习时间。容量只做提示，不会阻止你安排任务；未设置时不判断超载。
          </p>
        </div>
        <span
          className={`${badgeClass} ${
            query.data.configured
              ? "bg-emerald-100 text-emerald-800"
              : "bg-slate-100 text-slate-600"
          }`}
        >
          {query.data.configured ? "已设置" : "未设置"}
        </span>
      </div>

      <div className="mt-5 space-y-4">
        {error ? <Alert>{error}</Alert> : null}
        {success ? <Alert tone="success">{success}</Alert> : null}

        <div className="grid grid-cols-2 gap-3 sm:grid-cols-4 lg:grid-cols-7">
          {WEEKDAY_LABELS.map((label, weekday) => (
            <label key={label} className="block">
              <span className="mb-1.5 block text-xs font-medium text-slate-600">
                {label}
              </span>
              <div className="relative">
                <input
                  type="number"
                  inputMode="numeric"
                  min={0}
                  max={1440}
                  step={15}
                  value={values[weekday]}
                  onChange={(event) => updateDay(weekday, event.target.value)}
                  aria-label={`${label}可用分钟数`}
                  className={`${inputClass} pr-10`}
                  disabled={pending}
                />
                <span className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-xs text-slate-400">
                  分
                </span>
              </div>
            </label>
          ))}
        </div>

        <p className="text-xs text-slate-500">
          每天 0–1440 分钟；当前每周合计约 {totalMinutes} 分钟。留白日填 0。
        </p>

        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            onClick={handleSave}
            disabled={pending}
            className={primaryButtonClass}
          >
            {saveMutation.isPending ? "保存中…" : "保存可用时间"}
          </button>
          <button
            type="button"
            onClick={() => {
              setError(null);
              setConfirmingClear(true);
            }}
            disabled={pending || !query.data.configured}
            className={dangerButtonClass}
          >
            清除设置
          </button>
          <button
            type="button"
            onClick={() => {
              const lookup = new Map(
                query.data.days.map((day) => [day.weekday, day.minutes]),
              );
              setValues(
                Array.from({ length: 7 }, (_, weekday) =>
                  String(lookup.get(weekday) ?? 0),
                ),
              );
              setError(null);
              setSuccess(null);
            }}
            disabled={pending}
            className={secondaryButtonClass}
          >
            还原
          </button>
        </div>
      </div>

      <ConfirmDialog
        open={confirmingClear}
        title="清除每周可用时间"
        message="清除后，计划页将不再判断容量是否超载，直到重新设置。"
        confirmLabel="清除"
        pending={clearMutation.isPending}
        onCancel={() => {
          if (!clearMutation.isPending) {
            setConfirmingClear(false);
          }
        }}
        onConfirm={() => clearMutation.mutate()}
      />
    </section>
  );
}
