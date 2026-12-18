import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, LoadingState } from "../../shared/ui/states";
import { getReviewSettings, updateReviewSettings } from "./api";

export function ReviewSettingsSection() {
  const queryClient = useQueryClient();
  const settingsQuery = useQuery({ queryKey: ["review-settings"], queryFn: getReviewSettings });
  const [newCards, setNewCards] = useState("20");
  const [reviews, setReviews] = useState("200");
  const [retention, setRetention] = useState("90");
  const [error, setError] = useState<string | null>(null);

  const mutation = useMutation({
    mutationFn: () =>
      updateReviewSettings({
        newCardsPerDay: Number(newCards),
        reviewsPerDay: Number(reviews),
        desiredRetention: Math.min(0.97, Math.max(0.70, Number(retention) / 100)),
      }),
    onSuccess: async () => {
      setError(null);
      await queryClient.invalidateQueries({ queryKey: ["review-settings"] });
    },
    onError: (mutationError) => setError(errorMessage(mutationError)),
  });

  const current = settingsQuery.data;
  return (
    <section className="max-w-2xl rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
      <h2 className="text-base font-semibold text-slate-950">FSRS 复习设置</h2>
      <p className="mt-1 text-sm leading-6 text-slate-600">
        默认每天 20 张新卡、复习 200 张，期望保留率 90%。项目可以单独覆盖每日新卡与复习上限；学习日在 04:00 重置。
      </p>
      {error ? <div className="mt-3"><Alert tone="error">{error}</Alert></div> : null}
      {settingsQuery.isLoading ? (
        <div className="mt-4"><LoadingState /></div>
      ) : current ? (
        <div className="mt-4 flex flex-wrap items-end gap-3">
          <label className="text-sm">
            <span className="mb-1 block text-slate-600">每日新卡</span>
            <input
              className="w-24 rounded-lg border border-slate-300 px-3 py-2 text-sm"
              type="number"
              min={0}
              max={200}
              value={newCards}
              onChange={(event) => setNewCards(event.target.value)}
              placeholder={String(current.newCardsPerDay)}
            />
          </label>
          <label className="text-sm">
            <span className="mb-1 block text-slate-600">每日复习上限</span>
            <input
              className="w-24 rounded-lg border border-slate-300 px-3 py-2 text-sm"
              type="number"
              min={0}
              max={2000}
              value={reviews}
              onChange={(event) => setReviews(event.target.value)}
              placeholder={String(current.reviewsPerDay)}
            />
          </label>
          <label className="text-sm">
            <span className="mb-1 block text-slate-600">期望保留率（%）</span>
            <input
              className="w-24 rounded-lg border border-slate-300 px-3 py-2 text-sm"
              type="number"
              min={70}
              max={97}
              value={retention}
              onChange={(event) => setRetention(event.target.value)}
              placeholder={String(Math.round(current.desiredRetention * 100))}
            />
          </label>
          <button
            type="button"
            className="rounded-lg border border-slate-300 px-3 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
            disabled={mutation.isPending}
            onClick={() => mutation.mutate()}
          >
            保存复习设置
          </button>
        </div>
      ) : null}
    </section>
  );
}
