import { useEffect, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import type { ProjectStatus } from "../../shared/ui/StatusBadge";
import { projectStatusLabel } from "../../shared/ui/StatusBadge";
import { inputClass, selectClass, textareaClass } from "../../shared/ui/styles";
import { updateProject, type Project } from "./api";

const statuses: ProjectStatus[] = ["active", "paused", "completed", "archived"];

export function ProjectEditDialog({
  open,
  project,
  onClose,
}: {
  open: boolean;
  project: Project;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [name, setName] = useState(project.name);
  const [description, setDescription] = useState(project.description);
  const [status, setStatus] = useState<ProjectStatus>(project.status);
  const [aiExcluded, setAiExcluded] = useState(project.aiExcluded);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) {
      return;
    }
    setName(project.name);
    setDescription(project.description);
    setStatus(project.status);
    setAiExcluded(project.aiExcluded);
    setError(null);
  }, [open, project]);

  const mutation = useMutation({
    mutationFn: () =>
      updateProject(project.id, {
        name: name.trim(),
        description: description.trim(),
        status,
        aiExcluded,
      }),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["project", project.id] }),
        queryClient.invalidateQueries({ queryKey: ["projectStats", project.id] }),
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
        queryClient.invalidateQueries({ queryKey: ["plan"] }),
      ]);
      onClose();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function handleSubmit() {
    if (!name.trim()) {
      setError("项目名称不能为空。");
      return;
    }
    if (name.trim().length > 120) {
      setError("项目名称最多 120 个字符。");
      return;
    }
    setError(null);
    mutation.mutate();
  }

  return (
    <FormModal
      open={open}
      title="编辑项目"
      description="状态只是项目标签，不会阻止 V0.1 中的写入。"
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel="保存项目"
      pending={mutation.isPending}
      error={error}
    >
      <div>
        <label htmlFor="edit-project-name" className="mb-1.5 block text-sm font-medium text-slate-700">
          项目名称
        </label>
        <input
          id="edit-project-name"
          value={name}
          onChange={(event) => setName(event.target.value)}
          maxLength={120}
          required
          className={inputClass}
        />
      </div>
      <div>
        <label htmlFor="edit-project-description" className="mb-1.5 block text-sm font-medium text-slate-700">
          描述
        </label>
        <textarea
          id="edit-project-description"
          value={description}
          onChange={(event) => setDescription(event.target.value)}
          rows={3}
          className={textareaClass}
        />
      </div>
      <div>
        <label htmlFor="edit-project-status" className="mb-1.5 block text-sm font-medium text-slate-700">
          状态
        </label>
        <select
          id="edit-project-status"
          value={status}
          onChange={(event) => setStatus(event.target.value as ProjectStatus)}
          className={selectClass}
        >
          {statuses.map((item) => (
            <option key={item} value={item}>
              {projectStatusLabel(item)}
            </option>
          ))}
        </select>
      </div>
      <label className="flex items-start gap-2 rounded-xl border border-slate-200 bg-slate-50 px-3 py-2 text-sm text-slate-700">
        <input
          type="checkbox"
          checked={aiExcluded}
          onChange={(event) => setAiExcluded(event.target.checked)}
          className="mt-0.5 h-4 w-4 rounded border-slate-300 text-emerald-600"
        />
        <span>
          该项目不参与 AI
          <span className="block text-xs leading-5 text-slate-500">
            开启后，AI 对话不可用，AI 解析不会使用该项目名称。
          </span>
        </span>
      </label>
    </FormModal>
  );
}
