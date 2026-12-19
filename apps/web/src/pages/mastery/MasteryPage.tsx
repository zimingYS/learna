import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { PageHeader } from "../../shared/ui/PageHeader";
import { ReviewTabs } from "../../features/stats/ReviewTabs";
import {
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  selectClass,
  smallButtonClass,
} from "../../shared/ui/styles";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  addEvidence,
  createKnowledgePoint,
  listKnowledgePoints,
  listMastery,
  type MasteryView,
} from "../../features/mastery/api";

export function MasteryPage() {
  const queryClient = useQueryClient();
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [channel, setChannel] = useState("S");
  const [score, setScore] = useState("80");
  const [actionError, setActionError] = useState<string | null>(null);

  const pointsQuery = useQuery({ queryKey: ["knowledge-points"], queryFn: listKnowledgePoints });
  const masteryQuery = useQuery({ queryKey: ["mastery"], queryFn: listMastery });

  const createMutation = useMutation({
    mutationFn: () => createKnowledgePoint({ name, description }),
    onSuccess: async () => {
      setName("");
      setDescription("");
      setActionError(null);
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["knowledge-points"] }),
        queryClient.invalidateQueries({ queryKey: ["mastery"] }),
      ]);
    },
    onError: (error) => setActionError(errorMessage(error)),
  });

  const evidenceMutation = useMutation({
    mutationFn: () => {
      if (!selectedId) throw new Error("请先选择知识点");
      return addEvidence(selectedId, {
        channel,
        scorePercent: Number(score),
        quality: 1,
        source: "manual",
      });
    },
    onSuccess: async () => {
      setActionError(null);
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["mastery"] }),
        queryClient.invalidateQueries({ queryKey: ["knowledge-points"] }),
      ]);
    },
    onError: (error) => setActionError(errorMessage(error)),
  });

  const mastery = masteryQuery.data ?? [];
  const points = pointsQuery.data?.items ?? [];
  const selected = mastery.find((item) => item.knowledgePointId === selectedId) ?? null;

  return (
    <div className="space-y-6">
      <PageHeader
        title="掌握度"
        description="以检验、自评和学习记录三类证据计算掌握度。未知不会被当作 0，完全掌握需要跨日客观检验。"
      />
      <ReviewTabs />
      {actionError ? <Alert tone="error">{actionError}</Alert> : null}

      <section className={`${cardClass} p-5`}>
        <h2 className="text-base font-semibold">新增知识点</h2>
        <div className="mt-4 flex flex-col gap-3 sm:flex-row sm:flex-wrap sm:items-end">
          <label className="block w-full text-sm sm:w-auto">
            <span className="mb-1 block text-slate-600">名称</span>
            <input
              className={`${inputClass} sm:w-56`}
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder="例如：函数极限"
            />
          </label>
          <label className="block w-full text-sm sm:w-auto">
            <span className="mb-1 block text-slate-600">描述</span>
            <input
              className={`${inputClass} sm:w-80`}
              value={description}
              onChange={(event) => setDescription(event.target.value)}
              placeholder="可选"
            />
          </label>
          <button
            type="button"
            className={`${primaryButtonClass} w-full sm:w-auto`}
            disabled={createMutation.isPending || !name.trim()}
            onClick={() => createMutation.mutate()}
          >
            保存知识点
          </button>
        </div>
      </section>

      <section className={`${cardClass} p-5`}>
        <h2 className="text-base font-semibold">录入证据</h2>
        <p className="mt-1 text-sm text-slate-600">自评用 S 渠道；正式检验用 T。证据只追加、不覆盖历史。</p>
        <div className="mt-4 flex flex-col gap-3 sm:flex-row sm:flex-wrap sm:items-end">
          <label className="block w-full text-sm sm:w-auto">
            <span className="mb-1 block text-slate-600">知识点</span>
            <select
              className={`${selectClass} sm:w-56`}
              value={selectedId ?? ""}
              onChange={(event) => setSelectedId(event.target.value || null)}
            >
              <option value="">选择知识点</option>
              {points.map((point) => (
                <option key={point.id} value={point.id}>{point.name}</option>
              ))}
            </select>
          </label>
          <label className="block w-full text-sm sm:w-auto">
            <span className="mb-1 block text-slate-600">渠道</span>
            <select
              className={`${selectClass} sm:w-32`}
              value={channel}
              onChange={(event) => setChannel(event.target.value)}
            >
              <option value="S">自评 S</option>
              <option value="T">检验 T</option>
            </select>
          </label>
          <label className="block w-full text-sm sm:w-auto">
            <span className="mb-1 block text-slate-600">分数（0-100）</span>
            <input
              className={`${inputClass} sm:w-28`}
              type="number"
              min={0}
              max={100}
              value={score}
              onChange={(event) => setScore(event.target.value)}
            />
          </label>
          <button
            type="button"
            className={`${secondaryButtonClass} w-full sm:w-auto`}
            disabled={evidenceMutation.isPending || !selectedId}
            onClick={() => evidenceMutation.mutate()}
          >
            添加证据
          </button>
        </div>
        {selected ? (
          <p className="mt-3 text-sm text-slate-600">
            {selected.name}：{selected.level}（{selected.score.toFixed(1)} 分）
          </p>
        ) : null}
      </section>

      <section>
        <h2 className="mb-3 text-base font-semibold">知识点掌握度</h2>
        {masteryQuery.isLoading || pointsQuery.isLoading ? <LoadingState label="正在加载掌握度" /> : null}
        {masteryQuery.isError ? <ErrorState message={errorMessage(masteryQuery.error)} /> : null}
        {!masteryQuery.isLoading && mastery.length === 0 ? (
          <EmptyState title="还没有知识点" description="先创建知识点，再录入证据开始计算掌握度。" />
        ) : null}
        <div className="grid gap-4 md:grid-cols-2">
          {mastery.map((view) => (
            <MasteryCard key={view.knowledgePointId} view={view} active={view.knowledgePointId === selectedId} onSelect={() => setSelectedId(view.knowledgePointId)} />
          ))}
        </div>
      </section>
    </div>
  );
}

function MasteryCard({ view, active, onSelect }: { view: MasteryView; active: boolean; onSelect: () => void }) {
  return (
    <article className={`${cardClass} p-4 ${active ? "ring-2 ring-emerald-500" : ""}`}>
      <div className="flex items-start justify-between gap-3">
        <div>
          <h3 className="font-semibold">{view.name}</h3>
          <p className="mt-1 text-sm text-slate-600">
            {view.level} · {view.score.toFixed(1)} 分 · {view.evidenceCount} 条证据
          </p>
        </div>
        <div className="flex flex-col items-end gap-1 text-xs">
          {view.fullyMastered ? <span className="rounded-full bg-emerald-100 px-2 py-0.5 text-emerald-800">完全掌握</span> : null}
          {view.pendingRetest ? <span className="rounded-full bg-amber-100 px-2 py-0.5 text-amber-800">待复测</span> : null}
          {view.needsReview ? <span className="rounded-full bg-rose-100 px-2 py-0.5 text-rose-800">需复习</span> : null}
        </div>
      </div>
      <p className="mt-3 text-xs text-slate-500">
        T {view.channelScores.t.toFixed(1)} · S {view.channelScores.s.toFixed(1)} · R {view.channelScores.r.toFixed(1)}
      </p>
      <button type="button" className={`${smallButtonClass} mt-3`} onClick={onSelect}>
        选中录入
      </button>
    </article>
  );
}
