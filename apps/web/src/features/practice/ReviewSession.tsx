import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  badgeClass,
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
} from "../../shared/ui/styles";
import {
  attemptQuestion,
  getQuestion,
  getReviewQueue,
  type AttemptResult,
  type ReviewItem,
} from "./api";
import { questionTypeLabel } from "./labels";

const REVIEW_RATINGS = [
  { rating: 1, label: "忘记", hint: "想不起来" },
  { rating: 2, label: "模糊", hint: "只记得一部分" },
  { rating: 3, label: "记得", hint: "基本能答上" },
  { rating: 4, label: "简单", hint: "脱口而出" },
] as const;

function practiceErrorMessage(error: unknown): string {
  if (error instanceof Error && error.message === "Failed to fetch") {
    return "网络连接失败，当前卡片已保留。请检查网络后重试。";
  }
  return errorMessage(error);
}

function formatAnswer(value: unknown): string {
  if (value === null || value === undefined) return "—";
  if (typeof value === "string") return value;
  if (typeof value === "number" || typeof value === "boolean") return String(value);
  if (Array.isArray(value)) return value.map(formatAnswer).join("、");
  return JSON.stringify(value);
}

export function ReviewSession() {
  const queryClient = useQueryClient();
  const queueQuery = useQuery({ queryKey: ["review-queue"], queryFn: getReviewQueue });
  const queue = queueQuery.data;
  const [sessionItems, setSessionItems] = useState<ReviewItem[] | null>(null);
  const [index, setIndex] = useState(0);
  const [sessionEpoch, setSessionEpoch] = useState(0);

  useEffect(() => {
    if (queue && !queueQuery.isFetching && !queueQuery.isError && sessionItems === null) {
      setSessionItems([...queue.due, ...queue.newCards]);
    }
  }, [queue, queueQuery.isFetching, queueQuery.isError, sessionItems]);

  async function refreshQueries() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["review-queue"] }),
      queryClient.invalidateQueries({ queryKey: ["questions"] }),
      queryClient.invalidateQueries({ queryKey: ["wrong-questions"] }),
      queryClient.invalidateQueries({ queryKey: ["mastery"] }),
    ]);
  }

  async function reloadQueue() {
    const result = await queueQuery.refetch();
    if (result.data) {
      setSessionItems([...result.data.due, ...result.data.newCards]);
      setIndex(0);
      setSessionEpoch((value) => value + 1);
    }
  }

  const current = sessionItems?.[index] ?? null;
  const total = sessionItems?.length ?? 0;

  return (
    <section className={`${cardClass} p-5 sm:p-6`}>
      <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
        <div>
          <h2 className="text-base font-semibold text-slate-900">今日复习</h2>
          {queue ? (
            <p className="mt-1 text-sm text-slate-600">
              到期 {queue.dueCount} 张 · 逾期 {queue.overdueCount} 张 · 可学新卡 {queue.newAvailable} 张 · 预计 {queue.estimatedMinutes} 分钟
            </p>
          ) : null}
        </div>
        {sessionItems && total > 0 ? (
          <p className="text-sm tabular-nums text-slate-500" aria-live="polite">
            第 {Math.min(index + 1, total)} / {total} 张
          </p>
        ) : null}
      </div>

      {queueQuery.isLoading ? (
        <div className="mt-4">
          <LoadingState label="正在加载复习队列" />
        </div>
      ) : null}
      {queueQuery.isError ? (
        <div className="mt-4">
          <ErrorState message={practiceErrorMessage(queueQuery.error)} onRetry={() => void queueQuery.refetch()} />
        </div>
      ) : null}
      {queueQuery.isFetching && !queueQuery.isLoading ? (
        <p className="mt-3 text-xs text-slate-500">正在更新复习队列…</p>
      ) : null}

      {sessionItems && queue ? (
        sessionItems.length === 0 ? (
          <div className="mt-4">
            <EmptyState
              title="今天没有到期或新卡"
              description="可以去题库生成复习卡，或把今天留给新的学习内容。"
              action={
                <button type="button" className={secondaryButtonClass} onClick={() => void reloadQueue()}>
                  重新加载队列
                </button>
              }
            />
          </div>
        ) : current ? (
          <div className="mt-5">
            <ReviewCard
              key={`${sessionEpoch}-${current.cardId}`}
              item={current}
              onDone={() => setIndex((value) => value + 1)}
              onRefresh={refreshQueries}
            />
          </div>
        ) : (
          <div className="mt-4">
            <EmptyState
              title="今天的复习完成了"
              description={`本轮已处理 ${index} 张卡片。复习结果已保存，后续会按记忆节奏再出现。`}
              action={
                <button type="button" className={secondaryButtonClass} onClick={() => void reloadQueue()}>
                  重新加载队列
                </button>
              }
            />
          </div>
        )
      ) : null}
    </section>
  );
}

