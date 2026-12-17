import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, ErrorState, LoadingState } from "../../shared/ui/states";
import { smallButtonClass } from "../../shared/ui/styles";

import {
  getProjectPrivacy,
  grantProjectPrivacy,
  revokeProjectPrivacy,
  updateProjectPrivacy,
  type PrivacyLevel,
} from "./api";

const levels: { value: PrivacyLevel; label: string; description: string }[] = [
  { value: "p2", label: "P2 开放", description: "允许 AI 读取项目内容；受账户开关约束。" },
  { value: "p1", label: "P1 受控", description: "需要为内部/外部 AI 分别显式授权后才能读取。" },
  { value: "p0", label: "P0 禁止", description: "项目内容不参与任何 AI 处理。" },
];

export function ProjectPrivacySection({ projectId }: { projectId: string }) {
  const queryClient = useQueryClient();
  const [error, setError] = useState<string | null>(null);
  const privacyQuery = useQuery({
    queryKey: ["projectPrivacy", projectId],
    queryFn: () => getProjectPrivacy(projectId),
    enabled: Boolean(projectId),
  });
  const updateMutation = useMutation({
    mutationFn: (level: PrivacyLevel) => updateProjectPrivacy(projectId, level),
    onSuccess: async () => {
      setError(null);
      await queryClient.invalidateQueries({ queryKey: ["projectPrivacy", projectId] });
    },
  });
  const grantMutation = useMutation({
    mutationFn: (purpose: "internal_ai" | "external_ai") =>
      grantProjectPrivacy(projectId, purpose),
    onSuccess: async () => {
      setError(null);
      await queryClient.invalidateQueries({ queryKey: ["projectPrivacy", projectId] });
    },
  });
  const revokeMutation = useMutation({
    mutationFn: (grantId: string) => revokeProjectPrivacy(projectId, grantId),
    onSuccess: async () => {
      setError(null);
      await queryClient.invalidateQueries({ queryKey: ["projectPrivacy", projectId] });
    },
  });

  const pending = updateMutation.isPending || grantMutation.isPending || revokeMutation.isPending;
  const activeGrants = privacyQuery.data?.grants.filter((grant) => !grant.revokedAt) ?? [];

  return (
    <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
      <h2 className="text-base font-semibold text-slate-950">AI 隐私</h2>
      <p className="mt-1 text-sm leading-6 text-slate-600">
        隐私等级决定该项目内容是否允许进入 AI 上下文。P1 下的授权按用途生效，可随时撤回。
      </p>
      {error ? <Alert>{error}</Alert> : null}
      {(updateMutation.error || grantMutation.error || revokeMutation.error) ? (
        <Alert>
          {errorMessage(updateMutation.error ?? grantMutation.error ?? revokeMutation.error)}
        </Alert>
      ) : null}
      {privacyQuery.isPending ? <LoadingState /> : null}
      {privacyQuery.isError ? (
        <ErrorState message={errorMessage(privacyQuery.error)} onRetry={() => void privacyQuery.refetch()} />
      ) : null}
      {privacyQuery.data ? (
        <div className="mt-4 space-y-4">
          <div className="flex flex-wrap gap-2">
            {levels.map((level) => (
              <button
                key={level.value}
                type="button"
                disabled={pending}
                onClick={() => {
                  setError(null);
                  updateMutation.mutate(level.value);
                }}
                title={level.description}
                className={`${smallButtonClass} ${
                  privacyQuery.data.level === level.value
                    ? "border-emerald-400 bg-emerald-50 text-emerald-800"
                    : ""
                }`}
              >
                {level.label}
              </button>
            ))}
          </div>
          <p className="text-xs leading-5 text-slate-500">
            {levels.find((level) => level.value === privacyQuery.data.level)?.description}
          </p>
          {privacyQuery.data.level === "p1" ? (
            <div className="rounded-xl border border-slate-200 p-3">
              <p className="text-sm font-medium text-slate-800">P1 显式授权</p>
              <div className="mt-2 flex flex-wrap gap-2">
                {activeGrants.some((grant) => grant.purpose === "internal_ai") ? (
                  <span className="rounded-full bg-emerald-50 px-3 py-1 text-xs text-emerald-700">
                    内部 AI 已授权
                  </span>
                ) : (
                  <button
                    type="button"
                    disabled={pending}
                    onClick={() => {
                      setError(null);
                      grantMutation.mutate("internal_ai");
                    }}
                    className={smallButtonClass}
                  >
                    授权内部 AI
                  </button>
                )}
                {activeGrants.some((grant) => grant.purpose === "external_ai") ? (
                  <span className="rounded-full bg-emerald-50 px-3 py-1 text-xs text-emerald-700">
                    外部 AI 已授权
                  </span>
                ) : (
                  <button
                    type="button"
                    disabled={pending}
                    onClick={() => {
                      setError(null);
                      grantMutation.mutate("external_ai");
                    }}
                    className={smallButtonClass}
                  >
                    授权外部 AI
                  </button>
                )}
              </div>
              {activeGrants.length > 0 ? (
                <ul className="mt-3 space-y-2">
                  {activeGrants.map((grant) => (
                    <li
                      key={grant.id}
                      className="flex items-center justify-between gap-2 text-xs text-slate-600"
                    >
                      <span>
                        {grant.purpose === "external_ai" ? "外部 AI" : "内部 AI"} · 字段范围 {grant.fieldScope}
                      </span>
                      <button
                        type="button"
                        disabled={pending}
                        onClick={() => {
                          setError(null);
                          revokeMutation.mutate(grant.id);
                        }}
                        className={smallButtonClass}
                      >
                        撤回
                      </button>
                    </li>
                  ))}
                </ul>
              ) : null}
            </div>
          ) : null}
          {privacyQuery.data.audit.length > 0 ? (
            <details className="text-xs text-slate-500">
              <summary className="cursor-pointer">最近隐私审计（{privacyQuery.data.audit.length}）</summary>
              <ul className="mt-2 space-y-1">
                {privacyQuery.data.audit.slice(0, 8).map((entry) => (
                  <li key={entry.id}>
                    {entry.action} · {entry.actor} · {new Date(entry.createdAt).toLocaleString()}
                  </li>
                ))}
              </ul>
            </details>
          ) : null}
        </div>
      ) : null}
    </section>
  );
}
