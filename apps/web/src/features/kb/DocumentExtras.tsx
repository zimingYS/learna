import { useState } from "react";
import { Link } from "react-router-dom";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { useAuth } from "../auth/AuthProvider";
import { formatDateTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { ConfirmDialog } from "../../shared/ui/Modal";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  badgeClass,
  cardClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
  smallDangerButtonClass,
  textareaClass,
} from "../../shared/ui/styles";
import {
  createAnnotation,
  deleteAnnotation,
  deleteDocument,
  listAnnotations,
  listDocumentReferences,
  listVersions,
  makeDocumentPublic,
  publishDocument,
  restoreVersion,
  type KbDocument,
} from "./api";

interface DocumentExtrasProps {
  document: KbDocument;
  contextProjectId?: string;
  onRefresh: () => void;
  onDeleted: () => void;
}

const labelClass = "block text-sm font-medium text-slate-700";

export function DocumentExtras({
  document,
  contextProjectId,
  onRefresh,
  onDeleted,
}: DocumentExtrasProps) {
  return (
    <div className="space-y-5">
      <VersionPanel document={document} onRefresh={onRefresh} />
      {document.scope === "public" ? (
        <ReferencesPanel document={document} onDeleted={onDeleted} />
      ) : null}
      {contextProjectId ? (
        <AnnotationPanel document={document} projectId={contextProjectId} />
      ) : null}
      {document.scope === "project" ? (
        <PublicSourcePanel document={document} onRefresh={onRefresh} />
      ) : null}
    </div>
  );
}