function ReviewCard({
  item,
  onDone,
  onRefresh,
}: {
  item: ReviewItem;
  onDone: () => void;
  onRefresh: () => Promise<void>;
}) {
  const question = item.question;
  const isRecall = question.questionType === "recall";
  const [revealed, setRevealed] = useState<{ answer: string; explanation: string } | null>(null);
  const [revealPending, setRevealPending] = useState(false);
  const [revealError, setRevealError] = useState<string | null>(null);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<AttemptResult["feedback"] | null>(null);
  const [textAnswer, setTextAnswer] = useState("");
  const [selectedOptions, setSelectedOptions] = useState<string[]>([]);

  const attemptMutation = useMutation({
    mutationFn: (input: { answer?: unknown; rating?: number }) =>
      attemptQuestion(question.id, input),
    onSuccess: (result) => {
      setSubmitError(null);
      if (isRecall) {
        onDone();
      } else {
        setFeedback(result.feedback);
      }
      void onRefresh();
    },
    onError: (error) => setSubmitError(practiceErrorMessage(error)),
  });

  async function revealAnswer() {
    setRevealPending(true);
    setRevealError(null);
    try {
      const detail = await getQuestion(question.id);
      setRevealed({
        answer: formatAnswer(detail.answer),
        explanation: detail.explanation,
      });
    } catch (error) {
      setRevealError(practiceErrorMessage(error));
    } finally {
      setRevealPending(false);
    }
  }

  function submitAnswer(input: { answer?: unknown; rating?: number }) {
    if (attemptMutation.isPending) return;
    setSubmitError(null);
    attemptMutation.mutate(input);
  }

  function toggleOption(option: string) {
    setSelectedOptions((current) =>
      current.includes(option) ? current.filter((item) => item !== option) : [...current, option],
    );
  }

  const stateLabel =
    item.state === "new"
      ? "新卡"
      : item.overdueDays > 0
        ? `逾期 ${item.overdueDays} 天`
        : "到期复习";

  return (
    <article className="rounded-2xl border border-slate-200 bg-slate-50/60 p-4 sm:p-5">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2">
          <span className={`${badgeClass} bg-emerald-50 text-emerald-800`}>
            {questionTypeLabel(question.questionType)}
          </span>
          <span
            className={`${badgeClass} ${
              item.state === "new" ? "bg-sky-100 text-sky-800" : item.overdueDays > 0 ? "bg-amber-100 text-amber-800" : "bg-white text-slate-600"
            }`}
          >
            {stateLabel}
          </span>
        </div>
        <span className="text-xs text-slate-400">一次一张，答完再看下一张</span>
      </div>

      <h3 className="mt-4 text-lg font-semibold leading-8 text-slate-900">
        {question.body}
      </h3>

      {submitError ? (
        <div className="mt-4">
          <Alert tone="error">{submitError}</Alert>
        </div>
      ) : null}

      {isRecall ? (
        revealed ? (
          <div className="mt-4 space-y-4">
            <div className="rounded-xl border border-emerald-100 bg-emerald-50/60 p-4">
              <p className="text-xs font-semibold uppercase tracking-wide text-emerald-800">
                参考答案
              </p>
              <p className="mt-2 whitespace-pre-wrap text-sm leading-6 text-slate-800">
                {revealed.answer}
              </p>
              {revealed.explanation ? (
                <>
                  <p className="mt-4 text-xs font-semibold uppercase tracking-wide text-emerald-800">
                    解析
                  </p>
                  <p className="mt-2 whitespace-pre-wrap text-sm leading-6 text-slate-700">
                    {revealed.explanation}
                  </p>
                </>
              ) : null}
            </div>
            <div>
              <p className="text-sm font-medium text-slate-800">刚才想起来多少？</p>
              <p className="mt-1 text-xs text-slate-500">
                评分会决定下一次复习时间。
              </p>
              <div className="mt-3 grid gap-2 sm:grid-cols-4">
                {REVIEW_RATINGS.map((rating) => (
                  <button
                    key={rating.rating}
                    type="button"
                    disabled={attemptMutation.isPending}
                    title={rating.hint}
                    onClick={() => submitAnswer({ rating: rating.rating })}
                    className={`${secondaryButtonClass} flex-col gap-0.5 py-2`}
                  >
                    <span>{rating.label}</span>
                    <span className="text-[11px] font-normal text-slate-500">{rating.hint}</span>
                  </button>
                ))}
              </div>
            </div>
          </div>
        ) : (
          <div className="mt-4 space-y-3">
            <p className="text-sm leading-6 text-slate-600">
              先在心里或纸上作答，再揭晓答案。答案揭晓前不能评分。
            </p>
            {revealError ? <Alert tone="error">{revealError}</Alert> : null}
            <button
              type="button"
              className={primaryButtonClass}
              disabled={revealPending}
              onClick={() => void revealAnswer()}
            >
              {revealPending ? "揭晓中…" : "揭晓答案"}
            </button>
          </div>
        )
      ) : feedback ? (
        <ReviewFeedback feedback={feedback} onNext={onDone} />
      ) : question.questionType === "true_false" ? (
        <div className="mt-4 flex flex-wrap gap-2">
          <button
            type="button"
            className={secondaryButtonClass}
            disabled={attemptMutation.isPending}
            onClick={() => submitAnswer({ answer: true })}
          >
            对
          </button>
          <button
            type="button"
            className={secondaryButtonClass}
            disabled={attemptMutation.isPending}
            onClick={() => submitAnswer({ answer: false })}
          >
            错
          </button>
        </div>
      ) : question.questionType === "single_choice" && question.options.length > 0 ? (
        <div className="mt-4 grid gap-2">
          {question.options.map((option) => (
            <button
              key={option}
              type="button"
              className={`${secondaryButtonClass} justify-start px-4 text-left`}
              disabled={attemptMutation.isPending}
              onClick={() => submitAnswer({ answer: option })}
            >
              {option}
            </button>
          ))}
        </div>
      ) : question.questionType === "multiple_choice" && question.options.length > 0 ? (
        <div className="mt-4 space-y-3">
          <div className="grid gap-2">
            {question.options.map((option) => {
              const selected = selectedOptions.includes(option);
              return (
                <button
                  key={option}
                  type="button"
                  aria-pressed={selected}
                  className={`${secondaryButtonClass} justify-start px-4 text-left ${
                    selected ? "border-emerald-400 bg-emerald-50 text-emerald-900" : ""
                  }`}
                  disabled={attemptMutation.isPending}
                  onClick={() => toggleOption(option)}
                >
                  {option}
                </button>
              );
            })}
          </div>
          <button
            type="button"
            className={primaryButtonClass}
            disabled={attemptMutation.isPending || selectedOptions.length === 0}
            onClick={() => submitAnswer({ answer: selectedOptions })}
          >
            {attemptMutation.isPending ? "提交中…" : "提交答案"}
          </button>
        </div>
      ) : (
        <div className="mt-4 flex flex-col gap-2 sm:flex-row">
          <input
            className={inputClass}
            value={textAnswer}
            onChange={(event) => setTextAnswer(event.target.value)}
            placeholder="输入答案"
          />
          <button
            type="button"
            className={`${secondaryButtonClass} shrink-0`}
            disabled={attemptMutation.isPending}
            onClick={() => submitAnswer({ answer: textAnswer })}
          >
            提交
          </button>
        </div>
      )}
    </article>
  );
}

