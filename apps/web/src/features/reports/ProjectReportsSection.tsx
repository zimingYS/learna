import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { smallButtonClass } from "../../shared/ui/styles";

import {
  generateReport,
  getReportSettings,
  listReports,
  updateReportSettings,
  type ReportType,
} from "./api";

const reportLabels: Record<ReportType, string> = {
  weekly: "周报",
  monthly: "月报",
  stage: "阶段回顾",
  project: "项目回顾",
};

export function ProjectReportsSection({ projectId }: { projectId: string }) {
  const queryClient = useQueryClient();
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const reportsQuery = useQuery({
    queryKey: ["projectReports", projectId],
    queryFn: () => listReports(projectId),
  });
  const settingsQuery = useQuery({
    queryKey: ["reportSettings", projectId],
    queryFn: () => getReportSettings(projectId),
  });
  useEffect(() => {
    if (!selectedId && reportsQuery.data?.items.length) {
      setSelectedId(reportsQuery.data.items[0].id);
    }
  }, [reportsQuery.data, selectedId]);
  const generateMutation = useMutation({
    mutationFn: (reportType: ReportType) => generateReport(projectId, reportType),
    onSuccess: async (report) => {
      setSuccess("报告已生成。");
      setSelectedId(report.id);
      await queryClient.invalidateQueries({ queryKey: ["projectReports", projectId] });
    },
  });
  const settingsMutation = useMutation({
    mutationFn: (enabled: boolean) => updateReportSettings(projectId, enabled),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["reportSettings", projectId] });
    },
  });
  const selected = reportsQuery.data?.items.find((report) => report.id === selectedId) ?? null;

  return (
    <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
      <h2 className="text-base font-semibold text-slate-950">回顾与分析报告</h2>
      <p className="mt-1 text-sm leading-6 text-slate-600">
        报告基于学习记录、计划与目标进度生成，每次生成对应一个时间周期；重复生成同一周期会复用同一份报告。
      </p>
      {success ? <Alert tone="success">{success}</Alert> : null}
      {generateMutation.isError ? <Alert>{errorMessage(generateMutation.error)}</Alert> : null}
      {settingsMutation.isError ? <Alert>{errorMessage(settingsMutation.error)}</Alert> : null}
      {reportsQuery.isPending || settingsQuery.isPending ? <LoadingState /> : null}
      {reportsQuery.isError || settingsQuery.isError ? (
        <ErrorState
          message={errorMessage(reportsQuery.error ?? settingsQuery.error)}
          onRetry={() => {
            void reportsQuery.refetch();
            void settingsQuery.refetch();
          }}
        />
      ) : null}
      <div className="mt-4 flex flex-wrap items-center gap-2">
        {(["weekly", "monthly", "project"] as ReportType[]).map((type) => (
          <button
            key={type}
            type="button"
            disabled={generateMutation.isPending}
            onClick={() => {
              setSuccess(null);
              generateMutation.mutate(type);
            }}
            className={smallButtonClass}
          >
            生成{reportLabels[type]}
          </button>
        ))}
        {settingsQuery.data ? (
          <label className="ml-auto flex items-center gap-2 text-xs text-slate-600">
            <input
              type="checkbox"
              checked={settingsQuery.data.weeklyEnabled}
              disabled={settingsMutation.isPending}
              onChange={(event) => settingsMutation.mutate(event.target.checked)}
              className="h-4 w-4 rounded border-slate-300 text-emerald-600"
            />
            每周自动生成周报
          </label>
        ) : null}
      </div>
      {reportsQuery.data && reportsQuery.data.items.length === 0 ? (
        <EmptyState title="还没有报告" description="点击上方按钮，生成第一份学习回顾。" />
      ) : null}
      {reportsQuery.data && reportsQuery.data.items.length > 0 ? (
        <div className="mt-4 grid gap-4 lg:grid-cols-[220px_1fr]">
          <ul className="space-y-2">
            {reportsQuery.data.items.map((report) => (
              <li key={report.id}>
                <button
                  type="button"
                  onClick={() => setSelectedId(report.id)}
                  className={`w-full rounded-xl border p-3 text-left text-sm ${
                    report.id === selectedId
                      ? "border-emerald-400 bg-emerald-50 text-emerald-900"
                      : "border-slate-200 text-slate-700 hover:bg-slate-50"
                  }`}
                >
                  <span className="block font-medium">{report.title}</span>
                  <span className="mt-1 block text-xs text-slate-500">
                    {reportLabels[report.reportType]} · {report.periodStart} ~ {report.periodEnd}
                  </span>
                </button>
              </li>
            ))}
          </ul>
          {selected ? (
            <article className="max-h-[520px] overflow-auto rounded-xl border border-slate-200 bg-slate-50 p-4">
              <h3 className="text-sm font-semibold text-slate-900">{selected.title}</h3>
              <p className="mt-1 text-xs text-slate-500">
                周期 {selected.periodStart} ~ {selected.periodEnd} ·{" "}
                {selected.aiGenerated ? "AI 生成" : "规则分析（未调用 AI）"}
              </p>
              <div className="mt-3 whitespace-pre-wrap text-sm leading-7 text-slate-700">
                {selected.contentMd}
              </div>
            </article>
          ) : null}
        </div>
      ) : null}
    </section>
  );
}
