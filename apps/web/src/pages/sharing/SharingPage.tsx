import { useEffect, useMemo, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { useAuth } from "../../features/auth/AuthProvider";
import { listProjects } from "../../features/projects/api";
import { getArchive } from "../../features/records/api";
import {
  copySharedEntry,
  createExport,
  createShare,
  createShareAnnotation,
  deleteExport,
  deleteShareAnnotation,
  downloadExport,
  listExports,
  listSharedEntries,
  listShares,
  revokeShare,
  type SharedEntryView,
} from "../../features/sharing/api";
import { formatDateTime, formatMinutes } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { LibraryTabs } from "../../features/kb/LibraryTabs";
import { PageHeader } from "../../shared/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  badgeClass,
  cardClass,
  inputClass,
  primaryButtonClass,
  selectClass,
  smallButtonClass,
  smallDangerButtonClass,
  textareaClass,
} from "../../shared/ui/styles";

type Tab = "shares" | "incoming" | "exports";

function todayDate(): string {
  return new Date().toISOString().slice(0, 10);
}

export function SharingPage() {
  const { user } = useAuth();
  const timeZone = user?.timezone ?? "UTC";
  const queryClient = useQueryClient();

  const [tab, setTab] = useState<Tab>("shares");
  const [projectId, setProjectId] = useState("");
  const [targetProjectId, setTargetProjectId] = useState("");
  const [sourceDate, setSourceDate] = useState(todayDate());
  const [selectedEntryIds, setSelectedEntryIds] = useState<string[]>([]);
  const [aiRead, setAiRead] = useState(false);
  const [copyDate, setCopyDate] = useState(todayDate());
  const [exportFrom, setExportFrom] = useState("");
  const [exportTo, setExportTo] = useState("");
  const [includeP0, setIncludeP0] = useState(false);
  const [shareError, setShareError] = useState<string | null>(null);

  const projectsQuery = useQuery({
    queryKey: ["projects", "all"],
    queryFn: () => listProjects(),
  });
  const projects = projectsQuery.data ?? [];

  useEffect(() => {
    if (!projectId && projects.length > 0) {
      setProjectId(projects[0].id);
    }
  }, [projectId, projects]);

  const projectName = (id: string) => projects.find((project) => project.id === id)?.name ?? id;

  const sharesQuery = useQuery({
    queryKey: ["shares", projectId],
    queryFn: () => listShares(projectId),
    enabled: Boolean(projectId),
  });
  const sharedEntriesQuery = useQuery({
    queryKey: ["shared-entries", projectId],
    queryFn: () => listSharedEntries(projectId),
    enabled: Boolean(projectId),
  });
  const exportsQuery = useQuery({
    queryKey: ["exports"],
    queryFn: listExports,
  });
  const archiveQuery = useQuery({
    queryKey: ["archive", sourceDate],
    queryFn: () => getArchive(sourceDate),
    enabled: tab === "shares" && Boolean(projectId) && Boolean(sourceDate),
  });

  const sourceEntries = useMemo(() => {
    const archive = archiveQuery.data;
    if (!archive) return [];
    const section = archive.sections.find((item) => item.project.id === projectId);
    return section?.entries.filter((entry) => !entry.aiExcluded) ?? [];
  }, [archiveQuery.data, projectId]);

  const invalidate = () => {
    void queryClient.invalidateQueries({ queryKey: ["shares", projectId] });
    void queryClient.invalidateQueries({ queryKey: ["shared-entries", projectId] });
    void queryClient.invalidateQueries({ queryKey: ["exports"] });
  };

  const createShareMutation = useMutation({
    mutationFn: () =>
      createShare({
        sourceProjectId: projectId,
        targetProjectId,
        entryIds: selectedEntryIds,
        aiRead,
      }),
    onSuccess: () => {
      setSelectedEntryIds([]);
      setShareError(null);
      invalidate();
    },
    onError: (error) => setShareError(errorMessage(error)),
  });

  const revokeMutation = useMutation({
    mutationFn: (shareId: string) => revokeShare(shareId),
    onSuccess: invalidate,
  });

  const copyMutation = useMutation({
    mutationFn: (item: SharedEntryView) => copySharedEntry(projectId, item.entryId, copyDate),
    onSuccess: invalidate,
  });

  const createExportMutation = useMutation({
    mutationFn: () =>
      createExport({
        projectId,
        from: exportFrom || undefined,
        to: exportTo || undefined,
        includeP0,
      }),
    onSuccess: () => {
      setExportFrom("");
      setExportTo("");
      setIncludeP0(false);
      invalidate();
    },
  });

  const deleteExportMutation = useMutation({
    mutationFn: (exportId: string) => deleteExport(exportId),
    onSuccess: invalidate,
  });

  function toggleEntry(entryId: string) {
    setSelectedEntryIds((current) =>
      current.includes(entryId)
        ? current.filter((id) => id !== entryId)
        : [...current, entryId],
    );
  }

  const shares = sharesQuery.data ?? [];
  const sharedEntries = sharedEntriesQuery.data;
  const exports = exportsQuery.data ?? [];

  return (
    <div className="space-y-6">
      <PageHeader
        title="共享与导出"
        description="把学习记录条目显式共享给同账户的其他项目，或导出 ZIP 留存。共享是引用而非复制；被共享条目不可为 P0，来源变为 P0 时自动不可用。"
      />
      <LibraryTabs />

      <div className={`${cardClass} flex flex-wrap items-end gap-3`}>
        <label className="block text-sm font-medium text-slate-700">
          当前项目
          <select
            className={`${selectClass} mt-1 min-w-56`}
            value={projectId}
            onChange={(event) => {
              setProjectId(event.target.value);
              setTargetProjectId("");
              setSelectedEntryIds([]);
              setShareError(null);
            }}
          >
            {projects.length === 0 ? <option value="">暂无项目</option> : null}
            {projects.map((project) => (
              <option key={project.id} value={project.id}>
                {project.name}
              </option>
            ))}
          </select>
        </label>
        <p className="text-xs leading-5 text-slate-500">
          下拉列表中的“当前项目”用于查看发给/收到的共享、复制条目及导出。共享来源与目标都在同账户内。
        </p>
      </div>

      {!projectId ? (
        <EmptyState title="请先创建项目" description="共享与导出需要一个当前项目作为上下文。" />
      ) : (
        <>
          <div className="flex gap-1 rounded-xl border border-slate-200 bg-white p-1 shadow-sm">
            {(
              [
                ["shares", "我管理的共享"],
                ["incoming", "收到的共享"],
                ["exports", "导出"],
              ] as [Tab, string][]
            ).map(([key, label]) => (
              <button
                key={key}
                type="button"
                onClick={() => setTab(key)}
                className={`flex-1 rounded-lg px-3 py-2 text-sm font-medium transition-colors ${
                  tab === key ? "bg-slate-900 text-white" : "text-slate-600 hover:bg-slate-100"
                }`}
              >
                {label}
              </button>
            ))}
          </div>

          {tab === "shares" ? (
            <>
              <section className={`${cardClass} space-y-4`}>
                <header>
                  <h2 className="text-base font-semibold text-slate-950">新建共享</h2>
                  <p className="mt-1 text-xs text-slate-500">
                    只能共享非 AI 排除（aiExcluded=false）的记录条目。选择来源日期后勾选条目。
                  </p>
                </header>
                <div className="grid gap-3 md:grid-cols-3">
                  <label className="block text-sm font-medium text-slate-700">
                    共享给项目
                    <select
                      className={`${selectClass} mt-1`}
                      value={targetProjectId}
                      onChange={(event) => setTargetProjectId(event.target.value)}
                    >
                      <option value="">选择目标项目</option>
                      {projects
                        .filter((project) => project.id !== projectId)
                        .map((project) => (
                          <option key={project.id} value={project.id}>
                            {project.name}
                          </option>
                        ))}
                    </select>
                  </label>
                  <label className="block text-sm font-medium text-slate-700">
                    条目日期
                    <input
                      type="date"
                      className={`${inputClass} mt-1`}
                      value={sourceDate}
                      onChange={(event) => setSourceDate(event.target.value)}
                    />
                  </label>
                  <label className="flex items-center gap-2 pt-6 text-sm text-slate-700">
                    <input
                      type="checkbox"
                      className="h-4 w-4 rounded border-slate-300 text-emerald-600"
                      checked={aiRead}
                      onChange={(event) => setAiRead(event.target.checked)}
                    />
                    目标项目 AI 可读共享条目
                  </label>
                </div>
                {archiveQuery.isPending ? (
                  <LoadingState label="正在加载当日记录…" />
                ) : archiveQuery.isError ? (
                  <ErrorState
                    message={errorMessage(archiveQuery.error)}
                    onRetry={() => void archiveQuery.refetch()}
                  />
                ) : sourceEntries.length === 0 ? (
                  <p className="text-sm text-slate-600">该日期下当前项目没有可共享的条目。</p>
                ) : (
                  <ul className="space-y-2">
                    {sourceEntries.map((entry) => (
                      <li key={entry.id}>
                        <label className="flex items-start gap-3 rounded-xl border border-slate-200 px-3 py-2">
                          <input
                            type="checkbox"
                            className="mt-1 h-4 w-4 rounded border-slate-300 text-emerald-600"
                            checked={selectedEntryIds.includes(entry.id)}
                            onChange={() => toggleEntry(entry.id)}
                          />
                          <span className="min-w-0">
                            <span className="block text-sm text-slate-800">{entry.content}</span>
                            <span className="text-xs text-slate-500">
                              {entry.minutes} 分钟 · {entry.aiExcluded ? "AI 排除" : "可共享/AI"}
                            </span>
                          </span>
                        </label>
                      </li>
                    ))}
                  </ul>
                )}
                {shareError ? <p role="alert" className="text-sm text-rose-700">{shareError}</p> : null}
                <button
                  type="button"
                  className={primaryButtonClass}
                  disabled={
                    !targetProjectId ||
                    selectedEntryIds.length === 0 ||
                    createShareMutation.isPending
                  }
                  onClick={() => createShareMutation.mutate()}
                >
                  {createShareMutation.isPending ? "共享中…" : "创建共享"}
                </button>
              </section>

              <section className={`${cardClass} space-y-3`}>
                <header className="flex flex-wrap items-center justify-between gap-2">
                  <div>
                    <h2 className="text-base font-semibold text-slate-950">共享列表</h2>
                    <p className="mt-1 text-xs text-slate-500">包含当前项目作为来源或目标的共享。</p>
                  </div>
                  <button
                    type="button"
                    className={smallButtonClass}
                    onClick={() => void sharesQuery.refetch()}
                  >
                    刷新
                  </button>
                </header>
                {sharesQuery.isPending ? (
                  <LoadingState label="正在加载共享…" />
                ) : sharesQuery.isError ? (
                  <ErrorState
                    message={errorMessage(sharesQuery.error)}
                    onRetry={() => void sharesQuery.refetch()}
                  />
                ) : shares.length === 0 ? (
                  <p className="text-sm text-slate-600">还没有共享。</p>
                ) : (
                  <ul className="divide-y divide-slate-100">
                    {shares.map((share) => (
                      <li key={share.id} className="flex flex-wrap items-start justify-between gap-3 py-3">
                        <div className="min-w-0">
                          <p className="text-sm text-slate-900">
                            <span className="font-medium">{share.sourceProjectName}</span> →{" "}
                            <span className="font-medium">{share.targetProjectName}</span>
                          </p>
                          <p className="mt-1 text-xs text-slate-500">
                            {share.entryIds.length} 条 · {share.aiRead ? "AI 可读" : "AI 不读"} · 创建于{" "}
                            {formatDateTime(share.createdAt, timeZone)}
                            {share.revokedAt
                              ? ` · 已撤回 ${formatDateTime(share.revokedAt, timeZone)}`
                              : ""}
                          </p>
                        </div>
                        {!share.revokedAt ? (
                          <button
                            type="button"
                            className={smallDangerButtonClass}
                            disabled={revokeMutation.isPending}
                            onClick={() => revokeMutation.mutate(share.id)}
                          >
                            撤回
                          </button>
                        ) : (
                          <span className={`${badgeClass} bg-slate-100 text-slate-600`}>已撤回</span>
                        )}
                      </li>
                    ))}
                  </ul>
                )}
              </section>
            </>
          ) : null}

          {tab === "incoming" ? (
            <section className={`${cardClass} space-y-4`}>
              <header className="flex flex-wrap items-end justify-between gap-2">
                <div>
                  <h2 className="text-base font-semibold text-slate-950">收到的共享条目</h2>
                  <p className="mt-1 text-xs text-slate-500">
                    复制到当前项目会新建学习记录并保留来源标记；批注与原文只读查看。
                  </p>
                </div>
                <label className="block text-sm font-medium text-slate-700">
                  复制到日期
                  <input
                    type="date"
                    className={`${inputClass} mt-1`}
                    value={copyDate}
                    onChange={(event) => setCopyDate(event.target.value)}
                  />
                </label>
              </header>
              {sharedEntriesQuery.isPending ? (
                <LoadingState label="正在加载共享条目…" />
              ) : sharedEntriesQuery.isError ? (
                <ErrorState
                  message={errorMessage(sharedEntriesQuery.error)}
                  onRetry={() => void sharedEntriesQuery.refetch()}
                />
              ) : (
                <>
                  {copyMutation.error ? (
                    <p role="alert" className="text-sm text-rose-700">
                      {errorMessage(copyMutation.error)}
                    </p>
                  ) : null}
                  {(sharedEntries?.items ?? []).length === 0 ? (
                    <EmptyState title="暂无收到的共享" description="当其他项目共享条目给当前项目时，会出现在这里。" />
                  ) : (
                    <ul className="space-y-3">
                      {(sharedEntries?.items ?? []).map((item) => (
                        <li key={`${item.shareId}-${item.entryId}`} className="rounded-xl border border-slate-200 p-3">
                          <div className="flex flex-wrap items-start justify-between gap-2">
                            <div>
                              <p className="text-sm text-slate-900">{item.content}</p>
                              <p className="mt-1 text-xs text-slate-500">
                                来自 {item.sourceProjectName} · {formatMinutes(item.minutes)} ·{" "}
                                {formatDateTime(item.occurredAt, timeZone)} · {item.aiRead ? "AI 可读" : "AI 不读"}
                              </p>
                            </div>
                            <button
                              type="button"
                              className={smallButtonClass}
                              disabled={copyMutation.isPending}
                              onClick={() => copyMutation.mutate(item)}
                            >
                              复制到当前项目
                            </button>
                          </div>
                          <SharedAnnotations shareId={item.shareId} entryId={item.entryId} annotations={item.annotations} />
                        </li>
                      ))}
                    </ul>
                  )}
                  {(sharedEntries?.unavailable ?? []).length > 0 ? (
                    <div className="space-y-2 rounded-xl border border-amber-200 bg-amber-50 p-3">
                      <p className="text-xs font-medium text-amber-900">
                        以下共享条目已不可用（已撤回、删除或来源变为 P0）
                      </p>
                      {(sharedEntries?.unavailable ?? []).map((item) => (
                        <p key={item.entryId} className="text-xs text-amber-800">
                          {item.sourceProjectName ?? "来源项目"} · {item.entryId}
                          {item.annotations.length > 0 ? ` · 保留 ${item.annotations.length} 条批注` : ""}
                        </p>
                      ))}
                    </div>
                  ) : null}
                </>
              )}
            </section>
          ) : null}

          {tab === "exports" ? (
            <section className={`${cardClass} space-y-4`}>
              <header>
                <h2 className="text-base font-semibold text-slate-950">导出</h2>
                <p className="mt-1 text-xs text-slate-500">
                  按项目与日期范围导出 ZIP；导出任务 24 小时后过期，P0 默认不包含，需显式勾选。
                </p>
              </header>
              <div className="grid gap-3 sm:grid-cols-4 sm:items-end">
                <label className="block text-sm font-medium text-slate-700">
                  开始日期
                  <input
                    type="date"
                    className={`${inputClass} mt-1`}
                    value={exportFrom}
                    onChange={(event) => setExportFrom(event.target.value)}
                  />
                </label>
                <label className="block text-sm font-medium text-slate-700">
                  结束日期
                  <input
                    type="date"
                    className={`${inputClass} mt-1`}
                    value={exportTo}
                    onChange={(event) => setExportTo(event.target.value)}
                  />
                </label>
                <label className="flex items-center gap-2 pt-6 text-sm text-slate-700">
                  <input
                    type="checkbox"
                    className="h-4 w-4 rounded border-slate-300 text-emerald-600"
                    checked={includeP0}
                    onChange={(event) => setIncludeP0(event.target.checked)}
                  />
                  包含 P0
                </label>
                <button
                  type="button"
                  className={primaryButtonClass}
                  disabled={createExportMutation.isPending}
                  onClick={() => createExportMutation.mutate()}
                >
                  {createExportMutation.isPending ? "创建中…" : "创建导出"}
                </button>
              </div>
              {createExportMutation.error ? (
                <p role="alert" className="text-sm text-rose-700">
                  {errorMessage(createExportMutation.error)}
                </p>
              ) : null}
              {exportsQuery.isPending ? (
                <LoadingState label="正在加载导出任务…" />
              ) : exportsQuery.isError ? (
                <ErrorState
                  message={errorMessage(exportsQuery.error)}
                  onRetry={() => void exportsQuery.refetch()}
                />
              ) : exports.length === 0 ? (
                <EmptyState title="还没有导出任务" description="创建导出后会生成可下载的 ZIP 文件。" />
              ) : (
                <ul className="divide-y divide-slate-100">
                  {exports.map((job) => (
                    <li key={job.id} className="flex flex-wrap items-center justify-between gap-3 py-3">
                      <div>
                        <p className="text-sm font-medium text-slate-900">{job.fileName}</p>
                        <p className="mt-0.5 text-xs text-slate-500">
                          {job.projectId ? projectName(job.projectId) : "全部项目"} ·{" "}
                          {(job.sizeBytes / 1024).toFixed(1)} KB · 创建于{" "}
                          {formatDateTime(job.createdAt, timeZone)} · 过期于{" "}
                          {formatDateTime(job.expiresAt, timeZone)}
                        </p>
                      </div>
                      <div className="flex items-center gap-1.5">
                        <button
                          type="button"
                          className={smallButtonClass}
                          onClick={() => void downloadExport(job)}
                        >
                          下载 ZIP
                        </button>
                        <button
                          type="button"
                          className={smallDangerButtonClass}
                          disabled={deleteExportMutation.isPending}
                          onClick={() => deleteExportMutation.mutate(job.id)}
                        >
                          删除
                        </button>
                      </div>
                    </li>
                  ))}
                </ul>
              )}
            </section>
          ) : null}
        </>
      )}
    </div>
  );
}