function ReviewFeedback({
  feedback,
  onNext,
}: {
  feedback: AttemptResult["feedback"];
  onNext: () => void;
}) {
  const toneClass =
    feedback.status === "pending_review"
      ? "border-sky-200 bg-sky-50/70"
      : feedback.correct === false
        ? "border-rose-200 bg-rose-50/70"
        : "border-emerald-200 bg-emerald-50/70";
  const title =
    feedback.status === "pending_review"
      ? "已提交，等待人工复核。"
      : feedback.correct === true
        ? `回答正确${feedback.scorePercent != null ? `（${feedback.scorePercent} 分）` : ""}。`
        : "回答错误。";

  return (
    <div className={`mt-4 rounded-xl border p-4 ${toneClass}`}>
      <p className="text-sm font-semibold text-slate-900">{title}</p>
      {feedback.answer !== null && feedback.answer !== undefined ? (
        <p className="mt-2 whitespace-pre-wrap text-sm leading-6 text-slate-700">
          参考答案：{formatAnswer(feedback.answer)}
        </p>
      ) : null}
      {feedback.explanation ? (
        <p className="mt-2 whitespace-pre-wrap text-sm leading-6 text-slate-700">
          解析：{feedback.explanation}
        </p>
      ) : null}
      <button type="button" className={`${primaryButtonClass} mt-4`} onClick={onNext}>
        下一张
      </button>
    </div>
  );
}
