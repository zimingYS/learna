import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import type { Goal } from "../projects/api";
import { errorMessage } from "../../shared/lib/errors";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { smallButtonClass } from "../../shared/ui/styles";

import {
  createGoalEvaluation,
  decideGoalEvaluation,
  listGoalEvaluations,
} from "./evaluationApi";

type GoalWithCriterion = Goal & { criterionType?: string; progress?: { aiEstimated?: boolean } };

const statusLabels: Record<string, string> = {
  pending: "待你确认",
  accepted: "已采用（仅作 AI 估计）",
  rejected: "已拒绝",
};

export function GoalAiEvaluations({
  projectId,
  goals,
}: {
  projectId: string;
  goals: Goal[];
}) {
  const aiGoals = (goals as GoalWithCriterion[]).filter(
    (goal) => goal.criterionType === "ai_judgment",
  );
  return (
    <section className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
      <h2 className="text-base font-semibold text-slate-950">AI 判定目标评估</h2>
      <p className="mt-1 text-xs leading-5 text-slate-500">
        AI 只给出估计进度与说明。你确认前不会进入目标进度，且 AI 估计不能替代你的目标完成确认。
      </p>
      <div className="mt-4 space-y-4">
        {aiGoals.length === 0 ? (
          <EmptyState title="当前项目没有 AI 判定型目标。" />
        ) : (
          aiGoals.map((goal) => (
            <GoalEvaluationCard
              key={goal.id}
              projectId={projectId}
              goal={goal}
            />
          ))
        )}
      </div>
    </section>
  );
}

function GoalEvaluationCard({
  projectId,
  goal,
}: {
  projectId: string;
  goal: GoalWithCriterion;
}) {
  const queryClient = useQueryClient();
  const [evidence, setEvidence] = useState("");
  const [actionError, setActionError] = useState<string | null>(null);
  const evaluationsQuery = useQuery({
    queryKey: ["goalAiEvaluations", projectId, goal.id],
    queryFn: () => listGoalEvaluations(projectId, goal.id),
  });
  const invalidate = async () => {
    await queryClient.invalidateQueries({ queryKey: ["project", projectId] });
    await queryClient.invalidateQueries({
      queryKey: ["goalAiEvaluations", projectId, goal.id],
    });
  };
  const createMutation = useMutation({
    mutationFn: () => createGoalEvaluation(projectId, goal.id, evidence.trim()),
    onSuccess: async () => {
      setActionError(null);
      setEvidence("");
      await invalidate();
    },
    onError: (caught) => setActionError(errorMessage(caught)),
  });
  const decideMutation = useMutation({
    mutationFn: (input: { evaluationId: string; accept: boolean }) =>
      decideGoalEvaluation(projectId, input.evaluationId, input.accept),
    onSuccess: async () => {
      setActionError(null);
      await invalidate();
    },
    onError: (caught) => setActionError(errorMessage(caught)),
  });

  const progress = goal.progress as Goal["progress"] & { aiEstimated?: boolean };
  const percentLabel =
    progress.percent === null
      ? "未知"
      : `${progress.percent}%${progress.aiEstimated ? "（含 AI 估计）" : ""}`;

  return (
    <article className="rounded-xl border border-slate-200 p-3">
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div className="min-w-0">
          <h3 className="break-words text-sm font-semibold text-slate-950">{goal.title}</h3>
          <p className="mt-1 text-xs text-slate-500">当前进度：{percentLabel}</p>
        </div>
        {goal.completedAt ? (
          <span className="text-xs text-emerald-700">已确认完成</span>
        ) : null}
      </div>

      <div className="mt-3 space-y-2">
        <textarea
          value={evidence}
          onChange={(event) => setEvidence(event.target.value)}
          placeholder="粘贴或写下你完成目标的证据，帮助 AI 评估（最多 4000 字）。"
          rows={3}
          className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 outline-none focus:border-slate-500"
        />
        <button
          type="button"
          disabled={createMutation.isPending || evidence.trim().length === 0}
          onClick={() => createMutation.mutate()}
          className={smallButtonClass}
        >
          {createMutation.isPending ? "评估中…" : "提交证据并获取 AI 估计"}
        </button>
      </div>
      {actionError ? <Alert tone="error">{actionError}</Alert> : null}

      <div className="mt-3 space-y-2">
        {evaluationsQuery.isPending ? (
          <LoadingState label="加载评估记录…" />
        ) : evaluationsQuery.isError ? (
          <ErrorState
            message={errorMessage(evaluationsQuery.error)}
            onRetry={() => void evaluationsQuery.refetch()}
          />
        ) : evaluationsQuery.data.items.length === 0 ? (
          <p className="text-xs text-slate-500">还没有 AI 评估记录。</p>
        ) : (
          evaluationsQuery.data.items.map((evaluation) => (
            <div
              key={evaluation.id}
              className="rounded-lg bg-slate-50 p-3 text-xs text-slate-700"
            >
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span className="font-semibold text-slate-900">
                  AI 估计 {evaluation.estimatedPercent}% · 置信度{" "}
                  {Math.round(evaluation.confidence * 100)}%
                </span>
                <span className="text-slate-500">{statusLabels[evaluation.status]}</span>
              </div>
              {evaluation.summary ? (
                <p className="mt-1 leading-5">{evaluation.summary}</p>
              ) : null}
              <p className="mt-1 whitespace-pre-wrap break-words text-slate-500">
                证据：{evaluation.evidence}
              </p>
              {evaluation.status === "pending" ? (
                <div className="mt-2 flex gap-2">
                  <button
                    type="button"
                    disabled={decideMutation.isPending}
                    onClick={() =>
                      decideMutation.mutate({
                        evaluationId: evaluation.id,
                        accept: true,
                      })
                    }
                    className={smallButtonClass}
                  >
                    采用为 AI 估计
                  </button>
                  <button
                    type="button"
                    disabled={decideMutation.isPending}
                    onClick={() =>
                      decideMutation.mutate({
                        evaluationId: evaluation.id,
                        accept: false,
                      })
                    }
                    className={smallButtonClass}
                  >
                    拒绝
                  </button>
                </div>
              ) : null}
            </div>
          ))
        )}
      </div>
    </article>
  );
}
