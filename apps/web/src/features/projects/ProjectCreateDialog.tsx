import { useEffect, useMemo, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "react-router-dom";

import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { Alert, LoadingState } from "../../shared/ui/states";
import { inputClass, selectClass, textareaClass } from "../../shared/ui/styles";
import { useAuth } from "../auth/AuthProvider";
import {
  createProjectFromTemplate,
  listTemplates,
  type TemplateSummary,
} from "../templates/api";
import {
  createGoal,
  createProject,
  createStage,
  createTask,
  listProjects,
  updateProject,
  type CreateProjectInput,
  type ProjectType,
} from "./api";
import { projectTypeLabels } from "./labels";

export type ProjectCreateMode = "template" | "guided" | "blank";

interface GuidedTaskBlueprint {
  title: string;
  notes: string;
  estimatedMinutes: number;
  dependsOn: number[];
}

interface GuidedBlueprint {
  stage: { name: string; description: string };
  goal: {
    title: string;
    description: string;
    criterionType: "checklist" | "artifact";
    checklistItems: Array<{ title: string; isRequired: boolean; weight: number }>;
  };
  tasks: GuidedTaskBlueprint[];
}

const checklistItem = (title: string) => ({ title, isRequired: true, weight: 1 });

function blueprintFor(projectType: ProjectType): GuidedBlueprint {
  if (projectType === "exam") {
    return {
      stage: {
        name: "基础学习",
        description: "按考试大纲完成第一轮学习与练习。",
      },
      goal: {
        title: "完成考试一轮准备",
        description: "逐项完成清单；所有必需项完成后确认达成。",
        criterionType: "checklist",
        checklistItems: [
          checklistItem("完成大纲梳理"),
          checklistItem("完成基础学习"),
          checklistItem("完成第一套真题"),
        ],
      },
      tasks: [
        {
          title: "梳理考试大纲",
          notes: "列出考试范围、题型和时间安排。",
          estimatedMinutes: 60,
          dependsOn: [],
        },
        {
          title: "完成基础学习",
          notes: "完成第一轮教材/课程学习并整理笔记。",
          estimatedMinutes: 120,
          dependsOn: [0],
        },
        {
          title: "完成第一套真题",
          notes: "限时完成并记录错题。",
          estimatedMinutes: 120,
          dependsOn: [1],
        },
      ],
    };
  }

  if (projectType === "skill") {
    return {
      stage: {
        name: "入门与练习",
        description: "先建立概念，再用一次实践检验理解。",
      },
      goal: {
        title: "完成技能入门",
        description: "把产出物清单逐项完成，形成可以回看的作品或笔记。",
        criterionType: "artifact",
        checklistItems: [checklistItem("学习核心概念"), checklistItem("完成一次实践练习")],
      },
      tasks: [
        {
          title: "学习核心概念",
          notes: "记录关键概念、常见误区与示例。",
          estimatedMinutes: 45,
          dependsOn: [],
        },
        {
          title: "完成一次实践练习",
          notes: "把学到的内容实际做一遍。",
          estimatedMinutes: 60,
          dependsOn: [0],
        },
        {
          title: "整理练习笔记",
          notes: "保存练习过程与下一步改进点。",
          estimatedMinutes: 20,
          dependsOn: [1],
        },
      ],
    };
  }

  // short_term 与 other 共用通用起步结构。
  return {
    stage: {
      name: projectType === "short_term" ? "主题冲刺" : "启动阶段",
      description: "先明确范围，再完成一次学习和一次总结。",
    },
    goal: {
      title: projectType === "short_term" ? "完成主题学习" : "完成项目启动",
      description: "用清单记录完成情况；可以在之后改成数量或其他标准。",
      criterionType: "checklist",
      checklistItems: [
        checklistItem("收集主题资料"),
        checklistItem("完成主题学习"),
        checklistItem("输出学习总结"),
      ],
    },
    tasks: [
      {
        title: "收集主题资料",
        notes: "列出资料来源与最核心的几项内容。",
        estimatedMinutes: 30,
        dependsOn: [],
      },
      {
        title: "完成主题学习",
        notes: "集中完成主题内容并记录疑问。",
        estimatedMinutes: 90,
        dependsOn: [0],
      },
      {
        title: "输出学习总结",
        notes: "用自己的话写下关键收获与后续问题。",
        estimatedMinutes: 30,
        dependsOn: [1],
      },
    ],
  };
}

function templateLabel(template: TemplateSummary): string {
  return `${template.name}（${template.isBuiltin ? "内置" : "我的"} · v${template.currentVersion}）`;
}

export function ProjectCreateDialog({
  open,
  onClose,
  initialMode = "blank",
  initialTemplateId,
  fixedParentProjectId,
}: {
  open: boolean;
  onClose: () => void;
  initialMode?: ProjectCreateMode;
  initialTemplateId?: string;
  fixedParentProjectId?: string | null;
}) {
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const { currentLearningDate } = useAuth();
  const [mode, setMode] = useState<ProjectCreateMode>(initialMode);
  const [templateId, setTemplateId] = useState(initialTemplateId ?? "");
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [projectType, setProjectType] = useState<ProjectType>("other");
  const [parentProjectId, setParentProjectId] = useState("");
  const [startDate, setStartDate] = useState("");
  const [dueDate, setDueDate] = useState("");
  const [error, setError] = useState<string | null>(null);

  const templatesQuery = useQuery({
    queryKey: ["templates"],
    queryFn: listTemplates,
    enabled: open,
  });
  const projectsQuery = useQuery({
    queryKey: ["projects"],
    queryFn: () => listProjects(),
    enabled: open && !fixedParentProjectId,
  });

  const templates = templatesQuery.data ?? [];
  const requestedTemplateId = templateId || initialTemplateId || "";
  const selectedTemplate =
    templates.find((template) => template.id === requestedTemplateId) ?? templates[0] ?? null;
  const blueprint = useMemo(() => blueprintFor(projectType), [projectType]);

  const mutation = useMutation({
    mutationFn: async (): Promise<string> => {
      if (mode === "template") {
        if (!selectedTemplate) {
          throw new Error("请选择一个模板。");
        }
        const detail = await createProjectFromTemplate({
          templateId: selectedTemplate.id,
          name: name.trim(),
          projectType: selectedTemplate.projectType,
          description: description.trim() || undefined,
          startDate: startDate || null,
          dueDate: dueDate || null,
        });
        if (fixedParentProjectId) {
          await updateProject(detail.project.id, { parentProjectId: fixedParentProjectId });
        }
        return detail.project.id;
      }

      const created = await createProject({
        name: name.trim(),
        description: description.trim() || undefined,
        projectType,
        parentProjectId: fixedParentProjectId ?? (parentProjectId || null),
      } satisfies CreateProjectInput);

      if (mode === "guided") {
        const stage = await createStage(created.id, {
          name: blueprint.stage.name,
          description: blueprint.stage.description,
        });
        const goal = await createGoal(created.id, {
          title: blueprint.goal.title,
          description: blueprint.goal.description,
          criterionType: blueprint.goal.criterionType,
          stageId: stage.id,
          checklistItems: blueprint.goal.checklistItems,
        });
        const taskIds: string[] = [];
        for (const task of blueprint.tasks) {
          const createdTask = await createTask(created.id, {
            title: task.title,
            notes: task.notes,
            goalId: goal.id,
            estimatedMinutes: task.estimatedMinutes,
            bufferMinutes: 0,
            dependsOnTaskIds: task.dependsOn
              .map((index) => taskIds[index])
              .filter((taskId): taskId is string => Boolean(taskId)),
          });
          taskIds.push(createdTask.id);
        }
      }

      return created.id;
    },
    onSuccess: async (projectId) => {
      setError(null);
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
      ]);
      onClose();
      navigate(`/projects/${projectId}`);
    },
  });

  useEffect(() => {
    if (!open) return;
    setMode(initialTemplateId ? "template" : initialMode);
    setTemplateId(initialTemplateId ?? "");
    setName("");
    setDescription("");
    setProjectType("other");
    setParentProjectId("");
    setStartDate(currentLearningDate ?? "");
    setDueDate("");
    setError(null);
    mutation.reset();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [initialMode, initialTemplateId, open, currentLearningDate]);

  function switchMode(next: ProjectCreateMode) {
    setMode(next);
    setError(null);
    mutation.reset();
  }

  function handleSubmit() {
    const trimmedName = name.trim();
    if (!trimmedName) {
      setError("项目名称不能为空。");
      return;
    }
    if (trimmedName.length > 120) {
      setError("项目名称最多 120 个字符。");
      return;
    }
    if (description.trim().length > 5000) {
      setError("描述最多 5000 个字符。");
      return;
    }
    if (mode === "template" && !selectedTemplate) {
      setError("请选择一个模板。");
      return;
    }
    if (mode === "template" && startDate && dueDate && dueDate < startDate) {
      setError("截止日期不能早于开始日期。");
      return;
    }
    setError(null);
    mutation.mutate();
  }

  const descriptionText = {
    template: "套用内置或自己的模板，一次性生成阶段、目标、任务骨架与相对日期。",
    guided: "用静态规则生成一小套起步结构，不调用 AI；创建后可继续修改。",
    blank: "只创建项目，稍后自己添加阶段、目标与任务。",
  }[mode];

  return (
    <FormModal
      open={open}
      title="新建项目"
      description={descriptionText}
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel={mode === "guided" ? "创建并应用引导" : mode === "template" ? "从模板创建" : "创建项目"}
      pending={mutation.isPending}
      error={error ?? (mutation.isError ? errorMessage(mutation.error) : null)}
    >
      <div className="flex flex-wrap gap-2" role="tablist" aria-label="项目创建方式">
        {(
          [
            ["template", "从模板开始"],
            ["guided", "按规则引导"],
            ["blank", "空白项目"],
          ] as Array<[ProjectCreateMode, string]>
        ).map(([value, label]) => (
          <button
            key={value}
            type="button"
            role="tab"
            aria-selected={mode === value}
            disabled={mutation.isPending}
            onClick={() => switchMode(value)}
            className={
              mode === value
                ? "rounded-full bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
                : "rounded-full border border-slate-300 bg-white px-3 py-1.5 text-xs font-medium text-slate-600 hover:bg-slate-50"
            }
          >
            {label}
          </button>
        ))}
      </div>

      {fixedParentProjectId ? (
        <p className="rounded-xl border border-sky-100 bg-sky-50 px-3 py-2 text-xs leading-5 text-sky-800">
          将创建为当前项目的子项目。阶段、目标与任务仍归属于这个新项目。
        </p>
      ) : null}

      {mode === "template" ? (
        <div className="space-y-4">
          <div>
            <label htmlFor="project-create-template" className="mb-1.5 block text-sm font-medium text-slate-700">
              模板
            </label>
            {templatesQuery.isPending ? (
              <LoadingState label="加载模板…" />
            ) : templatesQuery.isError ? (
              <Alert>{errorMessage(templatesQuery.error)}</Alert>
            ) : templates.length === 0 ? (
              <Alert tone="info">还没有可用模板，请先到模板页创建。</Alert>
            ) : (
              <select
                id="project-create-template"
                value={selectedTemplate?.id ?? ""}
                onChange={(event) => setTemplateId(event.target.value)}
                className={selectClass}
              >
                {templates.map((template) => (
                  <option key={template.id} value={template.id}>
                    {templateLabel(template)}
                  </option>
                ))}
              </select>
            )}
            {selectedTemplate ? (
              <p className="mt-1.5 text-xs leading-5 text-slate-500">
                类型：{projectTypeLabels[selectedTemplate.projectType]} · 当前 v{selectedTemplate.currentVersion}
                {selectedTemplate.description ? ` · ${selectedTemplate.description}` : ""}
              </p>
            ) : null}
          </div>
          <input
            aria-label="项目名称"
            value={name}
            onChange={(event) => setName(event.target.value)}
            maxLength={120}
            placeholder="项目名称（必填）"
            required
            className={inputClass}
          />
          <textarea
            aria-label="项目描述"
            value={description}
            onChange={(event) => setDescription(event.target.value)}
            maxLength={5000}
            rows={2}
            placeholder="描述（可选）"
            className={textareaClass}
          />
          <div className="grid gap-4 sm:grid-cols-2">
            <div>
              <label htmlFor="project-create-start" className="mb-1.5 block text-sm font-medium text-slate-700">
                开始日期（可选）
              </label>
              <input
                id="project-create-start"
                type="date"
                value={startDate}
                onChange={(event) => setStartDate(event.target.value)}
                className={inputClass}
              />
              <p className="mt-1 text-xs text-slate-500">模板中的相对日期以这一天为基准。</p>
            </div>
            <div>
              <label htmlFor="project-create-due" className="mb-1.5 block text-sm font-medium text-slate-700">
                截止日期（可选）
              </label>
              <input
                id="project-create-due"
                type="date"
                value={dueDate}
                onChange={(event) => setDueDate(event.target.value)}
                className={inputClass}
              />
            </div>
          </div>
        </div>
      ) : (
        <div className="space-y-4">
          <div>
            <label htmlFor="project-create-name" className="mb-1.5 block text-sm font-medium text-slate-700">
              项目名称
            </label>
            <input
              id="project-create-name"
              value={name}
              onChange={(event) => setName(event.target.value)}
              maxLength={120}
              placeholder="例如：考研数学 · 基础阶段"
              required
              className={inputClass}
            />
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div>
              <label htmlFor="project-create-type" className="mb-1.5 block text-sm font-medium text-slate-700">
                项目类型
              </label>
              <select
                id="project-create-type"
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
            {!fixedParentProjectId ? (
              <div>
                <label htmlFor="project-create-parent" className="mb-1.5 block text-sm font-medium text-slate-700">
                  父项目（可选）
                </label>
                <select
                  id="project-create-parent"
                  value={parentProjectId}
                  onChange={(event) => setParentProjectId(event.target.value)}
                  className={selectClass}
                  disabled={projectsQuery.isPending}
                >
                  <option value="">无（顶层项目）</option>
                  {(projectsQuery.data ?? []).map((project) => (
                    <option key={project.id} value={project.id}>
                      {project.name}
                    </option>
                  ))}
                </select>
              </div>
            ) : null}
          </div>
          <div>
            <label htmlFor="project-create-description" className="mb-1.5 block text-sm font-medium text-slate-700">
              描述（可选）
            </label>
            <textarea
              id="project-create-description"
              value={description}
              onChange={(event) => setDescription(event.target.value)}
              maxLength={5000}
              rows={2}
              placeholder="这段学习要解决什么问题？"
              className={textareaClass}
            />
          </div>
          {mode === "guided" ? (
            <section className="rounded-xl border border-slate-200 bg-slate-50 px-4 py-3">
              <p className="text-sm font-medium text-slate-800">将自动创建以下起步结构</p>
              <p className="mt-1 text-xs text-slate-500">
                阶段：{blueprint.stage.name} · 目标：{blueprint.goal.title} · {blueprint.tasks.length} 个任务
              </p>
              <ul className="mt-2 list-inside list-disc space-y-1 text-xs leading-5 text-slate-600">
                {blueprint.tasks.map((task) => (
                  <li key={task.title}>{task.title}</li>
                ))}
              </ul>
              <p className="mt-2 text-xs text-slate-500">
                引导只生成结构骨架，不会创建记录、档案或知识库内容。
              </p>
            </section>
          ) : null}
        </div>
      )}
    </FormModal>
  );
}
