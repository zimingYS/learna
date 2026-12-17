import { useQuery } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import { fetchHealth } from "../../shared/api/client";
import { ApiError } from "../../shared/api/errors";

const primaryActionClass =
  "inline-flex items-center justify-center rounded-xl bg-emerald-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition-colors hover:bg-emerald-500 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2";

function describeHealthError(error: unknown): string {
  if (error instanceof ApiError) {
    return `${error.message}（HTTP ${error.status}）`;
  }

  if (error instanceof Error) {
    return error.message;
  }

  return "无法连接 API。";
}

export function TodayPage() {
  const { user, currentLearningDate } = useAuth();
  const health = useQuery({
    queryKey: ["system", "health"],
    queryFn: ({ signal }) => fetchHealth(signal),
    refetchInterval: 30_000,
  });

  const healthIndicator = health.isPending
    ? { dotClass: "bg-amber-400", label: "检查中" }
    : health.isError
      ? { dotClass: "bg-rose-500", label: "API 未连接" }
      : { dotClass: "bg-emerald-500", label: "API 正常" };

  return (
    <div className="space-y-6">
      <header className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
        <div>
          <p className="text-xs font-semibold uppercase tracking-[0.2em] text-emerald-700">
            Learna V0.1 · P1
          </p>
          <h1 className="mt-2 text-3xl font-semibold tracking-tight text-slate-950">
            今日
          </h1>
          <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-600">
            {user
              ? `${user.displayName}，欢迎回来。当前学习日：${currentLearningDate ?? "—"}（${user.timezone}）。`
              : "先确认账号状态与前后端连接，再按阶段接入学习闭环。"}
          </p>
        </div>
        <Link to="/records/new" className={primaryActionClass}>
          记一笔
        </Link>
      </header>

      <section className="grid gap-4 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
        <article className="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div>
              <p className="text-xs font-medium uppercase tracking-[0.16em] text-slate-500">
                运行状态
              </p>
              <h2 className="mt-1 text-lg font-semibold text-slate-950">
                前后端连接
              </h2>
            </div>
            <span
              className="inline-flex items-center gap-2 text-sm text-slate-600"
              aria-live="polite"
            >
              <span
                className={`h-2.5 w-2.5 rounded-full ${healthIndicator.dotClass}`}
              />
              {healthIndicator.label}
            </span>
          </div>

          <p className="mt-4 max-w-2xl text-sm leading-6 text-slate-600">
            {health.isError
              ? describeHealthError(health.error)
              : "健康检查请求 GET /healthz。账号认证与基础数据加载已接通，学习闭环业务将在后续阶段接入。"}
          </p>

          {health.isError ? (
            <button
              type="button"
              onClick={() => void health.refetch()}
              className="mt-4 rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 transition-colors hover:bg-slate-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2"
            >
              重新检查
            </button>
          ) : null}
        </article>

        <div className="rounded-2xl border border-slate-800 bg-slate-900 p-6 text-white shadow-sm">
          <p className="text-xs font-medium uppercase tracking-[0.16em] text-slate-400">
            阶段进展
          </p>
          <h2 className="mt-1 text-lg font-semibold">P1 认证</h2>
          <p className="mt-3 text-sm leading-6 text-slate-300">
            登录、注册、会话恢复、CSRF 防护与路由守卫已接通；项目与计划、记录与档案、统计、知识库和
            AI 对话会依次接入。
          </p>
        </div>
      </section>
    </div>
  );
}