function VersionPanel({
  document,
  onRefresh,
}: {
  document: KbDocument;
  onRefresh: () => void;
}) {
  const { user } = useAuth();
  const timeZone = user?.timezone ?? "UTC";
  const queryClient = useQueryClient();
  const [changeNote, setChangeNote] = useState("");

  const versionsQuery = useQuery({
    queryKey: ["kb", "versions", document.id],
    queryFn: () => listVersions(document.id),
  });

  const refreshVersions = () => {
    void queryClient.invalidateQueries({ queryKey: ["kb", "versions", document.id] });
    onRefresh();
  };

  const publishMutation = useMutation({
    mutationFn: () =>
      publishDocument(document.id, {
        expectedVersion: document.currentVersion ?? undefined,
        changeNote: changeNote.trim() || undefined,
      }),
    onSuccess: () => {
      setChangeNote("");
      refreshVersions();
    },
  });

  const restoreMutation = useMutation({
    mutationFn: (version: number) =>
      restoreVersion(document.id, {
        version,
        expectedVersion: document.currentVersion ?? undefined,
      }),
    onSuccess: refreshVersions,
  });

  const versions = [...(versionsQuery.data ?? [])].sort((left, right) => right.version - left.version);

  return (
    <section className={`${cardClass} space-y-4`}>
      <header>
        <h2 className="text-base font-semibold text-slate-950">版本与发布</h2>
        <p className="mt-1 text-xs leading-5 text-slate-500">
          草稿可继续编辑；发布后生成不可变版本，搜索与 AI 只读取当前版本。恢复旧版本会生成一个新版本并覆盖草稿。
        </p>
      </header>

      {document.currentVersion === null ? (
        <Alert tone="info">这篇文档尚未发布版本，当前只有草稿内容。</Alert>
      ) : null}
      {publishMutation.error ? (
        <Alert tone="error">{errorMessage(publishMutation.error)}</Alert>
      ) : null}
      {restoreMutation.error ? (
        <Alert tone="error">{errorMessage(restoreMutation.error)}</Alert>
      ) : null}

      <div className="flex flex-col gap-2 sm:flex-row sm:items-end">
        <label className={`${labelClass} flex-1`}>
          发布说明（可选）
          <input
            className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm text-slate-950 outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-500/20"
            value={changeNote}
            onChange={(event) => setChangeNote(event.target.value)}
            maxLength={200}
            placeholder="例如：补充第三章例题"
          />
        </label>
        <button
          type="button"
          className={primaryButtonClass}
          disabled={publishMutation.isPending}
          onClick={() => publishMutation.mutate()}
        >
          {publishMutation.isPending ? "发布中…" : "发布当前草稿"}
        </button>
      </div>

      {versionsQuery.isPending ? (
        <LoadingState label="正在加载版本…" />
      ) : versionsQuery.isError ? (
        <ErrorState
          message={errorMessage(versionsQuery.error)}
          onRetry={() => void versionsQuery.refetch()}
        />
      ) : versions.length === 0 ? (
        <EmptyState
          title="还没有发布版本"
          description="先保存草稿，再点击“发布当前草稿”创建 v1。"
        />
      ) : (
        <ul className="divide-y divide-slate-100">
          {versions.map((version) => (
            <li key={version.id} className="flex flex-wrap items-start justify-between gap-3 py-3">
              <div className="min-w-0">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-medium text-slate-900">v{version.version}</span>
                  {version.isCurrent ? (
                    <span className={`${badgeClass} bg-emerald-50 text-emerald-700`}>当前版本</span>
                  ) : null}
                  {version.attachmentId ? (
                    <span className={`${badgeClass} bg-sky-50 text-sky-700`}>含附件</span>
                  ) : null}
                </div>
                <p className="mt-1 text-xs text-slate-500">
                  {formatDateTime(version.createdAt, timeZone)}
                  {version.changeNote ? ` · ${version.changeNote}` : ""}
                </p>
              </div>
              {!version.isCurrent ? (
                <button
                  type="button"
                  className={smallButtonClass}
                  disabled={restoreMutation.isPending}
                  onClick={() => restoreMutation.mutate(version.version)}
                >
                  恢复此版本
                </button>
              ) : null}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function ReferencesPanel({
  document,
  onDeleted,
}: {
  document: KbDocument;
  onDeleted: () => void;
}) {
  const [confirming, setConfirming] = useState(false);
  const referencesQuery = useQuery({
    queryKey: ["kb", "references", document.id],
    queryFn: () => listDocumentReferences(document.id),
  });

  const forceDeleteMutation = useMutation({
    mutationFn: () => deleteDocument(document.id, true),
    onSuccess: () => {
      setConfirming(false);
      onDeleted();
    },
  });

  const references = referencesQuery.data ?? [];

  return (
    <section className={`${cardClass} space-y-3`}>
      <header>
        <h2 className="text-base font-semibold text-slate-950">被项目引用</h2>
        <p className="mt-1 text-xs leading-5 text-slate-500">
          公共文档被引用时，删除前需要显式确认；删除后这些项目将无法再读取它，但原有的批注会保留历史。
        </p>
      </header>
      {referencesQuery.isPending ? (
        <LoadingState label="正在加载引用…" />
      ) : referencesQuery.isError ? (
        <ErrorState
          message={errorMessage(referencesQuery.error)}
          onRetry={() => void referencesQuery.refetch()}
        />
      ) : references.length === 0 ? (
        <p className="text-sm text-slate-600">目前没有项目引用这篇公共文档。</p>
      ) : (
        <div className="space-y-3">
          <ul className="flex flex-wrap gap-2">
            {references.map((reference) => (
              <li key={reference.projectId}>
                <Link
                  to={`/projects/${reference.projectId}/kb`}
                  className={`${badgeClass} bg-amber-50 text-amber-800 hover:bg-amber-100`}
                >
                  {reference.name}
                </Link>
              </li>
            ))}
          </ul>
          {forceDeleteMutation.error ? (
            <Alert tone="error">{errorMessage(forceDeleteMutation.error)}</Alert>
          ) : null}
          <button
            type="button"
            className={smallDangerButtonClass}
            onClick={() => setConfirming(true)}
          >
            仍要删除并解除引用…
          </button>
        </div>
      )}
      <ConfirmDialog
        open={confirming}
        title="删除仍被引用的公共文档"
        message={`这篇文档仍被 ${references.length} 个项目引用。确认后会将它移入回收站，并从引用项目中移除；项目内已有批注会保留但显示为不可用。`}
        confirmLabel="移入回收站"
        pending={forceDeleteMutation.isPending}
        error={forceDeleteMutation.error ? errorMessage(forceDeleteMutation.error) : null}
        onCancel={() => setConfirming(false)}
        onConfirm={() => forceDeleteMutation.mutate()}
      />
    </section>
  );
}

function AnnotationPanel({
  document,
  projectId,
}: {
  document: KbDocument;
  projectId: string;
}) {
  const { user } = useAuth();
  const timeZone = user?.timezone ?? "UTC";
  const queryClient = useQueryClient();
  const [body, setBody] = useState("");

  const annotationsQuery = useQuery({
    queryKey: ["kb", "annotations", projectId, document.id],
    queryFn: () => listAnnotations(projectId, document.id),
  });

  const invalidate = () =>
    void queryClient.invalidateQueries({ queryKey: ["kb", "annotations", projectId, document.id] });

  const createMutation = useMutation({
    mutationFn: () => createAnnotation(projectId, document.id, body.trim()),
    onSuccess: () => {
      setBody("");
      invalidate();
    },
  });
  const deleteMutation = useMutation({
    mutationFn: (annotationId: string) => deleteAnnotation(annotationId),
    onSuccess: invalidate,
  });

  const annotations = annotationsQuery.data ?? [];

  return (
    <section className={`${cardClass} space-y-3`}>
      <header>
        <h2 className="text-base font-semibold text-slate-950">项目批注</h2>
        <p className="mt-1 text-xs leading-5 text-slate-500">
          批注只属于当前项目，不会修改公共文档正文或影响其他项目。
        </p>
      </header>
      {annotationsQuery.isPending ? (
        <LoadingState label="正在加载批注…" />
      ) : annotationsQuery.isError ? (
        <ErrorState
          message={errorMessage(annotationsQuery.error)}
          onRetry={() => void annotationsQuery.refetch()}
        />
      ) : annotations.length === 0 ? (
        <p className="text-sm text-slate-600">还没有批注。</p>
      ) : (
        <ul className="divide-y divide-slate-100">
          {annotations.map((annotation) => (
            <li key={annotation.id} className="flex items-start justify-between gap-3 py-2">
              <div>
                <p className="whitespace-pre-wrap text-sm leading-6 text-slate-700">
                  {annotation.body}
                </p>
                <p className="mt-1 text-xs text-slate-500">
                  {formatDateTime(annotation.updatedAt, timeZone)}
                </p>
              </div>
              <button
                type="button"
                className={smallDangerButtonClass}
                disabled={deleteMutation.isPending}
                onClick={() => deleteMutation.mutate(annotation.id)}
              >
                删除
              </button>
            </li>
          ))}
        </ul>
      )}
      {createMutation.error ? (
        <Alert tone="error">{errorMessage(createMutation.error)}</Alert>
      ) : null}
      <div className="space-y-2">
        <label className={labelClass} htmlFor="kb-annotation-body">
          新增批注
        </label>
        <textarea
          id="kb-annotation-body"
          className={`${textareaClass} min-h-20`}
          value={body}
          onChange={(event) => setBody(event.target.value)}
          maxLength={1000}
          placeholder="记录与当前项目相关的补充说明…"
        />
        <button
          type="button"
          className={secondaryButtonClass}
          disabled={!body.trim() || createMutation.isPending}
          onClick={() => createMutation.mutate()}
        >
          {createMutation.isPending ? "保存中…" : "添加批注"}
        </button>
      </div>
    </section>
  );
}

function PublicSourcePanel({
  document,
  onRefresh,
}: {
  document: KbDocument;
  onRefresh: () => void;
}) {
  const [confirming, setConfirming] = useState(false);
  const mutation = useMutation({
    mutationFn: () => makeDocumentPublic(document.id),
    onSuccess: () => {
      setConfirming(false);
      onRefresh();
    },
  });

  return (
    <section className={`${cardClass} space-y-3`}>
      <header>
        <h2 className="text-base font-semibold text-slate-950">公共知识库</h2>
        <p className="mt-1 text-xs leading-5 text-slate-500">
          将文档转为账户级公共知识库后，任何项目都可以显式引用；转换不会复制文档，历史版本保留。
        </p>
      </header>
      {mutation.error ? <Alert tone="error">{errorMessage(mutation.error)}</Alert> : null}
      <button
        type="button"
        className={secondaryButtonClass}
        onClick={() => setConfirming(true)}
      >
        设为公共知识库…
      </button>
      <ConfirmDialog
        open={confirming}
        title="设为公共知识库"
        message="转换后这篇文档会从当前项目知识库移到公共知识库，当前项目会自动保留引用。确认继续？"
        confirmLabel="设为公共"
        pending={mutation.isPending}
        error={mutation.error ? errorMessage(mutation.error) : null}
        onCancel={() => setConfirming(false)}
        onConfirm={() => mutation.mutate()}
      />
    </section>
  );
}
