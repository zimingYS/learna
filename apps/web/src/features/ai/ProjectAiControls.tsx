import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { smallButtonClass } from "../../shared/ui/styles";

import {
  applyChangeSet,
  createPlanProposal,
  listChangeSets,
  listPreauthorizations,
  pausePreauthorizations,
  rejectChangeSet,
  runPreauthorization,
  undoChangeSet,
  updatePreauthorization,
  type ChangeSetRow,
} from "./actionsApi";

const statusLabels: Record<string, string> = {
  pending: "待确认",
  applied: "已应用",
  rejected: "已拒绝",
  undone: "已撤回",
  failed: "失败",
  expired: "已过期",
};

const actionLabels: Record<string, { label: string; description: string }> = {
  b1_planning: {
    label: "B1 排期调整",
    description: "允许 AI 在低风险范围内提交计划调整并自动应用（默认关闭，按项目启用）。",
  },
  b2_tagging: {
    label: "B2 自动标签",
    description: "允许 AI 为空的标签位补充分类/标签（不覆盖已有标签）。",
  },
  b3_goal_progress: {
    label: "B3 目标进度",
    description: "允许 AI 对已选目标提交由机器可判标准计算出的进度（不代确认项目完成）。",
  },
};

export function ProjectAiControls({ projectId }: { projectId: string }) {
  const queryClient = useQueryClient();
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const changeSetsQuery = useQuery({
    queryKey: ["aiChangeSets", projectId],
    queryFn: () => listChangeSets(projectId),
  });
  const preauthQuery = useQuery({
    queryKey: ["aiPreauth", projectId],
    queryFn: () => listPreauthorizations(projectId),
  });
  const invalidate = async () => {
    await queryClient.invalidateQueries({ queryKey: ["aiChangeSets", projectId] });
    await queryClient.invalidateQueries({ queryKey: ["aiPreauth", projectId] });
  };
  const handleError = (caught: unknown) => {
    setMessage(null);
    setError(errorMessage(caught));
  };
  const proposalMutation = useMutation({
    mutationFn: () => createPlanProposal(projectId),
    onSuccess: async () => {
      setError(null);
      setMessage("已生成一份待确认的排期变更集。");
      await invalidate();
    },
    onError: handleError,
  });
  const setPreauthMutation = useMutation({
    mutationFn: (input: { actionType: string; enabled: boolean }) =>
      updatePreauthorization(projectId, input.actionType, { enabled: input.enabled }),
    onSuccess: async () => {
      setError(null);
      setMessage("预授权设置已更新。");
      await invalidate();
    },
    onError: handleError,
  });
  const pauseMutation = useMutation({
    mutationFn: () => pausePreauthorizations(projectId),
    onSuccess: async () => {
      setError(null);
      setMessage("已暂停全部预授权。");
      await invalidate();
    },
    onError: handleError,
  });
  const runMutation = useMutation({
    mutationFn: (actionType: string) => runPreauthorization(projectId, actionType),
    onSuccess: async (row) => {
      setError(null);
      setMessage(row ? "预授权已执行，并生成了一份变更记录。" : "预授权已检查，目前没有需要执行的变更。");
      await invalidate();
    },
    onError: handleError,
  });

  const pending = proposalMutation.isPending || setPreauthMutation.isPending || pauseMutation.isPending || runMutation.isPending;
  const grantedCount = preauthQuery.data?.items.filter((item) => item.enabled).length ?? 0;

  return (
    <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="text-base font-semibold text-slate-950">AI 共决</h2>
          <p className="mt-1 text-sm leading-6 text-slate-600">
            生成式变更始终以待确认的变更集呈现；低风险预授权默认关闭，可按动作开启并随时暂停。
          </p>
        </div>
        <button
          type="button"
          disabled={pending}
          onClick={() => {
            setMessage(null);
            proposalMutation.mutate();
          }}
          className={smallButtonClass}
        >
          生成排期建议
        </button>
      </div>
      {error ? <Alert>{error}</Alert> : null}
      {message ? <Alert tone="success">{message}</Alert> : null}
      {changeSetsQuery.isPending || preauthQuery.isPending ? <LoadingState /> : null}
      {changeSetsQuery.isError || preauthQuery.isError ? (
        <ErrorState
          message={errorMessage(changeSetsQuery.error ?? preauthQuery.error)}
          onRetry={() => {
            void changeSetsQuery.refetch();
            void preauthQuery.refetch();
          }}
        />
      ) : null}

      <div className="mt-4 rounded-xl border border-slate-200 p-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <p className="text-sm font-medium text-slate-800">
            低风险预授权（启用 {grantedCount} 项）
          </p>
          <button
            type="button"
            disabled={pending || grantedCount === 0}
            onClick={() => {
              setMessage(null);
              pauseMutation.mutate();
            }}
            className={smallButtonClass}
          >
            全部暂停
          </button>
        </div>
        <ul className="mt-3 space-y-2">
          {preauthQuery.data?.items.map((item) => {
            const meta = actionLabels[item.actionType] ?? {
              label: item.actionType,
              description: "",
            };
            const isUnsupportedTagging = item.actionType === "b2_tagging";
            return (
              <li
                key={item.actionType}
                className="flex items-start justify-between gap-3 rounded-xl border border-slate-200 p-3"
              >
                <span className="text-sm">
                  <span className="block font-medium text-slate-800">{meta.label}</span>
                  <span className="block text-xs leading-5 text-slate-500">
                    {meta.description}
                    {isUnsupportedTagging ? "（后端暂未启用自动打标执行）" : ""}
                  </span>
                </span>
                <button
                  type="button"
                  disabled={pending}
                  onClick={() => {
                    setMessage(null);
                    setPreauthMutation.mutate({
                      actionType: item.actionType,
                      enabled: !item.enabled,
                    });
                  }}
                  className={`${smallButtonClass} shrink-0 ${
                    item.enabled ? "border-emerald-400 bg-emerald-50 text-emerald-800" : ""
                  }`}
                >
                  {item.enabled ? "已启用" : "启用"}
                </button>
              </li>
            );
          })}
        </ul>
        {preauthQuery.data?.items.some((item) => item.enabled) ? (
          <div className="mt-3 flex flex-wrap gap-2">
            {preauthQuery.data.items
              .filter((item) => item.enabled && item.actionType !== "b2_tagging")
              .map((item) => (
                <button
                  key={item.actionType}
                  type="button"
                  disabled={pending}
                  onClick={() => {
                    setMessage(null);
                    runMutation.mutate(item.actionType);
                  }}
                  className={smallButtonClass}
                >
                  立即执行 {actionLabels[item.actionType]?.label ?? item.actionType}
                </button>
              ))}
          </div>
        ) : null}
      </div>

      <div className="mt-4">
        <h3 className="text-sm font-medium text-slate-800">变更集</h3>
        {changeSetsQuery.data && changeSetsQuery.data.items.length === 0 ? (
          <EmptyState title="还没有变更集" description="点击「生成排期建议」创建第一份待确认变更。" />
        ) : null}
        <ul className="mt-2 space-y-2">
          {changeSetsQuery.data?.items.map((row) => (
            <ChangeSetItem
              key={row.id}
              projectId={projectId}
              row={row}
              pending={pending}
              onError={handleError}
              onSuccess={async (text) => {
                setError(null);
                setMessage(text);
                await invalidate();
              }}
            />
          ))}
        </ul>
      </div>
    </section>
  );
}

