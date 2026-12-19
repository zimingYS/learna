import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { badgeClass, cardClass, smallButtonClass } from "../../shared/ui/styles";
import { listWrongQuestions, updateWrongQuestion } from "./api";
import { WRONG_STATUS_LABELS } from "./labels";

export function WrongBook() {
  const queryClient = useQueryClient();
  const [actionError, setActionError] = useState<string | null>(null);
  const wrongQuery = useQuery({
    queryKey: ["wrong-questions"],
    queryFn: listWrongQuestions,
  });
  const updateMutation = useMutation({
    mutationFn: (input: { questionId: string; status: string }) =>
      updateWrongQuestion(input.questionId, { status: input.status }),
    onSuccess: async () => {
      setActionError(null);
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["wrong-questions"] }),
        queryClient.invalidateQueries({ queryKey: ["review-queue"] }),
      ]);
    },
    onError: (error) => setActionError(errorMessage(error)),
  });

  const wrong = wrongQuery.data?.items ?? [];

  return (
    <section className={`${cardClass} p-5 sm:p-6`}>
      <div>
        <h2 className="text-base font-semibold text-slate-900">错题本</h2>
        <p className="mt-1 text-sm text-slate-600">
          答错的题会留在这里。订正后仍保留在记录里，不会改变已经产生的复习记忆。
        </p>
      </div>

      {actionError ? (
        <div className="mt-4">
          <Alert tone="error">{actionError}</Alert>
        </div>
      ) : null}

      {wrongQuery.isLoading ? (
        <div className="mt-4">
          <LoadingState label="正在加载错题本" />
        </div>
      ) : null}
      {wrongQuery.isError ? (
        <div className="mt-4">
          <ErrorState
            message={errorMessage(wrongQuery.error)}
            onRetry={() => void wrongQuery.refetch()}
          />
        </div>
      ) : null}
      {wrongQuery.data && wrong.length === 0 ? (
        <div className="mt-4">
          <EmptyState
            title="错题本还是空的"
            description="复习时答错的题目会自动出现在这里。"
          />
        </div>
      ) : null}
      {wrong.length > 0 ? (
        <ul className="mt-4 space-y-3">
          {wrong.map((item) => (
            <li
              key={item.questionId}
              className="rounded-xl border border-slate-200 p-3"
            >
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div className="min-w-0">
                  <p className="break-words text-sm font-medium text-slate-800">
                    {item.question.body}
                  </p>
                  <p className="mt-1.5 flex flex-wrap items-center gap-1.5 text-xs text-slate-500">
                    <span
                      className={`${badgeClass} ${
                        item.status === "open"
                          ? "bg-amber-100 text-amber-800"
                          : "bg-slate-100 text-slate-600"
                      }`}
                    >
                      {WRONG_STATUS_LABELS[item.status] ?? item.status}
                    </span>
                    <span>答错 {item.wrongCount} 次</span>
                  </p>
                  {item.note ? (
                    <p className="mt-2 whitespace-pre-wrap text-xs leading-5 text-slate-500">
                      备注：{item.note}
                    </p>
                  ) : null}
                </div>
                <div className="flex shrink-0 flex-wrap gap-2">
                  <button
                    type="button"
                    className={smallButtonClass}
                    disabled={updateMutation.isPending}
                    onClick={() => {
                      setActionError(null);
                      updateMutation.mutate({
                        questionId: item.questionId,
                        status: "corrected",
                      });
                    }}
                  >
                    已订正
                  </button>
                  <button
                    type="button"
                    className={smallButtonClass}
                    disabled={updateMutation.isPending}
                    onClick={() => {
                      setActionError(null);
                      updateMutation.mutate({
                        questionId: item.questionId,
                        status: "ignored",
                      });
                    }}
                  >
                    忽略
                  </button>
                </div>
              </div>
            </li>
          ))}
        </ul>
      ) : null}
    </section>
  );
}
