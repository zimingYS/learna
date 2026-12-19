import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import type { ProjectStatus } from "../../shared/ui/StatusBadge";
import { projectStatusLabel } from "../../shared/ui/StatusBadge";
import { inputClass, selectClass, textareaClass } from "../../shared/ui/styles";
import { listProjects, updateProject, type Project, type ProjectType } from "./api";
import { projectTypeLabels } from "./labels";

const statuses: ProjectStatus[] = ["active", "paused", "completed", "archived"];

function weeklyHoursFromMinutes(value: number | null): string {
  if (value == null) return "";
  return String(Math.round((value / 60) * 100) / 100);
}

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
  const [outcome, setOutcome] = useState(project.outcome);
  const [currentLevel, setCurrentLevel] = useState(project.currentLevel);
  const [weeklyHours, setWeeklyHours] = useState(
    weeklyHoursFromMinutes(project.weeklyMinutes),
  );
  const [description, setDescription] = useState(project.description);
  const [status, setStatus] = useState<ProjectStatus>(project.status);
  const [aiExcluded, setAiExcluded] = useState(project.aiExcluded);
  const [projectType, setProjectType] = useState<ProjectType>(project.projectType);
  const [parentProjectId, setParentProjectId] = useState(project.parentProjectId ?? "");
  const [startDate, setStartDate] = useState(project.startDate ?? "");
  const [dueDate, setDueDate] = useState(project.dueDate ?? "");
  const [priority, setPriority] = useState(project.priority === null ? "" : String(project.priority));
  const [isRequired, setIsRequired] = useState(project.isRequired);
  const [weight, setWeight] = useState(String(project.weight));
  const [error, setError] = useState<string | null>(null);

  const projectsQuery = useQuery({
    queryKey: ["projects"],
    queryFn: () => listProjects(),
    enabled: open,
  });

  useEffect(() => {
    if (!open) {
      return;
    }
    setName(project.name);
    setOutcome(project.outcome);
    setCurrentLevel(project.currentLevel);
    setWeeklyHours(weeklyHoursFromMinutes(project.weeklyMinutes));
    setDescription(project.description);
    setStatus(project.status);
    setAiExcluded(project.aiExcluded);
    setProjectType(project.projectType);
    setParentProjectId(project.parentProjectId ?? "");
    setStartDate(project.startDate ?? "");
    setDueDate(project.dueDate ?? "");
    setPriority(project.priority === null ? "" : String(project.priority));
    setIsRequired(project.isRequired);
    setWeight(String(project.weight));
    setError(null);
  }, [open, project]);

  const mutation = useMutation({
    mutationFn: () =>
      updateProject(project.id, {
        name: name.trim(),
        outcome: outcome.trim(),
        currentLevel: currentLevel.trim(),
        weeklyMinutes:
          weeklyHours.trim() === "" ? null : Math.round(Number(weeklyHours) * 60),
        description: description.trim(),
        status,
        aiExcluded,
        projectType,
        parentProjectId: parentProjectId || null,
        startDate: startDate || null,
        dueDate: dueDate || null,
        priority: priority.trim() === "" ? null : Number(priority),
        isRequired,
        weight: Number(weight),
      }),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["project"] }),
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
    if (outcome.trim().length > 1000) {
      setError("目标成果最多 1000 个字符。");
      return;
    }
    if (currentLevel.trim().length > 1000) {
      setError("当前水平最多 1000 个字符。");
      return;
    }
    if (weeklyHours.trim() !== "") {
      const hours = Number(weeklyHours);
      if (!Number.isFinite(hours) || hours < 0.5 || hours > 168) {
        setError("每周可投入时间需在 0.5 到 168 小时之间。");
        return;
      }
    }
    if (description.trim().length > 5000) {
      setError("描述最多 5000 个字符。");
      return;
    }
    if (startDate && dueDate && dueDate < startDate) {
      setError("截止日期不能早于开始日期。");
      return;
    }
    if (priority.trim() !== "") {
      const value = Number(priority);
      if (!Number.isInteger(value) || value < 1 || value > 5) {
        setError("优先级必须是 1–5 的整数，或留空继承。");
        return;
      }
    }
    const weightValue = Number(weight);
    if (!Number.isFinite(weightValue) || weightValue <= 0) {
      setError("权重必须大于 0。");
      return;
    }
    setError(null);
    mutation.mutate();
  }

  const otherProjects = (projectsQuery.data ?? []).filter((item) => item.id !== project.id);

  return (
    <FormModal
      open={open}
      title="编辑项目"
      description="状态只是项目标签，不会阻止写入。日期、优先级和权重用于规划展示与容量判断。"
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
        <label htmlFor="edit-project-outcome" className="mb-1.5 block text-sm font-medium text-slate-700">
          目标成果（可选）
        </label>
        <textarea
          id="edit-project-outcome"
          value={outcome}
          onChange={(event) => setOutcome(event.target.value)}
          maxLength={1000}
          rows={2}
          placeholder="完成后能做成什么？"
          className={textareaClass}
        />
      </div>
      <div className="grid gap-4 sm:grid-cols-[minmax(0,1fr)_11rem]">
        <div>
          <label htmlFor="edit-project-level" className="mb-1.5 block text-sm font-medium text-slate-700">
            现在能独立做到（可选）
          </label>
          <textarea
            id="edit-project-level"
            value={currentLevel}
            onChange={(event) => setCurrentLevel(event.target.value)}
            maxLength={1000}
            rows={2}
            placeholder="当前起点与已有基础"
            className={textareaClass}
          />
        </div>
        <div>
          <label htmlFor="edit-project-weekly" className="mb-1.5 block text-sm font-medium text-slate-700">
            每周能投入
          </label>
          <div className="relative">
            <input
              id="edit-project-weekly"
              type="number"
              min={0.5}
              max={168}
              step={0.5}
              inputMode="decimal"
              value={weeklyHours}
              onChange={(event) => setWeeklyHours(event.target.value)}
              placeholder="未设置"
              className={`${inputClass} pr-12`}
            />
            <span className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-xs text-slate-400">
              小时/周
            </span>
          </div>
          <p className="mt-1 text-xs leading-5 text-slate-500">
            留空表示暂不设置；可填 0.5–168。
          </p>
        </div>
      </div>
      <div>
        <label htmlFor="edit-project-description" className="mb-1.5 block text-sm font-medium text-slate-700">
          描述
        </label>
        <textarea
          id="edit-project-description"
          value={description}
          onChange={(event) => setDescription(event.target.value)}
          maxLength={5000}
          rows={3}
          className={textareaClass}
        />
      </div>
      <div className="grid gap-4 sm:grid-cols-2">
        <div>
          <label htmlFor="edit-project-type" className="mb-1.5 block text-sm font-medium text-slate-700">
            项目类型
          </label>
          <select
            id="edit-project-type"
            value={projectType}
            onChange={(event) => setProjectType(event.target.value as ProjectType)}
            className={selectClass}
          >
            {(Object.keys(projectTypeLabels) as ProjectType[]).map((value) => (
              <option key={value} value={value}>
                {projectTypeLabels[value]}
              </option>
            ))}
          </select>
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
      </div>
      <div>
        <label htmlFor="edit-project-parent" className="mb-1.5 block text-sm font-medium text-slate-700">
          父项目
        </label>
        <select
          id="edit-project-parent"
          value={parentProjectId}
          onChange={(event) => setParentProjectId(event.target.value)}
          className={selectClass}
          disabled={projectsQuery.isPending}
        >
          <option value="">无（顶层项目）</option>
          {otherProjects.map((item) => (
            <option key={item.id} value={item.id}>
              {item.name}
            </option>
          ))}
        </select>
      </div>
      <div className="grid gap-4 sm:grid-cols-2">
        <div>
          <label htmlFor="edit-project-start" className="mb-1.5 block text-sm font-medium text-slate-700">
            开始日期（可选）
          </label>
          <input
            id="edit-project-start"
            type="date"
            value={startDate}
            onChange={(event) => setStartDate(event.target.value)}
            className={inputClass}
          />
        </div>
        <div>
          <label htmlFor="edit-project-due" className="mb-1.5 block text-sm font-medium text-slate-700">
            截止日期（可选）
          </label>
          <input
            id="edit-project-due"
            type="date"
            value={dueDate}
            onChange={(event) => setDueDate(event.target.value)}
            className={inputClass}
          />
        </div>
      </div>
      <div className="grid gap-4 sm:grid-cols-3">
        <div>
          <label htmlFor="edit-project-priority" className="mb-1.5 block text-sm font-medium text-slate-700">
            优先级（1 最高）
          </label>
          <input
            id="edit-project-priority"
            type="number"
            min={1}
            max={5}
            step={1}
            value={priority}
            onChange={(event) => setPriority(event.target.value)}
            placeholder="继承"
            className={inputClass}
          />
        </div>
        <div>
          <label htmlFor="edit-project-weight" className="mb-1.5 block text-sm font-medium text-slate-700">
            权重
          </label>
          <input
            id="edit-project-weight"
            type="number"
            min={0.1}
            step="any"
            value={weight}
            onChange={(event) => setWeight(event.target.value)}
            className={inputClass}
          />
        </div>
        <label className="flex items-start gap-2 rounded-xl border border-slate-200 bg-slate-50 px-3 py-2 text-sm text-slate-700">
          <input
            type="checkbox"
            checked={isRequired}
            onChange={(event) => setIsRequired(event.target.checked)}
            className="mt-0.5 h-4 w-4 rounded border-slate-300 text-emerald-600"
          />
          <span>
            必需项目
            <span className="block text-xs leading-5 text-slate-500">参与父项目进度汇总</span>
          </span>
        </label>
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
