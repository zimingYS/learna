import { useState } from "react";

import { FormModal } from "../../shared/ui/Modal";
import { inputClass, selectClass } from "../../shared/ui/styles";
import type { KbDocument, KbFolder } from "./api";
import { folderOptions } from "./tree";

interface DocumentDialogProps {
  document?: KbDocument | null;
  folders: KbFolder[];
  initialFolderId?: string | null;
  pending: boolean;
  error: string | null;
  onClose: () => void;
  onSubmit: (input: { title: string; folderId: string | null; aiExcluded: boolean }) => void;
}

const labelClass = "block text-sm font-medium text-slate-700";

export function DocumentDialog({
  document,
  folders,
  initialFolderId = null,
  pending,
  error,
  onClose,
  onSubmit,
}: DocumentDialogProps) {
  const [title, setTitle] = useState(document?.title ?? "");
  const [folderId, setFolderId] = useState<string | null>(
    document?.folderId ?? initialFolderId,
  );
  const [aiExcluded, setAiExcluded] = useState(document?.aiExcluded ?? false);
  const [localError, setLocalError] = useState<string | null>(null);

  const options = folderOptions(folders);

  function handleSubmit() {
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
    onSubmit({ title: trimmed, folderId, aiExcluded });
  }

  return (
    <FormModal
      open
      title={document ? "编辑文档信息" : "新建文档"}
      description={
        document
          ? "修改标题、所在文件夹或 AI 开关；正文请在文档编辑页修改。"
          : "创建后进入文档编辑页填写 Markdown 正文。"
      }
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel={document ? "保存" : "创建"}
      pending={pending}
      error={localError ?? error}
    >
      <label className={labelClass}>
        标题
        <input
          className={`${inputClass} mt-1`}
          value={title}
          onChange={(event) => setTitle(event.target.value)}
          maxLength={160}
          placeholder="例如：红黑树旋转笔记"
          autoFocus
        />
      </label>

      <label className={labelClass}>
        所在文件夹
        <select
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
      </label>

      <label className="flex items-start gap-3 rounded-xl border border-slate-200 bg-slate-50 px-4 py-3">
        <input
          type="checkbox"
          className="mt-0.5 h-4 w-4 rounded border-slate-300 text-emerald-600 focus:ring-emerald-500"
          checked={aiExcluded}
          onChange={(event) => setAiExcluded(event.target.checked)}
        />
        <span>
          <span className="block text-sm font-medium text-slate-800">本文档不参与 AI</span>
          <span className="mt-1 block text-xs leading-5 text-slate-500">
            开启后，AI 对话与文本解析不会读取这篇文档；正文仍可用于知识库搜索。
          </span>
        </span>
      </label>
    </FormModal>
  );
}
