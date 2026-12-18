import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { PageHeader } from "../../shared/ui/PageHeader";
import {
  badgeClass,
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  selectClass,
  smallButtonClass,
} from "../../shared/ui/styles";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  attemptQuestion,
  createCard,
  createQuestion,
  getQuestion,
  getReviewQueue,
  getReviewSettings,
  listQuestions,
  listWrongQuestions,
  updateReviewSettings,
  updateWrongQuestion,
  type AttemptResult,
  type ReviewItem,
} from "../../features/practice/api";

export function PracticePage() {
  const queryClient = useQueryClient();
  const [questionType, setQuestionType] = useState("single_choice");
  const [body, setBody] = useState("");
  const [options, setOptions] = useState("");
  const [answer, setAnswer] = useState("");
  const [explanation, setExplanation] = useState("");
  const [actionError, setActionError] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<AttemptResult["feedback"] | null>(null);
  const [revealed, setRevealed] = useState<Record<string, string>>({});
  const [newCards, setNewCards] = useState("20");
  const [reviews, setReviews] = useState("200");
  const [retention, setRetention] = useState("90");

  const queueQuery = useQuery({ queryKey: ["review-queue"], queryFn: getReviewQueue });
  const questionsQuery = useQuery({ queryKey: ["questions"], queryFn: () => listQuestions() });
  const wrongQuery = useQuery({ queryKey: ["wrong-questions"], queryFn: listWrongQuestions });
  const settingsQuery = useQuery({ queryKey: ["review-settings"], queryFn: getReviewSettings });

  const refreshAll = async () => {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["review-queue"] }),
      queryClient.invalidateQueries({ queryKey: ["questions"] }),
      queryClient.invalidateQueries({ queryKey: ["wrong-questions"] }),
      queryClient.invalidateQueries({ queryKey: ["mastery"] }),
    ]);
  };

  const createMutation = useMutation({
    mutationFn: () => {
      const parsedOptions = options
        .split(",")
        .map((item) => item.trim())
        .filter(Boolean);
      let parsedAnswer: unknown = answer.trim();
      if (questionType === "true_false") parsedAnswer = answer.trim().toLowerCase() === "true";
      return createQuestion({
        questionType,
        body: body.trim(),
        options: questionType === "recall" || questionType === "true_false" ? [] : parsedOptions,
        answer: questionType === "recall" ? undefined : parsedAnswer,
        explanation: explanation.trim(),
      });
    },
    onSuccess: async () => {
      setActionError(null);
      setBody("");
      setOptions("");
      setAnswer("");
      setExplanation("");
      await refreshAll();
    },
    onError: (error) => setActionError(errorMessage(error)),
  });

  const cardMutation = useMutation({
    mutationFn: (questionId: string) => createCard(questionId),
    onSuccess: refreshAll,
    onError: (error) => setActionError(errorMessage(error)),
  });

  const attemptMutation = useMutation({
    mutationFn: (input: { questionId: string; answer?: unknown; rating?: number }) =>
      attemptQuestion(input.questionId, { answer: input.answer, rating: input.rating }),
    onSuccess: async (result) => {
      setFeedback(result.feedback);
      setActionError(null);
      await refreshAll();
    },
    onError: (error) => setActionError(errorMessage(error)),
  });

  const wrongMutation = useMutation({
    mutationFn: (input: { questionId: string; status: string }) =>
      updateWrongQuestion(input.questionId, { status: input.status }),
    onSuccess: refreshAll,
  });

  const settingsMutation = useMutation({
    mutationFn: () =>
      updateReviewSettings({
        newCardsPerDay: Number(newCards),
        reviewsPerDay: Number(reviews),
        desiredRetention: Math.min(0.97, Math.max(0.70, Number(retention) / 100)),
      }),
    onSuccess: async () => {
      setActionError(null);
      await queryClient.invalidateQueries({ queryKey: ["review-settings"] });
      await refreshAll();
    },
    onError: (error) => setActionError(errorMessage(error)),
  });

  const queue = queueQuery.data;
  const questions = questionsQuery.data?.items ?? [];
  const wrong = wrongQuery.data?.items ?? [];

  async function reveal(questionId: string) {
    const detail = await getQuestion(questionId);
    const answerText =
      typeof detail.answer === "string" ? detail.answer : JSON.stringify(detail.answer);
    setRevealed((current) => ({
      ...current,
      [questionId]: `${answerText ?? "—"}\n${detail.explanation}`,
    }));
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="题库与复习"
        description="用题目、卡片和 FSRS 复习闭环保持记忆。自评回忆只计入 S 渠道，客观作答计入 T 渠道。"
      />
      {actionError ? <Alert tone="error">{actionError}</Alert> : null}
      {feedback ? (
        <Alert tone={feedback.correct === false ? "error" : "info"}>
          {feedback.status === "pending_review"
            ? "已提交，等待人工复核。"
            : feedback.correct === true
              ? `回答正确（${feedback.scorePercent ?? 100} 分）。`
              : feedback.correct === false
                ? `回答错误。参考答案：${JSON.stringify(feedback.answer)}`
                : `已记录（评分 ${feedback.rating ?? "—"}）。`}
          {feedback.explanation ? ` 解析：${feedback.explanation}` : ""}
        </Alert>
      ) : null}

      <section className={`${cardClass} p-5`}>
        <h2 className="text-base font-semibold">今日复习</h2>
        {queueQuery.isLoading ? <LoadingState label="正在加载复习队列" /> : null}
        {queueQuery.isError ? <ErrorState message={errorMessage(queueQuery.error)} /> : null}
        {queue && (
          <>
            <p className="mt-1 text-sm text-slate-600">
              到期 {queue.dueCount} 张 · 逾期 {queue.overdueCount} 张 · 可学新卡 {queue.newAvailable} 张 · 预计 {queue.estimatedMinutes} 分钟
            </p>
            {queue.due.length + queue.newCards.length === 0 ? (
              <p className="mt-4 text-sm text-slate-500">今天没有到期或新卡。</p>
            ) : (
              <div className="mt-4 space-y-4">
                {[...queue.due, ...queue.newCards].map((item) => (
                  <ReviewItemCard
                    key={item.cardId}
                    item={item}
                    revealed={revealed[item.question.id]}
                    onReveal={() => void reveal(item.question.id)}
                    onAttempt={(answer) =>
                      attemptMutation.mutate({ questionId: item.question.id, answer })
                    }
                    onRate={(rating) =>
                      attemptMutation.mutate({ questionId: item.question.id, rating })
                    }
                  />
                ))}
              </div>
            )}
          </>
        )}
      </section>

      <section className={`${cardClass} p-5`}>
        <h2 className="text-base font-semibold">新建题目</h2>
        <div className="mt-4 grid gap-3 md:grid-cols-2">
          <label className="text-sm">
            <span className="mb-1 block text-slate-600">类型</span>
            <select className={selectClass} value={questionType} onChange={(event) => setQuestionType(event.target.value)}>
              <option value="single_choice">单选</option>
              <option value="true_false">判断</option>
              <option value="recall">自评回忆</option>
            </select>
          </label>
          <label className="text-sm">
            <span className="mb-1 block text-slate-600">题干</span>
            <input className={inputClass} value={body} onChange={(event) => setBody(event.target.value)} />
          </label>
          {questionType === "single_choice" ? (
            <label className="text-sm">
              <span className="mb-1 block text-slate-600">选项（逗号分隔）</span>
              <input className={inputClass} value={options} onChange={(event) => setOptions(event.target.value)} />
            </label>
          ) : null}
          {questionType !== "recall" ? (
            <label className="text-sm">
              <span className="mb-1 block text-slate-600">答案（选择题写选项文本，判断写 true/false）</span>
              <input className={inputClass} value={answer} onChange={(event) => setAnswer(event.target.value)} />
            </label>
          ) : null}
          <label className="text-sm md:col-span-2">
            <span className="mb-1 block text-slate-600">解析</span>
            <input className={inputClass} value={explanation} onChange={(event) => setExplanation(event.target.value)} />
          </label>
        </div>
        <button
          type="button"
          className={`${primaryButtonClass} mt-4`}
          disabled={createMutation.isPending || !body.trim()}
          onClick={() => createMutation.mutate()}
        >
          保存题目
        </button>
      </section>

      <section className={`${cardClass} p-5`}>
        <h2 className="text-base font-semibold">题库</h2>
        {questions.length === 0 ? (
          <div className="mt-4"><EmptyState title="题库还是空的" description="先创建一道题，再为它生成复习卡片。" /></div>
        ) : (
          <ul className="mt-4 space-y-3">
            {questions.map((question) => (
              <li key={question.id} className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-200 p-3">
                <div>
                  <p className="text-sm font-medium">{question.body}</p>
                  <p className="mt-1 text-xs text-slate-500">
                    {question.questionType} · 难度 {question.difficulty} · {question.hasCard ? "已有卡片" : "暂无卡片"}
                  </p>
                </div>
                {!question.hasCard ? (
                  <button
                    type="button"
                    className={smallButtonClass}
                    disabled={cardMutation.isPending}
                    onClick={() => cardMutation.mutate(question.id)}
                  >
                    生成卡片
                  </button>
                ) : null}
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className={`${cardClass} p-5`}>
        <h2 className="text-base font-semibold">错题本</h2>
        {wrong.length === 0 ? (
          <p className="mt-3 text-sm text-slate-500">暂无错题。</p>
        ) : (
          <ul className="mt-4 space-y-3">
            {wrong.map((item) => (
              <li key={item.questionId} className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-200 p-3">
                <div>
                  <p className="text-sm font-medium">{item.question.body}</p>
                  <p className="mt-1 text-xs text-slate-500">状态 {item.status} · 答错 {item.wrongCount} 次</p>
                </div>
                <div className="flex gap-2">
                  <button type="button" className={smallButtonClass} onClick={() => wrongMutation.mutate({ questionId: item.questionId, status: "corrected" })}>已订正</button>
                  <button type="button" className={smallButtonClass} onClick={() => wrongMutation.mutate({ questionId: item.questionId, status: "ignored" })}>忽略</button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className={`${cardClass} p-5`}>
        <h2 className="text-base font-semibold">FSRS 复习设置</h2>
        {settingsQuery.isLoading ? <LoadingState label="正在加载设置" /> : null}
        {settingsQuery.data && (
          <div className="mt-4 flex flex-wrap items-end gap-3">
            <label className="text-sm">
              <span className="mb-1 block text-slate-600">每日新卡</span>
              <input className={`${inputClass} w-28`} type="number" value={newCards} onChange={(event) => setNewCards(event.target.value)} />
            </label>
            <label className="text-sm">
              <span className="mb-1 block text-slate-600">每日复习上限</span>
              <input className={`${inputClass} w-28`} type="number" value={reviews} onChange={(event) => setReviews(event.target.value)} />
            </label>
            <label className="text-sm">
              <span className="mb-1 block text-slate-600">期望保留率（%）</span>
              <input className={`${inputClass} w-28`} type="number" value={retention} onChange={(event) => setRetention(event.target.value)} />
            </label>
            <button
              type="button"
              className={secondaryButtonClass}
              disabled={settingsMutation.isPending}
              onClick={() => settingsMutation.mutate()}
            >
              保存设置
            </button>
          </div>
        )}
      </section>
    </div>
  );
}

function ReviewItemCard({
  item,
  revealed,
  onReveal,
  onAttempt,
  onRate,
}: {
  item: ReviewItem;
  revealed?: string;
  onReveal: () => void;
  onAttempt: (answer: unknown) => void;
  onRate: (rating: number) => void;
}) {
  const [text, setText] = useState("");
  return (
    <article className="rounded-xl border border-slate-200 p-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="text-sm font-medium">{item.question.body}</p>
        <span className={`${badgeClass} ${item.state === "new" ? "bg-sky-100 text-sky-800" : "bg-slate-100 text-slate-700"}`}>
          {item.state === "new" ? "新卡" : `到期 ${item.dueDate}`}
        </span>
      </div>
      {item.kind === "recall" ? (
        <div className="mt-3 space-y-2">
          <button type="button" className={smallButtonClass} onClick={onReveal}>先回忆，再揭晓</button>
          {revealed ? <div className="whitespace-pre-wrap rounded-lg bg-slate-50 p-3 text-sm">{revealed}</div> : null}
          <div className="flex flex-wrap gap-2">
            {[1, 2, 3, 4].map((rating) => (
              <button key={rating} type="button" className={smallButtonClass} onClick={() => onRate(rating)}>
                {["忘记", "模糊", "记得", "简单"][rating - 1]}
              </button>
            ))}
          </div>
        </div>
      ) : item.question.questionType === "true_false" ? (
        <div className="mt-3 flex gap-2">
          <button type="button" className={smallButtonClass} onClick={() => onAttempt(true)}>对</button>
          <button type="button" className={smallButtonClass} onClick={() => onAttempt(false)}>错</button>
        </div>
      ) : item.question.questionType === "single_choice" && item.question.options.length > 0 ? (
        <div className="mt-3 flex flex-wrap gap-2">
          {item.question.options.map((option) => (
            <button key={option} type="button" className={smallButtonClass} onClick={() => onAttempt(option)}>
              {option}
            </button>
          ))}
        </div>
      ) : (
        <div className="mt-3 flex gap-2">
          <input className={inputClass} value={text} onChange={(event) => setText(event.target.value)} placeholder="输入答案" />
          <button type="button" className={secondaryButtonClass} onClick={() => onAttempt(text)}>提交</button>
        </div>
      )}
    </article>
  );
}
