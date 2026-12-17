import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, ErrorState, LoadingState } from "../../shared/ui/states";

import {
  getAccountAiSettings,
  updateAccountAiSettings,
  type AccountAiSettings,
} from "./api";

export function AccountPrivacySection() {
  const queryClient = useQueryClient();
  const [success, setSuccess] = useState<string | null>(null);
  const settingsQuery = useQuery({
    queryKey: ["accountAiSettings"],
    queryFn: getAccountAiSettings,
  });
  const mutation = useMutation({
    mutationFn: (input: Partial<AccountAiSettings>) => updateAccountAiSettings(input),
    onSuccess: async () => {
      setSuccess("AI 开关已保存。");
      await queryClient.invalidateQueries({ queryKey: ["accountAiSettings"] });
    },
  });

  return (
    <section className="max-w-2xl rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
      <h2 className="text-base font-semibold text-slate-950">AI 与隐私</h2>
      <p className="mt-1 text-sm leading-6 text-slate-600">
        控制账户是否允许 AI 处理数据。项目级隐私（P0/P1/P2）在项目详情页单独设置；
        外部 AI 服务还需要在服务器配置提供方并显式授权。
      </p>
      {settingsQuery.isPending ? <LoadingState /> : null}
      {settingsQuery.isError ? (
        <ErrorState message={errorMessage(settingsQuery.error)} onRetry={() => void settingsQuery.refetch()} />
      ) : null}
      {mutation.isError ? <Alert>{errorMessage(mutation.error)}</Alert> : null}
      {success ? <Alert tone="success">{success}</Alert> : null}
      {settingsQuery.data ? (
        <div className="mt-4 space-y-3">
          <label className="flex items-start gap-3 rounded-xl border border-slate-200 p-3 text-sm">
            <input
              type="checkbox"
              checked={settingsQuery.data.allowInternalAi}
              disabled={mutation.isPending}
              onChange={(event) => {
                setSuccess(null);
                mutation.mutate({ allowInternalAi: event.target.checked });
              }}
              className="mt-0.5 h-4 w-4 rounded border-slate-300 text-emerald-600"
            />
            <span>
              <span className="block font-medium text-slate-800">允许内部 AI 处理</span>
              <span className="block text-xs leading-5 text-slate-500">
                仅使用内部/模拟服务；关闭后本地 AI 对话与解析不可用。
              </span>
            </span>
          </label>
          <label className="flex items-start gap-3 rounded-xl border border-slate-200 p-3 text-sm">
            <input
              type="checkbox"
              checked={settingsQuery.data.allowExternalAi}
              disabled={mutation.isPending}
              onChange={(event) => {
                setSuccess(null);
                mutation.mutate({ allowExternalAi: event.target.checked });
              }}
              className="mt-0.5 h-4 w-4 rounded border-slate-300 text-emerald-600"
            />
            <span>
              <span className="block font-medium text-slate-800">允许外部 AI 服务</span>
              <span className="block text-xs leading-5 text-slate-500">
                开启后仍受项目隐私等级和授权约束。关闭后不会把任何项目数据发送给外部模型。
              </span>
            </span>
          </label>
        </div>
      ) : null}
    </section>
  );
}
