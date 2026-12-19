import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  cardClass,
  inputClass,
  primaryButtonClass,
} from "../../shared/ui/styles";
import { getReviewSettings, updateReviewSettings } from "./api";

export function ReviewSettingsPanel() {
  const queryClient = useQueryClient();
  const [newCards, setNewCards] = useState("20");
  const [reviews, setReviews] = useState("200");
  const [retention, setRetention] = useState("90");
  const [actionError, setActionError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const settingsQuery = useQuery({
    queryKey: ["review-settings"],
    queryFn: getReviewSettings,
  });

  useEffect(() => {
    if (!settingsQuery.data) return;
    setNewCards(String(settingsQuery.data.newCardsPerDay));
    setReviews(String(settingsQuery.data.reviewsPerDay));
    setRetention(String(Math.round(settingsQuery.data.desiredRetention * 100)));
  }, [settingsQuery.data]);

  const settingsMutation = useMutation({
    mutationFn: () =>
      updateReviewSettings({
        newCardsPerDay: Number(newCards),
        reviewsPerDay: Number(reviews),
        desiredRetention: Math.min(0.97, Math.max(0.70, Number(retention) / 100)),
      }),
    onSuccess: async () => {
      setActionError(null);
      setNotice("复习设置已保存。");
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["review-settings"] }),
        queryClient.invalidateQueries({ queryKey: ["review-queue"] }),
      ]);
    },
    onError: (error) => {
      setNotice(null);
      setActionError(errorMessage(error));
    },
  });

  return (
    <section className={`${cardClass} p-5 sm:p-6`}>
      <div>
        <h2 className="text-base font-semibold text-slate-900">复习设置</h2>
        <p className="mt-1 text-sm text-slate-600">
          控制每天的新卡、复习上限和记忆目标。设置只影响之后的排期，不会重写已经产生的复习记忆。
        </p>
      </div>

      {settingsQuery.isLoading ? (
        <div className="mt-4">
          <LoadingState label="正在加载设置" />
        </div>
      ) : null}
      {settingsQuery.isError ? (
        <div className="mt-4">
          <ErrorState
            message={errorMessage(settingsQuery.error)}
            onRetry={() => void settingsQuery.refetch()}
          />
        </div>
      ) : null}
      {settingsQuery.data ? (
        <>
          <div className="mt-5 flex flex-wrap items-end gap-4">
            <label className="text-sm">
              <span className="mb-1 block text-slate-600">每日新卡</span>
              <input
                className={`${inputClass} w-32`}
                type="number"
                min={0}
                value={newCards}
                onChange={(event) => {
                  setNotice(null);
                  setNewCards(event.target.value);
                }}
              />
            </label>
            <label className="text-sm">
              <span className="mb-1 block text-slate-600">每日复习上限</span>
              <input
                className={`${inputClass} w-32`}
                type="number"
                min={0}
                value={reviews}
                onChange={(event) => {
                  setNotice(null);
                  setReviews(event.target.value);
                }}
              />
            </label>
            <label className="text-sm">
              <span className="mb-1 block text-slate-600">期望保留率（%）</span>
              <input
                className={`${inputClass} w-32`}
                type="number"
                min={70}
                max={97}
                value={retention}
                onChange={(event) => {
                  setNotice(null);
                  setRetention(event.target.value);
                }}
              />
            </label>
          </div>
          <p className="mt-2 text-xs leading-5 text-slate-500">
            期望保留率可设为 70–97。数值越高，复习会越频繁。
          </p>
          <div className="mt-4 flex flex-wrap items-center gap-3">
            <button
              type="button"
              className={primaryButtonClass}
              disabled={settingsMutation.isPending}
              onClick={() => settingsMutation.mutate()}
            >
              {settingsMutation.isPending ? "保存中…" : "保存设置"}
            </button>
            {notice ? (
              <p className="text-sm text-emerald-700" role="status">
                {notice}
              </p>
            ) : null}
          </div>
          {actionError ? (
            <div className="mt-4">
              <Alert tone="error">{actionError}</Alert>
            </div>
          ) : null}
        </>
      ) : null}
    </section>
  );
}