function SharedAnnotations({
  shareId,
  entryId,
  annotations,
}: {
  shareId: string;
  entryId: string;
  annotations: SharedEntryView["annotations"];
}) {
  const { user } = useAuth();
  const timeZone = user?.timezone ?? "UTC";
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState("");

  const createMutation = useMutation({
    mutationFn: () => createShareAnnotation(shareId, entryId, draft.trim()),
    onSuccess: () => {
      setDraft("");
      void queryClient.invalidateQueries({ queryKey: ["shared-entries"] });
    },
  });
  const deleteMutation = useMutation({
    mutationFn: (annotationId: string) => deleteShareAnnotation(annotationId),
    onSuccess: () => void queryClient.invalidateQueries({ queryKey: ["shared-entries"] }),
  });

  return (
    <div className="mt-3 space-y-2 border-t border-slate-100 pt-2">
      {annotations.length > 0 ? (
        <ul className="space-y-1">
          {annotations.map((annotation) => (
            <li key={annotation.id} className="flex items-start justify-between gap-2 text-xs text-slate-600">
              <span>
                {annotation.body}
                <span className="ml-2 text-slate-400">
                  {formatDateTime(annotation.updatedAt, timeZone)}
                </span>
              </span>
              <button
                type="button"
                className="text-rose-600 hover:underline"
                disabled={deleteMutation.isPending}
                onClick={() => deleteMutation.mutate(annotation.id)}
              >
                删除
              </button>
            </li>
          ))}
        </ul>
      ) : null}
      <div className="flex flex-wrap items-start gap-2">
        <textarea
          className={`${textareaClass} min-h-10 flex-1 py-1.5 text-xs`}
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          maxLength={1000}
          placeholder="给这条共享记录添加批注…"
          aria-label="共享条目批注"
        />
        <button
          type="button"
          className={smallButtonClass}
          disabled={!draft.trim() || createMutation.isPending}
          onClick={() => createMutation.mutate()}
        >
          添加批注
        </button>
      </div>
      {createMutation.error ? (
        <p role="alert" className="text-xs text-rose-700">
          {errorMessage(createMutation.error)}
        </p>
      ) : null}
    </div>
  );
}
