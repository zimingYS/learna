import { useState, type FormEvent, type ReactNode } from "react";

import { useAuth } from "../auth/AuthProvider";
import { formatDateTime } from "../../shared/lib/date";
import { ConfirmDialog } from "../../shared/ui/Modal";
import { PageHeader } from "../../shared/ui/PageHeader";
import { Alert } from "../../shared/ui/states";
import { AiExcludedBadge } from "../../shared/ui/StatusBadge";
import {
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  selectClass,
  textareaClass,
} from "../../shared/ui/styles";
import { EntityTags } from "../tags/EntityTags";
import type { KbDocument, KbFolder } from "./api";
import { folderOptions } from "./tree";

interface DocumentEditorProps {
  document: KbDocument;
  folders: KbFolder[];
  saving: boolean;
  deleting: boolean;
  saveError: string | null;
  deleteError: string | null;
  onSave: (input: {
    title: string;
    folderId: string | null;
    contentMd: string;
    aiExcluded: boolean;
  }) => void;
  onDelete: () => void;
  onCancelDelete: () => void;
  onBack: () => void;
  eyebrow?: string;
  backLabel?: string;
  extra?: ReactNode;
  deleteMessage?: string;
}

const labelClass = "block text-sm font-medium text-slate-700";

export function DocumentEditor({
  document,
  folders,
  saving,
  deleting,
  saveError,
  deleteError,
  onSave,
  onDelete,
  onCancelDelete,
  onBack,
  eyebrow = "知识库文档",
  backLabel = "返回知识库",
  extra = null,
  deleteMessage,
}: DocumentEditorProps) {
  const { user } = useAuth();
  const timeZone = user?.timezone ?? "UTC";

  const [title, setTitle] = useState(document.title);
  const [folderId, setFolderId] = useState<string | null>(document.folderId);
  const [contentMd, setContentMd] = useState(document.contentMd);
  const [aiExcluded, setAiExcluded] = useState(document.aiExcluded);
  const [localError, setLocalError] = useState<string | null>(null);
  const [confirmDeleteOpen, setConfirmDeleteOpen] = useState(false);
  const [confirmLeaveOpen, setConfirmLeaveOpen] = useState(false);

  const options = folderOptions(folders);
  const selectedFolderLabel =
    options.find((option) => option.id === folderId)?.label ??
    (folderId ? "当前文件夹" : "根目录");
  const isDirty =
    title !== document.title ||
    folderId !== document.folderId ||
    contentMd !== document.contentMd ||
    aiExcluded !== document.aiExcluded;

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const trimmed = title.trim();
    if (!trimmed) {
      setLocalError("请输入文档标题。");
      return;
    }
    if (trimmed.length > 160) {
      setLocalError("文档标题不能超过 160 个字符。");
      return;
    }

    setLocalError(null);
    setTitle(trimmed);
    onSave({ title: trimmed, folderId, contentMd, aiExcluded });
  }

  function handleBack() {
    if (isDirty) {
      setConfirmLeaveOpen(true);
      return;
    }
    onBack();
  }

  return (
    <form onSubmit={handleSubmit} className="mx-auto max-w-4xl space-y-5">
      <PageHeader
        eyebrow={eyebrow}
        title={title.trim() || "未命名文档"}
        description={
          <>
            最后更新 {formatDateTime(document.updatedAt, timeZone)} · 文件夹：{selectedFolderLabel}
            {document.currentVersion !== null ? ` · 已发布 v${document.currentVersion}` : " · 尚未发布版本"}
            {document.scope === "public" ? " · 公共文档" : ""}
            {aiExcluded ? (
              <span className="ml-2 inline-flex align-middle">
                <AiExcludedBadge />
              </span>
            ) : null}
          </>
        }
        actions={
          <>
            <button type="button" className={secondaryButtonClass} onClick={handleBack}>
              {backLabel}
            </button>
            <button
              type="button"
              className={secondaryButtonClass}
              disabled={deleting || saving}
              onClick={() => {
                onCancelDelete();
                setConfirmDeleteOpen(true);
              }}
            >
              删除
            </button>
            <button
              type="submit"
              className={primaryButtonClass}
              disabled={!isDirty || saving || deleting}
            >
              {saving ? "保存中…" : "保存"}
            </button>
          </>
        }
      />

      {localError || saveError ? <Alert tone="error">{localError ?? saveError}</Alert> : null}

      <div className="flex flex-wrap items-center gap-2 rounded-xl border border-slate-200 bg-white px-4 py-3 shadow-sm">
        <span className="text-xs font-medium text-slate-500">文档标签</span>
        <EntityTags
          entityType="kb_document"
          entityId={document.id}
          projectId={document.projectId}
        />
      </div>

      {extra}

      <section className={`${cardClass} space-y-4`}>
        <div>
          <label className={labelClass} htmlFor="kb-document-title">
            标题
          </label>
          <input
            id="kb-document-title"
            className={`${inputClass} mt-1`}
            value={title}
            onChange={(event) => setTitle(event.target.value)}
            maxLength={160}
            placeholder="请输入文档标题"
          />
        </div>

        <div className="grid gap-4 md:grid-cols-[minmax(0,1fr)_auto]">
          <div>
            <label className={labelClass} htmlFor="kb-document-folder">
              所在文件夹
            </label>
            <select
              id="kb-document-folder"
              className={`${selectClass} mt-1`}
              value={folderId ?? ""}
              onChange={(event) => setFolderId(event.target.value || null)}
            >
              <option value="">根目录</option>
              {options.map((option) => (
                <option key={option.id} value={option.id}>
                  {option.label}
                </option>
              ))}
            </select>
          </div>

          <label className="flex items-center gap-3 self-end rounded-xl border border-slate-200 bg-slate-50 px-4 py-2.5">
            <input
              type="checkbox"
              className="h-4 w-4 rounded border-slate-300 text-emerald-600 focus:ring-emerald-500"
              checked={aiExcluded}
              onChange={(event) => setAiExcluded(event.target.checked)}
            />
            <span className="text-sm font-medium text-slate-700">本文档不参与 AI</span>
          </label>
        </div>

        <div>
          <label className={labelClass} htmlFor="kb-document-content">
            正文（Markdown）
          </label>
          <textarea
            id="kb-document-content"
            className={`${textareaClass} mt-1 min-h-[420px] font-mono text-[13px] leading-6`}
            value={contentMd}
            onChange={(event) => setContentMd(event.target.value)}
            placeholder="记录知识要点、例题推导、错题复盘…"
          />
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3">
          <p className="text-xs text-slate-500">
            {isDirty ? "有未保存的修改" : "当前内容已保存"} · 正文支持纯 Markdown 文本。
          </p>
          <button
            type="submit"
            className={primaryButtonClass}
            disabled={!isDirty || saving || deleting}
          >
            {saving ? "保存中…" : "保存"}
          </button>
        </div>
      </section>

      <ConfirmDialog
        open={confirmLeaveOpen}
        title="放弃未保存的修改？"
        message="返回知识库后，尚未保存的标题、文件夹、AI 开关或正文修改将丢失。"
        confirmLabel="放弃修改"
        onCancel={() => setConfirmLeaveOpen(false)}
        onConfirm={() => {
          setConfirmLeaveOpen(false);
          onBack();
        }}
      />

      <ConfirmDialog
        open={confirmDeleteOpen}
        title="删除文档"
        message={
          deleteMessage ??
          `确认删除文档“${document.title}”？文档将移入回收站，可在回收站恢复；回收站中彻底删除后才会移除正文与历史版本。`
        }
        confirmLabel="删除"
        pending={deleting}
        error={deleteError}
        onCancel={() => {
          setConfirmDeleteOpen(false);
          onCancelDelete();
        }}
        onConfirm={onDelete}
      />
    </form>
  );
}
