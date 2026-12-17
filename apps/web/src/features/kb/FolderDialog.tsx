import { useState } from "react";

import { FormModal } from "../../shared/ui/Modal";
import { inputClass, selectClass } from "../../shared/ui/styles";
import type { KbFolder } from "./api";
import { collectDescendantIds, folderOptions } from "./tree";

interface FolderDialogProps {
  folder?: KbFolder | null;
  folders: KbFolder[];
  initialParentId?: string | null;
  pending: boolean;
  error: string | null;
  onClose: () => void;
  onSubmit: (input: { name: string; parentId: string | null }) => void;
}

const labelClass = "block text-sm font-medium text-slate-700";

export function FolderDialog({
  folder,
  folders,
  initialParentId = null,
  pending,
  error,
  onClose,
  onSubmit,
}: FolderDialogProps) {
  const [name, setName] = useState(folder?.name ?? "");
  const [parentId, setParentId] = useState<string | null>(
    folder?.parentId ?? initialParentId,
  );
  const [localError, setLocalError] = useState<string | null>(null);

  const blocked = folder ? collectDescendantIds(folders, folder.id) : new Set<string>();
  const options = folderOptions(folders).filter(
    (option) => option.id !== folder?.id && !blocked.has(option.id),
  );

  function handleSubmit() {
    const trimmed = name.trim();
    if (!trimmed) {
      setLocalError("请输入文件夹名称。");
      return;
    }
    if (trimmed.length > 80) {
      setLocalError("文件夹名称不能超过 80 个字符。");
      return;
    }

    setLocalError(null);
    onSubmit({ name: trimmed, parentId });
  }

  return (
    <FormModal
      open
      title={folder ? "编辑文件夹" : "新建文件夹"}
      description={folder ? "可重命名或移动到其他文件夹。" : "新文件夹将创建在选中的文件夹下。"}
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel={folder ? "保存" : "创建"}
      pending={pending}
      error={localError ?? error}
    >
      <label className={labelClass}>
        名称
        <input
          className={`${inputClass} mt-1`}
          value={name}
          onChange={(event) => setName(event.target.value)}
          maxLength={80}
          placeholder="例如：数据结构 / 错题整理"
          autoFocus
        />
      </label>

      <label className={labelClass}>
        上级文件夹
        <select
          className={`${selectClass} mt-1`}
          value={parentId ?? ""}
          onChange={(event) => setParentId(event.target.value || null)}
        >
          <option value="">根目录</option>
          {options.map((option) => (
            <option key={option.id} value={option.id}>
              {option.label}
            </option>
          ))}
        </select>
      </label>
    </FormModal>
  );
}
