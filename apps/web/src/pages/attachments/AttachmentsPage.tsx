import { useState, type FormEvent } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { useAuth } from "../../features/auth/AuthProvider";
import {
  ATTACHMENT_ENTITY_LABELS,
  ATTACHMENT_PRIVACY_LABELS,
  deleteAttachment,
  downloadAttachment,
  getAttachmentText,
  linkAttachment,
  listAttachments,
  setAttachmentManualText,
  uploadAttachment,
  type Attachment,
  type AttachmentEntityType,
  type AttachmentPrivacyLevel,
} from "../../features/attachments/api";
import { listProjects } from "../../features/projects/api";
import { formatDateTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { LibraryTabs } from "../../features/kb/LibraryTabs";
import { FormModal, ConfirmDialog } from "../../shared/ui/Modal";
import { PageHeader } from "../../shared/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { AiExcludedBadge } from "../../shared/ui/StatusBadge";
import {
  badgeClass,
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  selectClass,
  smallButtonClass,
  smallDangerButtonClass,
  textareaClass,
} from "../../shared/ui/styles";

const entityTypes: AttachmentEntityType[] = [
  "project",
  "task",
  "record_entry",
  "kb_document_version",
  "chat_session",
];

export function AttachmentsPage() {
  const { user } = useAuth();
  const timeZone = user?.timezone ?? "UTC";
  const queryClient = useQueryClient();

  const [filterProjectId, setFilterProjectId] = useState("");
  const [uploadFile, setUploadFile] = useState<File | null>(null);
  const [uploadProjectId, setUploadProjectId] = useState("");
  const [uploadPrivacy, setUploadPrivacy] = useState<AttachmentPrivacyLevel>("p2");
  const [uploadError, setUploadError] = useState<string | null>(null);
  const [linking, setLinking] = useState<Attachment | null>(null);
  const [annotationAttachment, setAnnotationAttachment] = useState<Attachment | null>(null);
  const [manualText, setManualText] = useState("");
  const [deleteTarget, setDeleteTarget] = useState<Attachment | null>(null);
  const [deleteError, setDeleteError] = useState<string | null>(null);
  const [linkType, setLinkType] = useState<AttachmentEntityType>("project");
  const [linkEntityId, setLinkEntityId] = useState("");

  const projectsQuery = useQuery({ queryKey: ["projects", "all"], queryFn: () => listProjects() });
  const projects = projectsQuery.data ?? [];

  const attachmentsQuery = useQuery({
    queryKey: ["attachments", filterProjectId],
    queryFn: () =>
      listAttachments(filterProjectId ? { projectId: filterProjectId } : {}),
  });

  const uploadMutation = useMutation({
    mutationFn: () => {
      if (!uploadFile) throw new Error("请选择文件。");
      return uploadAttachment({
        file: uploadFile,
        projectId: uploadProjectId || null,
        privacyLevel: uploadPrivacy,
      });
    },
    onSuccess: () => {
      setUploadFile(null);
      setUploadError(null);
      void queryClient.invalidateQueries({ queryKey: ["attachments"] });
    },
    onError: (error) => setUploadError(errorMessage(error)),
  });

  const deleteMutation = useMutation({
    mutationFn: (attachmentId: string) => deleteAttachment(attachmentId),
    onSuccess: () => {
      setDeleteTarget(null);
      setDeleteError(null);
      void queryClient.invalidateQueries({ queryKey: ["attachments"] });
    },
    onError: (error) => setDeleteError(errorMessage(error)),
  });

  function handleUpload(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setUploadError(null);
    uploadMutation.mutate();
  }

  function openLink(attachment: Attachment) {
    setLinkType(attachment.projectId ? "project" : "record_entry");
    setLinkEntityId(attachment.projectId ?? "");
    setLinking(attachment);
  }

  function openText(attachment: Attachment) {
    setManualText("");
    setAnnotationAttachment(attachment);
  }

  const textQuery = useQuery({
    queryKey: ["attachments", "text", annotationAttachment?.id],
    queryFn: () => getAttachmentText(annotationAttachment?.id ?? ""),
    enabled: Boolean(annotationAttachment),
  });

  const saveTextMutation = useMutation({
    mutationFn: () =>
      setAttachmentManualText(annotationAttachment?.id ?? "", manualText.trim()),
    onSuccess: () => {
      setAnnotationAttachment(null);
      setManualText("");
      void queryClient.invalidateQueries({ queryKey: ["attachments"] });
    },
  });

  const linkMutation = useMutation({
    mutationFn: () => linkAttachment(linking?.id ?? "", linkType, linkEntityId.trim()),
    onSuccess: () => setLinking(null),
  });

  const linkError = linkMutation.error ? errorMessage(linkMutation.error) : null;

  return (
    <div className="space-y-6">
      <PageHeader
        title="附件"
        description="统一存放学习资料、笔记附件与导出文件；一个文件只保存一份，可关联到项目、任务、记录条目、文档版本或对话。P0 附件不进入 AI 与共享。"
      />
      <LibraryTabs />

      <form onSubmit={handleUpload} className={`${cardClass} space-y-4`}>
        <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-[minmax(0,1fr)_minmax(0,13rem)_minmax(0,10rem)_minmax(0,9rem)_auto] lg:items-end">
          <label className="block text-sm font-medium text-slate-700">
            选择文件
            <input
              type="file"
              key={uploadFile?.name ?? "empty-file"}
              className={`${inputClass} mt-1 file:mr-3 file:rounded-lg file:border-0 file:bg-slate-100 file:px-3 file:py-1.5 file:text-sm file:font-medium file:text-slate-700`}
              onChange={(event) => setUploadFile(event.target.files?.[0] ?? null)}
            />
          </label>
          <label className="block text-sm font-medium text-slate-700">
            归属
            <select
              className={`${selectClass} mt-1`}
              value={uploadProjectId}
              onChange={(event) => setUploadProjectId(event.target.value)}
            >
              <option value="">账户级（公共）</option>
              {projects.map((project) => (
                <option key={project.id} value={project.id}>
                  {project.name}
                </option>
              ))}
            </select>
          </label>
          <label className="block text-sm font-medium text-slate-700">
            隐私级别
            <select
              className={`${selectClass} mt-1`}
              value={uploadPrivacy}
              onChange={(event) => setUploadPrivacy(event.target.value as AttachmentPrivacyLevel)}
            >
              {(Object.keys(ATTACHMENT_PRIVACY_LABELS) as AttachmentPrivacyLevel[]).map((level) => (
                <option key={level} value={level}>
                  {ATTACHMENT_PRIVACY_LABELS[level]}
                </option>
              ))}
            </select>
          </label>
          <button
            type="submit"
            className={primaryButtonClass}
            disabled={!uploadFile || uploadMutation.isPending}
          >
            {uploadMutation.isPending ? "上传中…" : "上传"}
          </button>
        </div>
        {uploadError ? <p role="alert" className="text-sm text-rose-700">{uploadError}</p> : null}
        <p className="text-xs leading-5 text-slate-500">
          单个文件上限 100MB；不允许上传可执行文件。文件内容以 Base64 提交，提取文本会记录提取器与版本。
        </p>
      </form>

      <div className="flex flex-wrap items-end justify-between gap-3">
        <label className="block text-sm font-medium text-slate-700">
          按归属筛选
          <select
            className={`${selectClass} mt-1 min-w-56`}
            value={filterProjectId}
            onChange={(event) => setFilterProjectId(event.target.value)}
          >
            <option value="">全部附件</option>
            {projects.map((project) => (
              <option key={project.id} value={project.id}>
                {project.name}
              </option>
            ))}
          </select>
        </label>
        <button
          type="button"
          className={secondaryButtonClass}
          onClick={() => void attachmentsQuery.refetch()}
          disabled={attachmentsQuery.isFetching}
        >
          {attachmentsQuery.isFetching ? "刷新中…" : "刷新"}
        </button>
      </div>

      {attachmentsQuery.isPending ? (
        <LoadingState label="正在加载附件…" />
      ) : attachmentsQuery.isError ? (
        <ErrorState
          message={errorMessage(attachmentsQuery.error)}
          onRetry={() => void attachmentsQuery.refetch()}
        />
      ) : (attachmentsQuery.data ?? []).length === 0 ? (
        <EmptyState title="还没有附件" description="上传一份资料或笔记附件，随后可关联到具体学习实体。" />
      ) : (
        <div className={`${cardClass} overflow-x-auto`}>
          <table className="w-full min-w-[58rem] text-left text-sm">
            <thead className="border-b border-slate-200 text-xs uppercase tracking-wide text-slate-500">
              <tr>
                <th className="px-3 py-2 font-medium">文件</th>
                <th className="px-3 py-2 font-medium">归属</th>
                <th className="px-3 py-2 font-medium">隐私</th>
                <th className="px-3 py-2 font-medium">提取</th>
                <th className="px-3 py-2 font-medium">创建时间</th>
                <th className="px-3 py-2 text-right font-medium">操作</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {(attachmentsQuery.data ?? []).map((attachment) => {
                const projectName =
                  projects.find((project) => project.id === attachment.projectId)?.name ??
                  (attachment.projectId ? "未知项目" : "账户级");
                return (
                  <tr key={attachment.id} className="align-top">
                    <td className="px-3 py-3">
                      <button
                        type="button"
                        className="text-left font-medium text-slate-900 hover:text-emerald-700"
                        onClick={() => openText(attachment)}
                      >
                        {attachment.fileName}
                      </button>
                      <p className="mt-0.5 text-xs text-slate-500">
                        {(attachment.sizeBytes / 1024).toFixed(1)} KB · {attachment.mimeType}
                      </p>
                    </td>
                    <td className="px-3 py-3 text-slate-600">{projectName}</td>
                    <td className="px-3 py-3">
                      <span className={`${badgeClass} bg-slate-100 text-slate-700`}>
                        {attachment.privacyLevel.toUpperCase()}
                      </span>
                      {attachment.privacyLevel === "p0" ? (
                        <span className="ml-1 inline-flex"><AiExcludedBadge /></span>
                      ) : null}
                    </td>
                    <td className="px-3 py-3 text-xs text-slate-500">
                      {attachment.extractionStatus}
                      {attachment.extractor ? ` · ${attachment.extractor}` : ""}
                    </td>
                    <td className="px-3 py-3 text-xs text-slate-500">
                      {formatDateTime(attachment.createdAt, timeZone)}
                    </td>
                    <td className="px-3 py-3">
                      <div className="flex flex-wrap justify-end gap-1.5">
                        <button
                          type="button"
                          className={smallButtonClass}
                          onClick={() => void downloadAttachment(attachment)}
                        >
                          下载
                        </button>
                        <button
                          type="button"
                          className={smallButtonClass}
                          onClick={() => openLink(attachment)}
                        >
                          关联
                        </button>
                        <button
                          type="button"
                          className={smallDangerButtonClass}
                          onClick={() => {
                            setDeleteError(null);
                            setDeleteTarget(attachment);
                          }}
                        >
                          删除
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      {annotationAttachment ? (
        <FormModal
          open
          title={`文本提取 · ${annotationAttachment.fileName}`}
          description="文本提取结果会用于搜索与 AI 上下文；也可以手动修正提取文本。"
          onClose={() => setAnnotationAttachment(null)}
          onSubmit={() => {
            if (manualText.trim()) saveTextMutation.mutate();
          }}
          submitLabel="保存手动文本"
          pending={saveTextMutation.isPending}
          error={saveTextMutation.error ? errorMessage(saveTextMutation.error) : null}
        >
          {textQuery.isPending ? (
            <LoadingState label="正在加载文本…" />
          ) : textQuery.isError ? (
            <ErrorState
              message={errorMessage(textQuery.error)}
              onRetry={() => void textQuery.refetch()}
            />
          ) : (
            <div className="space-y-3">
              <div className="rounded-xl bg-slate-50 p-3 text-sm leading-6 text-slate-700">
                <p className="mb-2 text-xs font-medium text-slate-500">
                  状态：{textQuery.data?.extractionStatus ?? "unknown"}
                  {textQuery.data?.extractor ? ` · ${textQuery.data.extractor}` : ""}
                </p>
                <p className="max-h-48 overflow-y-auto whitespace-pre-wrap">
                  {textQuery.data?.extractedText || "暂无提取文本。"}
                </p>
              </div>
              <label className="block text-sm font-medium text-slate-700">
                手动修正文本
                <textarea
                  className={`${textareaClass} mt-1 min-h-32`}
                  value={manualText}
                  onChange={(event) => setManualText(event.target.value)}
                  maxLength={500000}
                  placeholder="粘贴或改写需要用于搜索/AI 的文本…"
                />
              </label>
            </div>
          )}
        </FormModal>
      ) : null}

      {linking ? (
        <FormModal
          open
          title={`关联附件 · ${linking.fileName}`}
          description="一个附件可关联到多个实体；选择实体类型并填写实体 UUID。"
          onClose={() => {
            setLinking(null);
            linkMutation.reset();
          }}
          onSubmit={() => linkMutation.mutate()}
          submitLabel="建立关联"
          pending={linkMutation.isPending}
          error={linkError}
        >
          <label className="block text-sm font-medium text-slate-700">
            实体类型
            <select
              className={`${selectClass} mt-1`}
              value={linkType}
              onChange={(event) => setLinkType(event.target.value as AttachmentEntityType)}
            >
              {entityTypes.map((type) => (
                <option key={type} value={type}>
                  {ATTACHMENT_ENTITY_LABELS[type]}
                </option>
              ))}
            </select>
          </label>
          <label className="block text-sm font-medium text-slate-700">
            实体 ID
            <input
              className={`${inputClass} mt-1 font-mono text-xs`}
              value={linkEntityId}
              onChange={(event) => setLinkEntityId(event.target.value)}
              placeholder="形如 0190b100-..."
            />
          </label>
        </FormModal>
      ) : null}

      <ConfirmDialog
        open={deleteTarget !== null}
        title="删除附件"
        message={
          deleteTarget
            ? `确认删除“${deleteTarget.fileName}”？文件会进入保留期，期间仍可由后台清理；已建立的关联不会复制文件。`
            : ""
        }
        confirmLabel="删除"
        pending={deleteMutation.isPending}
        error={deleteError}
        onCancel={() => {
          setDeleteTarget(null);
          setDeleteError(null);
        }}
        onConfirm={() => {
          if (deleteTarget) deleteMutation.mutate(deleteTarget.id);
        }}
      />
    </div>
  );
}
