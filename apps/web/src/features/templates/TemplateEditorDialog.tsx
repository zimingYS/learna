import { useEffect, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal, Modal } from "../../shared/ui/Modal";
import {
  inputClass,
  secondaryButtonClass,
  selectClass,
  textareaClass,
} from "../../shared/ui/styles";
import { projectTypeLabels } from "../projects/labels";
import type { ProjectType } from "../projects/api";
import {
  createTemplate,
  updateTemplate,
  type TemplateDetail,
  type TemplateSnapshot,
} from "./api";

function starterSnapshot(): string {
  const snapshot: TemplateSnapshot = {
    schemaVersion: 1,
    stages: [
      {
        ref: "stage-1",
        name: "阶段 1",
        description: "",
        priority: null,
        startOffsetDays: 0,
        dueOffsetDays: 7,
        isRequired: true,
        weight: 1,
        position: 0,
      },
    ],
    goals: [
      {
        ref: "goal-1",
        stageRef: "stage-1",
        parentRef: null,
        title: "目标 1",
        description: "",
        criterionType: "checklist",
        priority: null,
        dueOffsetDays: null,
        isRequired: true,
        weight: 1,
        targetValue: null,
        unit: null,
        checklistItems: [],
      },
    ],
    tasks: [
      {
        ref: "task-1",
        goalRef: "goal-1",
        title: "第一个任务",
        notes: "",
        priority: null,
        estimatedMinutes: null,
        bufferMinutes: 0,
        isRequired: true,
        weight: 1,
        dependsOnRefs: [],
      },
    ],
  };
  return JSON.stringify(snapshot, null, 2);
}

function parseSnapshotText(text: string): TemplateSnapshot {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    throw new Error("模板结构不是合法的 JSON，请检查逗号、引号和括号。");
  }
  if (!raw || typeof raw !== "object") {
    throw new Error("模板结构必须是一个 JSON 对象。");
  }
  const record = raw as Record<string, unknown>;
  if (record.schemaVersion !== 1) {
    throw new Error("模板结构的 schemaVersion 必须为 1。");
  }
  for (const key of ["stages", "goals", "tasks"] as const) {
    if (!Array.isArray(record[key])) {
      throw new Error(`模板结构缺少数组字段 ${key}。`);
    }
  }
  return raw as TemplateSnapshot;
}

