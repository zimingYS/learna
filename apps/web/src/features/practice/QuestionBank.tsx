import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  badgeClass,
  cardClass,
  inputClass,
  primaryButtonClass,
  selectClass,
} from "../../shared/ui/styles";
import { createCard, createQuestion, listQuestions } from "./api";
import { questionTypeLabel } from "./labels";

export function QuestionBank() {
  const queryClient = useQueryClient();
  const [questionType, setQuestionType] = useState("single_choice");
  const [body, setBody] = useState("");
  const [options, setOptions] = useState("");
  const [answer, setAnswer] = useState("");
  const [explanation, setExplanation] = useState("");
  const [actionError, setActionError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const questionsQuery = useQuery({
    queryKey: ["questions"],
    queryFn: () => listQuestions(),
  });

  async function refreshAll() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["questions"] }),
      queryClient.invalidateQueries({ queryKey: ["review-queue"] }),
    ]);
  }

  const createMutation = useMutation({
    mutationFn: () => {
      const parsedOptions = options
        .split(",")
        .map((item) => item.trim())
        .filter(Boolean);
      let parsedAnswer: unknown = answer.trim();
      if (questionType === "true_false") {
        parsedAnswer = answer.trim().toLowerCase() === "true";
      }
      return createQuestion({
        questionType,
        body: body.trim(),
        options:
          questionType === "recall" || questionType === "true_false"
            ? []
            : parsedOptions,
        answer: parsedAnswer,
        explanation: explanation.trim(),
      });
    },
    onSuccess: async () => {
      setActionError(null);
      setNotice("题目已保存，可以在列表里为它生成复习卡。");
      setBody("");
      setOptions("");
      setAnswer("");
      setExplanation("");
      await refreshAll();
    },
    onError: (error) => {
      setNotice(null);
      setActionError(errorMessage(error));
    },
  });

  const cardMutation = useMutation({
    mutationFn: (questionId: string) => createCard(questionId),
    onSuccess: async () => {
      setActionError(null);
      setNotice("复习卡已生成，今天会进入复习队列。");
      await refreshAll();
    },
    onError: (error) => {
      setNotice(null);
      setActionError(errorMessage(error));
    },
  });

  const questions = questionsQuery.data?.items ?? [];

  return (
    <section className={`${cardClass} p-5 sm:p-6`}>
      <div>
        <h2 className="text-base font-semibold text-slate-900">新建题目</h2>
        <p className="mt-1 text-sm text-slate-600">
          先写下题干和答案。保存后可以为题目生成一张复习卡。
        </p>
      </div>

      <div className="mt-4 grid gap-3 md:grid-cols-2">
        <label className="text-sm">
          <span className="mb-1 block text-slate-600">类型</span>
          <select
            className={selectClass}
            value={questionType}
            onChange={(event) => setQuestionType(event.target.value)}
          >
            <option value="single_choice">单选</option>
            <option value="true_false">判断</option>
            <option value="recall">自评回忆</option>
          </select>
        </label>
        <label className="text-sm">
          <span className="mb-1 block text-slate-600">题干</span>
          <input
            className={inputClass}
            value={body}
            onChange={(event) => setBody(event.target.value)}
            placeholder="这道题要问什么？"
          />
        </label>
        {questionType === "single_choice" ? (
          <label className="text-sm">
            <span className="mb-1 block text-slate-600">选项（用逗号分隔）</span>
            <input
              className={inputClass}
              value={options}
              onChange={(event) => setOptions(event.target.value)}
              placeholder="选项 A，选项 B，选项 C"
            />
          </label>
        ) : null}
        <label className="text-sm">
          <span className="mb-1 block text-slate-600">
            {questionType === "recall"
              ? "参考答案"
              : `答案${questionType === "true_false" ? "（填写 true 或 false）" : ""}`}
          </span>
          <input
            className={inputClass}
            value={answer}
            onChange={(event) => setAnswer(event.target.value)}
            placeholder={
              questionType === "recall"
                ? "写下核对时用来对照的要点"
                : questionType === "true_false"
                  ? "true"
                  : "填写正确答案"
            }
          />
        </label>
        <label className="text-sm md:col-span-2">
          <span className="mb-1 block text-slate-600">解析（可选）</span>
          <input
            className={inputClass}
            value={explanation}
            onChange={(event) => setExplanation(event.target.value)}
            placeholder="为什么是这个答案？"
          />
        </label>
      </div>

      <div className="mt-4 flex flex-wrap items-center gap-3">
        <button
          type="button"
          className={primaryButtonClass}
          disabled={
            createMutation.isPending ||
            !body.trim() ||
            !answer.trim() ||
            (questionType === "single_choice" && !options.trim())
          }
          onClick={() => createMutation.mutate()}
        >
          {createMutation.isPending ? "保存中…" : "保存题目"}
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

      <div className="mt-6 border-t border-slate-100 pt-5">
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <h2 className="text-base font-semibold text-slate-900">题库</h2>
          {questions.length > 0 ? (
            <span className="text-xs text-slate-500">共 {questions.length} 道题</span>
          ) : null}
        </div>

        {questionsQuery.isLoading ? (
          <div className="mt-4">
            <LoadingState label="正在加载题库" />
          </div>
        ) : null}
        {questionsQuery.isError ? (
          <div className="mt-4">
            <ErrorState
              message={errorMessage(questionsQuery.error)}
              onRetry={() => void questionsQuery.refetch()}
            />
          </div>
        ) : null}
        {questionsQuery.data && questions.length === 0 ? (
          <div className="mt-4">
            <EmptyState
              title="题库还是空的"
              description="先创建一道题，再为它生成复习卡片。"
            />
          </div>
        ) : null}
        {questions.length > 0 ? (
          <ul className="mt-4 space-y-3">
            {questions.map((question) => (
              <li
                key={question.id}
                className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-200 p-3"
              >
                <div className="min-w-0">
                  <p className="break-words text-sm font-medium text-slate-800">
                    {question.body}
                  </p>
                  <p className="mt-1 flex flex-wrap items-center gap-1.5 text-xs text-slate-500">
                    <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
                      {questionTypeLabel(question.questionType)}
                    </span>
                    <span>难度 {question.difficulty}</span>
                    <span>·</span>
                    <span>{question.hasCard ? "已有卡片" : "暂无卡片"}</span>
                  </p>
                </div>
                {!question.hasCard ? (
                  <button
                    type="button"
                    className={`${primaryButtonClass} shrink-0`}
                    disabled={cardMutation.isPending}
                    onClick={() => {
                      setActionError(null);
                      setNotice(null);
                      cardMutation.mutate(question.id);
                    }}
                  >
                    生成卡片
                  </button>
                ) : null}
              </li>
            ))}
          </ul>
        ) : null}
      </div>
    </section>
  );
}