function ChangeSetItem({
  projectId,
  row,
  pending,
  onSuccess,
  onError,
}: {
  projectId: string;
  row: ChangeSetRow;
  pending: boolean;
  onSuccess: (message: string) => Promise<void>;
  onError: (error: unknown) => void;
}) {
  const mutation = useMutation({
    mutationFn: async (action: "apply" | "reject" | "undo") => {
      if (action === "apply") return applyChangeSet(projectId, row.id);
      if (action === "reject") return rejectChangeSet(projectId, row.id);
      return undoChangeSet(projectId, row.id);
    },
    onSuccess: async (_, action) => {
      await onSuccess(
        action === "apply" ? "变更集已应用。" : action === "reject" ? "变更集已拒绝。" : "变更集已撤回。",
      );
    },
    onError,
  });
  return (
    <li className="rounded-xl border border-slate-200 p-3 text-sm">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="font-medium text-slate-800">
          {row.changeType}{" "}
          <span className="ml-1 rounded-full bg-slate-100 px-2 py-0.5 text-xs font-normal text-slate-600">
            {statusLabels[row.status] ?? row.status} · 风险 {row.riskLevel}
          </span>
        </p>
        <div className="flex gap-2">
          {row.status === "pending" ? (
            <>
              <button
                type="button"
                disabled={pending || mutation.isPending}
                onClick={() => mutation.mutate("apply")}
                className={smallButtonClass}
              >
                应用
              </button>
              <button
                type="button"
                disabled={pending || mutation.isPending}
                onClick={() => mutation.mutate("reject")}
                className={smallButtonClass}
              >
                拒绝
              </button>
            </>
          ) : null}
          {row.status === "applied" ? (
            <button
              type="button"
              disabled={pending || mutation.isPending}
              onClick={() => mutation.mutate("undo")}
              className={smallButtonClass}
            >
              撤回
            </button>
          ) : null}
        </div>
      </div>
      <pre className="mt-2 max-h-40 overflow-auto whitespace-pre-wrap break-words rounded-lg bg-slate-50 p-2 text-xs text-slate-600">
        {JSON.stringify(row.payload, null, 2)}
      </pre>
      {row.error ? <p className="mt-2 text-xs text-rose-700">{row.error}</p> : null}
    </li>
  );
}