export function TemplateEditorDialog({
  open,
  template,
  sourceProjectId,
  sourceProjectName,
  readOnly = false,
  onClose,
  onSaved,
}: {
  open: boolean;
  template?: TemplateDetail | null;
  sourceProjectId?: string | null;
  sourceProjectName?: string | null;
  readOnly?: boolean;
  onClose: () => void;
  onSaved?: (detail: TemplateDetail) => void;
}) {
  const queryClient = useQueryClient();
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [projectType, setProjectType] = useState<ProjectType>("other");
  const [snapshotText, setSnapshotText] = useState("");
  const [error, setError] = useState<string | null>(null);

  const fromProject = Boolean(sourceProjectId);
  const canEditSnapshot = !readOnly && !fromProject;

  useEffect(() => {
    if (!open) return;
    setName(template?.name ?? (sourceProjectName ? `${sourceProjectName} 模板` : ""));
    setDescription(template?.description ?? "");
    setProjectType(template?.projectType ?? "other");
    setSnapshotText(
      template ? JSON.stringify(template.snapshot, null, 2) : starterSnapshot(),
    );
    setError(null);
  }, [open, sourceProjectName, template]);

  const mutation = useMutation({
    mutationFn: async (): Promise<TemplateDetail> => {
      const trimmedName = name.trim();
      if (!trimmedName) throw new Error("模板名称不能为空。");
      if (trimmedName.length > 120) throw new Error("模板名称最多 120 个字符。");
      if (description.trim().length > 2000) throw new Error("模板说明最多 2000 个字符。");

      if (template) {
        return updateTemplate(template.id, {
          name: trimmedName,
          description: description.trim(),
          projectType,
          snapshot: parseSnapshotText(snapshotText),
        });
      }
      if (sourceProjectId) {
        return createTemplate({
          name: trimmedName,
          description: description.trim(),
          sourceProjectId,
        });
      }
      return createTemplate({
        name: trimmedName,
        description: description.trim(),
        projectType,
        snapshot: parseSnapshotText(snapshotText),
      });
    },
    onSuccess: async (detail) => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["templates"] }),
        queryClient.invalidateQueries({ queryKey: ["template", detail.id] }),
      ]);
      setError(null);
      onSaved?.(detail);
      onClose();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function handleSubmit() {
    setError(null);
    mutation.mutate();
  }

  if (readOnly) {
    if (!template) return null;
    return (
      <Modal
        open={open}
        title={template.name}
        description={
          template.isBuiltin
            ? "内置模板只读，可以直接使用或另存为项目。"
            : "模板详情。"
        }
        onClose={onClose}
        size="lg"
        footer={
          <button type="button" onClick={onClose} className={secondaryButtonClass}>
            关闭
          </button>
        }
      >
        <div className="space-y-3">
          <p className="text-sm text-slate-600">
            类型：{projectTypeLabels[template.projectType]} · 当前 v{template.currentVersion} ·{" "}
            {template.isBuiltin ? "内置模板" : "我的模板"}
          </p>
          {template.description ? (
            <p className="text-sm leading-6 text-slate-600">{template.description}</p>
          ) : null}
          <div>
            <p className="mb-1.5 text-xs font-medium text-slate-600">模板结构</p>
            <pre className="max-h-96 overflow-auto rounded-xl border border-slate-200 bg-slate-50 p-3 text-xs leading-5 text-slate-700">
              {JSON.stringify(template.snapshot, null, 2)}
            </pre>
          </div>
        </div>
      </Modal>
    );
  }

  return (
    <FormModal
      open={open}
      title={template ? "编辑模板" : fromProject ? "从项目另存为模板" : "新建模板"}
      description={
        fromProject
          ? "只复制阶段、目标、任务骨架与相对日期；不会复制记录、档案、知识库、成绩、进度或专注会话。保存后会生成新的模板版本。"
          : template
            ? "修改模板会生成新版本；已经创建的项目继续使用原来的快照，不会回溯变化。"
            : "模板用于快速开始新项目。当前版本使用 JSON 编辑结构，内置示例可以在此基础上增删改。"
      }
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel={template ? "保存为新版本" : fromProject ? "另存为模板" : "创建模板"}
      pending={mutation.isPending}
      error={error}
    >
      <div>
        <label htmlFor="template-name" className="mb-1.5 block text-sm font-medium text-slate-700">
          模板名称
        </label>
        <input
          id="template-name"
          value={name}
          onChange={(event) => setName(event.target.value)}
          maxLength={120}
          required
          className={inputClass}
        />
      </div>
      <div>
        <label htmlFor="template-description" className="mb-1.5 block text-sm font-medium text-slate-700">
          说明（可选）
        </label>
        <textarea
          id="template-description"
          value={description}
          onChange={(event) => setDescription(event.target.value)}
          maxLength={2000}
          rows={2}
          className={textareaClass}
        />
      </div>
      {!fromProject ? (
        <div>
          <label htmlFor="template-project-type" className="mb-1.5 block text-sm font-medium text-slate-700">
            项目类型
          </label>
          <select
            id="template-project-type"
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
      ) : null}
      {canEditSnapshot ? (
        <div>
          <label htmlFor="template-snapshot" className="mb-1.5 block text-sm font-medium text-slate-700">
            模板结构（JSON）
          </label>
          <textarea
            id="template-snapshot"
            value={snapshotText}
            onChange={(event) => setSnapshotText(event.target.value)}
            rows={14}
            spellCheck={false}
            className={`${textareaClass} font-mono text-xs leading-5`}
          />
          <p className="mt-1.5 text-xs leading-5 text-slate-500">
            schemaVersion 必须为 1。字段：stages（ref/name/description/priority/startOffsetDays/dueOffsetDays/isRequired/weight/position）、
            goals（ref/stageRef/parentRef/title/description/criterionType/priority/dueOffsetDays/isRequired/weight/targetValue/unit/checklistItems）、
            tasks（ref/goalRef/title/notes/priority/estimatedMinutes/bufferMinutes/isRequired/weight/dependsOnRefs）。
            日期偏移以项目开始日为基准，单位为天。
          </p>
        </div>
      ) : null}
      {template && template.versions.length > 0 ? (
        <p className="text-xs text-slate-500">
          历史版本：{template.versions.map((version) => `v${version.version}`).join("、")}
        </p>
      ) : null}
    </FormModal>
  );
}
