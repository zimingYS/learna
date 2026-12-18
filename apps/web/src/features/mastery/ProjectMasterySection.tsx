import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import {
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
} from "../../shared/ui/styles";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import type { Goal } from "../projects/api";
import { invalidateProjectQueries } from "../projects/cache";
import {
  linkProjectKnowledgePoint,
  listKnowledgePoints,
  projectMastery,
  setGoalKnowledgePoints,
  unlinkProjectKnowledgePoint,
  type GoalKnowledgePoint,
  type KnowledgePoint,
} from "./api";

type GoalWithKnowledgePoints = Goal & { knowledgePoints?: GoalKnowledgePoint[] };

const levelLabels: Record<number, string> = {
  1: "了解",
  2: "认识",
  3: "熟练",
  4: "完全掌握",
};

function GoalKnowledgeEditor({
  projectId,
  goal,
  items,
}: {
  projectId: string;
  goal: GoalWithKnowledgePoints;
  items: KnowledgePoint[];
}) {
  const queryClient = useQueryClient();
  const [open, setOpen] = useState(false);
  const [selected, setSelected] = useState("");
  const [links, setLinks] = useState<
    { knowledgePointId: string; targetLevel: number; weight: number }[]
  >(() =>
    (goal.knowledgePoints ?? []).map((item) => ({
      knowledgePointId: item.knowledgePointId,
      targetLevel: item.targetLevel,
      weight: item.weight,
    })),
  );
  const [error, setError] = useState<string | null>(null);
  const available = items.filter(
    (item) => !links.some((link) => link.knowledgePointId === item.id),
  );

  const mutation = useMutation({
    mutationFn: () => setGoalKnowledgePoints(goal.id, links),
    onSuccess: async () => {
      setError(null);
      setOpen(false);
      await invalidateProjectQueries(queryClient, projectId);
      await queryClient.invalidateQueries({ queryKey: ["projectMastery", projectId] });
    },
    onError: (mutationError) => setError(errorMessage(mutationError)),
  });

  return (
    <div className="rounded-xl border border-slate-200 p-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <p className="text-sm font-medium text-slate-900">{goal.title}</p>
          <p className="mt-0.5 text-xs text-slate-500">
            {links.length === 0
              ? "尚未关联知识点"
              : links
                  .map((link) => {
                    const kp = items.find((item) => item.id === link.knowledgePointId);
                    return `${kp?.name ?? "知识点"} · ${levelLabels[link.targetLevel] ?? ""}`;
                  })
                  .join("；")}
          </p>
        </div>
        <button
          type="button"
          className={smallButtonClass}
          onClick={() => {
            setError(null);
            setLinks(
              (goal.knowledgePoints ?? []).map((item) => ({
                knowledgePointId: item.knowledgePointId,
                targetLevel: item.targetLevel,
                weight: item.weight,
              })),
            );
            setSelected("");
            setOpen((value) => !value);
          }}
        >
          {open ? "收起" : "编辑知识点"}
        </button>
      </div>
      {open ? (
        <div className="mt-3 space-y-2 border-t border-slate-100 pt-3">
          {error ? <Alert tone="error">{error}</Alert> : null}
          {links.length === 0 ? (
            <p className="text-xs text-slate-500">添加知识点后，目标进度按权重与目标等级计算。</p>
          ) : (
            links.map((link, index) => {
              const kp = items.find((item) => item.id === link.knowledgePointId);
              return (
                <div key={link.knowledgePointId} className="flex flex-wrap items-center gap-2">
                  <span className="min-w-24 text-sm text-slate-700">
                    {kp?.name ?? "知识点"}
                  </span>
                  <select
                    aria-label={`${kp?.name ?? "知识点"}目标等级`}
                    className="rounded-lg border border-slate-300 px-2 py-1 text-xs"
                    value={link.targetLevel}
                    onChange={(event) =>
                      setLinks((current) =>
                        current.map((item, currentIndex) =>
                          currentIndex === index
                            ? { ...item, targetLevel: Number(event.target.value) }
                            : item,
                        ),
                      )
                    }
                  >
                    {[1, 2, 3, 4].map((level) => (
                      <option key={level} value={level}>
                        {levelLabels[level]}
                      </option>
                    ))}
                  </select>
                  <input
                    aria-label={`${kp?.name ?? "知识点"}权重`}
                    type="number"
                    min={0.01}
                    step={0.1}
                    className="w-20 rounded-lg border border-slate-300 px-2 py-1 text-xs"
                    value={link.weight}
                    onChange={(event) =>
                      setLinks((current) =>
                        current.map((item, currentIndex) =>
                          currentIndex === index
                            ? { ...item, weight: Number(event.target.value) }
                            : item,
                        ),
                      )
                    }
                  />
                  <button
                    type="button"
                    className="text-xs text-rose-600 hover:underline"
                    onClick={() =>
                      setLinks((current) =>
                        current.filter((_, currentIndex) => currentIndex !== index),
                      )
                    }
                  >
                    移除
                  </button>
                </div>
              );
            })
          )}
          <div className="flex flex-wrap items-center gap-2">
            <select
              aria-label="选择知识点"
              className="rounded-lg border border-slate-300 px-2 py-1 text-xs"
              value={selected}
              onChange={(event) => setSelected(event.target.value)}
            >
              <option value="">选择知识点…</option>
              {available.map((kp) => (
                <option key={kp.id} value={kp.id}>
                  {kp.name}
                </option>
              ))}
            </select>
            <button
              type="button"
              className={smallButtonClass}
              disabled={!selected}
              onClick={() => {
                if (!selected) return;
                setLinks((current) => [
                  ...current,
                  { knowledgePointId: selected, targetLevel: 2, weight: 1 },
                ]);
                setSelected("");
              }}
            >
              添加
            </button>
            <button
              type="button"
              className={primaryButtonClass}
              disabled={mutation.isPending}
              onClick={() => mutation.mutate()}
            >
              保存知识点
            </button>
          </div>
          {items.length === 0 ? (
            <p className="text-xs text-slate-500">
              还没有知识点，请先到「掌握度」页面创建。
            </p>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}

export function ProjectMasterySection({
  projectId,
  goals,
}: {
  projectId: string;
  goals: Goal[];
}) {
  const queryClient = useQueryClient();
  const kpQuery = useQuery({ queryKey: ["knowledge-points"], queryFn: listKnowledgePoints });
  const masteryQuery = useQuery({
    queryKey: ["projectMastery", projectId],
    queryFn: () => projectMastery(projectId),
  });
  const [selected, setSelected] = useState("");
  const [error, setError] = useState<string | null>(null);
  const linkMutation = useMutation({
    mutationFn: (knowledgePointId: string) =>
      linkProjectKnowledgePoint(projectId, knowledgePointId),
    onSuccess: async () => {
      setError(null);
      setSelected("");
      await queryClient.invalidateQueries({ queryKey: ["projectMastery", projectId] });
    },
    onError: (mutationError) => setError(errorMessage(mutationError)),
  });
  const unlinkMutation = useMutation({
    mutationFn: (knowledgePointId: string) =>
      unlinkProjectKnowledgePoint(projectId, knowledgePointId),
    onSuccess: async () => {
      setError(null);
      await queryClient.invalidateQueries({ queryKey: ["projectMastery", projectId] });
    },
    onError: (mutationError) => setError(errorMessage(mutationError)),
  });

  const allKnowledgePoints = kpQuery.data?.items ?? [];
  const linked = masteryQuery.data?.items ?? [];
  const available = allKnowledgePoints.filter(
    (kp) => !linked.some((item) => item.knowledgePointId === kp.id),
  );
  const masteryGoals = goals.filter((goal) => goal.criterionType === "mastery") as GoalWithKnowledgePoints[];

  return (
    <section className="space-y-4">
      <div>
        <h2 className="text-lg font-semibold text-slate-950">掌握度与知识点</h2>
        <p className="mt-1 text-sm text-slate-600">
          掌握度按知识点证据全局计算；项目进度独立。掌握度目标需要关联知识点并设置目标等级与权重。
        </p>
      </div>
      {error ? <Alert tone="error">{error}</Alert> : null}
      <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
        <div className="flex flex-wrap items-end gap-2">
          <div className="min-w-52 flex-1">
            <label className="mb-1 block text-xs font-medium text-slate-600" htmlFor="link-kp">
              关联项目知识点
            </label>
            <select
              id="link-kp"
              className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              value={selected}
              onChange={(event) => setSelected(event.target.value)}
            >
              <option value="">选择知识点…</option>
              {available.map((kp) => (
                <option key={kp.id} value={kp.id}>
                  {kp.name}
                </option>
              ))}
            </select>
          </div>
          <button
            type="button"
            className={secondaryButtonClass}
            disabled={!selected || linkMutation.isPending}
            onClick={() => selected && linkMutation.mutate(selected)}
          >
            关联知识点
          </button>
        </div>
        {kpQuery.isLoading || masteryQuery.isLoading ? (
          <div className="mt-4">
            <LoadingState label="加载知识点…" />
          </div>
        ) : kpQuery.isError ? (
          <div className="mt-4">
            <ErrorState message={errorMessage(kpQuery.error)} onRetry={() => void kpQuery.refetch()} />
          </div>
        ) : linked.length === 0 ? (
          <div className="mt-4">
            <EmptyState
              title="还没有关联知识点"
              description="先从上方选择已有知识点；也可以在「掌握度」页面创建新知识点。"
            />
          </div>
        ) : (
          <ul className="mt-4 grid gap-2 sm:grid-cols-2">
            {linked.map((item) => (
              <li
                key={item.knowledgePointId}
                className="flex items-center justify-between gap-2 rounded-xl border border-slate-200 px-3 py-2"
              >
                <div className="min-w-0">
                  <p className="truncate text-sm font-medium text-slate-800">{item.name}</p>
                  <p className="text-xs text-slate-500">
                    {item.score} 分 · {item.level}
                    {item.needsReview ? " · 需复习" : ""}
                  </p>
                </div>
                <button
                  type="button"
                  className="shrink-0 text-xs text-rose-600 hover:underline"
                  disabled={unlinkMutation.isPending}
                  onClick={() => unlinkMutation.mutate(item.knowledgePointId)}
                >
                  取消关联
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
      <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
        <h3 className="text-sm font-semibold text-slate-900">掌握度目标的知识点</h3>
        {masteryGoals.length === 0 ? (
          <p className="mt-2 text-sm text-slate-500">当前项目还没有掌握度型目标。</p>
        ) : (
          <div className="mt-3 space-y-2">
            {masteryGoals.map((goal) => (
              <GoalKnowledgeEditor
                key={goal.id}
                projectId={projectId}
                goal={goal}
                items={allKnowledgePoints}
              />
            ))}
          </div>
        )}
      </div>
    </section>
  );
}
