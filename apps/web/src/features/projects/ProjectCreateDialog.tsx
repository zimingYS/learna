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
  type UpdateProjectInput,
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

function deriveProjectName(outcome: string): string {
  return outcome.replace(/\s+/g, " ").trim().slice(0, 60);
}

const modeOptions: Array<[ProjectCreateMode, string, string]> = [
  ["blank", "直接开始", "只建项目，可顺手加一个下一步"],
  ["guided", "规则起步结构", "生成阶段、目标和 3 个起步任务"],
  ["template", "套用模板", "复制已有模板的结构与日期"],
];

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
  const [outcome, setOutcome] = useState("");
  const [currentLevel, setCurrentLevel] = useState("");
  const [weeklyHours, setWeeklyHours] = useState("");
  const [firstStepTitle, setFirstStepTitle] = useState("");
  const [firstStepMinutes, setFirstStepMinutes] = useState("30");
  const [moreOpen, setMoreOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const templatesQuery = useQuery({
    queryKey: ["templates"],
    queryFn: listTemplates,
    enabled: open && (mode === "template" || moreOpen),
  });
  const projectsQuery = useQuery({
    queryKey: ["projects"],
    queryFn: () => listProjects(),
    enabled: open && moreOpen && mode !== "template" && !fixedParentProjectId,
  });

  const templates = templatesQuery.data ?? [];
  const requestedTemplateId = templateId || initialTemplateId || "";
  const selectedTemplate =
    templates.find((template) => template.id === requestedTemplateId) ?? templates[0] ?? null;
  const blueprint = useMemo(() => blueprintFor(projectType), [projectType]);

  const parsedWeeklyMinutes = useMemo(() => {
    if (!weeklyHours.trim()) return null;
    const hours = Number(weeklyHours);
    if (!Number.isFinite(hours) || hours <= 0 || hours > 168) return null;
    return Math.max(1, Math.round(hours * 60));
  }, [weeklyHours]);

  const trimmedOutcome = outcome.trim();
  const trimmedLevel = currentLevel.trim();
  const resolvedName =
    name.trim() ||
    (mode === "template"
      ? (selectedTemplate?.name ?? "未命名项目")
      : deriveProjectName(trimmedOutcome) || "未命名项目");

  const mutation = useMutation({
    mutationFn: async (): Promise<string> => {
      const firstTitle = mode === "blank" ? firstStepTitle.trim() : "";
      const firstMinutes =
        firstTitle && firstStepMinutes.trim() ? Number(firstStepMinutes) : 30;

      if (mode === "template") {
        if (!selectedTemplate) {
          throw new Error("请选择一个模板。");
        }
        const detail = await createProjectFromTemplate({
          templateId: selectedTemplate.id,
          name: resolvedName,
          projectType: selectedTemplate.projectType,
          description: description.trim() || undefined,
          startDate: startDate || null,
          dueDate: dueDate || null,
        });
        const update: UpdateProjectInput = {};
        if (trimmedOutcome) update.outcome = trimmedOutcome;
        if (trimmedLevel) update.currentLevel = trimmedLevel;
        if (parsedWeeklyMinutes !== null) update.weeklyMinutes = parsedWeeklyMinutes;
        if (fixedParentProjectId) update.parentProjectId = fixedParentProjectId;
        if (Object.keys(update).length > 0) {
          await updateProject(detail.project.id, update);
        }
        return detail.project.id;
      }

      const created = await createProject({
        name: resolvedName,
        description: description.trim() || undefined,
        outcome: trimmedOutcome || undefined,
        currentLevel: trimmedLevel || undefined,
        weeklyMinutes: parsedWeeklyMinutes,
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

      if (firstTitle) {
        await createTask(created.id, {
          title: firstTitle,
          notes: "",
          estimatedMinutes: firstMinutes,
          bufferMinutes: 0,
        });
      }

      return created.id;
    },
    onSuccess: async (projectId) => {
      setError(null);
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["project"] }),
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
    setOutcome("");
    setCurrentLevel("");
    setWeeklyHours("");
    setFirstStepTitle("");
    setFirstStepMinutes("30");
    setMoreOpen(
      Boolean(initialTemplateId) || initialMode === "template" || initialMode === "guided",
    );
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
    const effectiveName =
      trimmedName ||
      (mode === "template"
        ? (selectedTemplate?.name ?? "未命名项目")
        : deriveProjectName(outcome.trim()) || "未命名项目");

    if (effectiveName.length > 120) {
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
    if (weeklyHours.trim()) {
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
    if (mode === "blank" && firstStepTitle.trim()) {
      if (firstStepTitle.trim().length > 200) {
        setError("第一步标题最多 200 个字符。");
        return;
      }
      if (firstStepMinutes.trim()) {
        const minutes = Number(firstStepMinutes);
        if (!Number.isInteger(minutes) || minutes < 1 || minutes > 1440) {
          setError("第一步预计用时需为 1–1440 分钟的整数。");
          return;
        }
      }
    }
    if (mode === "template" && !selectedTemplate) {
      setError("请选择一个模板。");
      return;
    }
    if (startDate && dueDate && dueDate < startDate) {
      setError("截止日期不能早于开始日期。");
      return;
    }
    setError(null);
    mutation.mutate();
  }

  const descriptionText = {
    template: "先补上目标成果与每周时间，再套用模板结构；模板与日期在下方「更多设置」中调整。",
    guided: "先记录结果、现状与时间，再用静态规则生成一小套起步结构，不调用 AI。",
    blank: "先说清想得到的成果、现在能独立做到哪一步、每周能投入多少；其余设置可以稍后补。",
  }[mode];

  const submitLabel =
    mode === "guided"
      ? "创建并生成起步结构"
      : mode === "template"
        ? "从模板创建"
        : "创建项目";

  return (
    <FormModal
      open={open}
      title="新建项目"
      description={descriptionText}
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel={submitLabel}
      pending={mutation.isPending}
      error={error ?? (mutation.isError ? errorMessage(mutation.error) : null)}
    >
      <div className="space-y-4">
        {fixedParentProjectId ? (
          <p className="rounded-xl border border-sky-100 bg-sky-50 px-3 py-2 text-xs leading-5 text-sky-800">
            将创建为当前项目的子项目。阶段、目标与任务仍归属于这个新项目。
          </p>
        ) : null}

        <div>
          <label htmlFor="project-create-outcome" className="mb-1.5 block text-sm font-medium text-slate-700">
            想得到的成果
            <span className="ml-1 font-normal text-slate-400">（可选）</span>
          </label>
          <textarea
            id="project-create-outcome"
            value={outcome}
            onChange={(event) => setOutcome(event.target.value)}
            maxLength={1000}
            rows={2}
            placeholder="例如：一年内能独立交付一个 Web 产品"
            className={textareaClass}
          />
          <p className="mt-1 text-xs leading-5 text-slate-500">
            写下完成后能做成什么；会显示在项目首页，之后可以再调整。
          </p>
        </div>

        <div className="grid gap-4 sm:grid-cols-[minmax(0,1fr)_11rem]">
          <div>
            <label htmlFor="project-create-level" className="mb-1.5 block text-sm font-medium text-slate-700">
              现在能独立做到哪一步？
              <span className="ml-1 font-normal text-slate-400">（可选）</span>
            </label>
            <textarea
              id="project-create-level"
              value={currentLevel}
              onChange={(event) => setCurrentLevel(event.target.value)}
              maxLength={1000}
              rows={2}
              placeholder="例如：能写页面和组件，但还没独立上线过项目"
              className={textareaClass}
            />
          </div>
          <div>
            <label htmlFor="project-create-weekly" className="mb-1.5 block text-sm font-medium text-slate-700">
              每周能投入
            </label>
            <div className="relative">
              <input
                id="project-create-weekly"
                type="number"
                min={0.5}
                max={168}
                step={0.5}
                inputMode="decimal"
                value={weeklyHours}
                onChange={(event) => setWeeklyHours(event.target.value)}
                placeholder="例如 5"
                aria-describedby="project-create-weekly-hint"
                className={`${inputClass} pr-12`}
              />
              <span className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-xs text-slate-400">
                小时/周
              </span>
            </div>
            <p id="project-create-weekly-hint" className="mt-1 text-xs leading-5 text-slate-500">
              {parsedWeeklyMinutes === null
                ? "可先留空，稍后在项目设置里填写。"
                : `约 ${parsedWeeklyMinutes} 分钟/周，可稍后调整。`}
            </p>
          </div>
        </div>

        {mode === "blank" ? (
          <fieldset className="rounded-xl border border-slate-200 bg-slate-50/70 p-4">
            <legend className="px-1 text-sm font-medium text-slate-800">先定一个下一步（可选）</legend>
            <div className="grid gap-3 sm:grid-cols-[minmax(0,1fr)_8.5rem]">
              <div>
                <label htmlFor="project-create-first-step" className="mb-1.5 block text-xs font-medium text-slate-600">
                  第一步做什么
                </label>
                <input
                  id="project-create-first-step"
                  value={firstStepTitle}
                  onChange={(event) => setFirstStepTitle(event.target.value)}
                  maxLength={200}
                  placeholder="例如：用 React 写一个计数器并跑起来"
                  className={inputClass}
                />
              </div>
              <div>
                <label htmlFor="project-create-first-minutes" className="mb-1.5 block text-xs font-medium text-slate-600">
                  预计用时（分钟）
                </label>
                <input
                  id="project-create-first-minutes"
                  type="number"
                  min={1}
                  max={1440}
                  step={1}
                  value={firstStepMinutes}
                  onChange={(event) => setFirstStepMinutes(event.target.value)}
                  className={inputClass}
                />
              </div>
            </div>
            <p className="mt-2 text-xs leading-5 text-slate-500">
              创建后它会出现在项目的「下一步」中，可以加入今日计划，也可以先查看项目、稍后安排。
            </p>
          </fieldset>
        ) : null}

        {mode === "guided" ? (
          <p className="rounded-xl border border-slate-200 bg-slate-50 px-3 py-2 text-xs leading-5 text-slate-600">
            下一步会在创建项目时自动生成阶段、目标和 3 个起步任务，可在「更多设置」中切换创建方式。
          </p>
        ) : null}

        <div className="rounded-xl border border-slate-200 bg-white">
          <button
            type="button"
            aria-expanded={moreOpen}
            aria-controls="project-create-more"
            onClick={() => setMoreOpen((value) => !value)}
            className="flex w-full items-center justify-between gap-3 rounded-xl px-4 py-3 text-left transition-colors hover:bg-slate-50"
          >
            <span>
              <span className="block text-sm font-medium text-slate-800">更多设置</span>
              <span className="block text-xs leading-5 text-slate-500">
                项目名称、创建方式、模板、日期、类型与父项目
              </span>
            </span>
            <span aria-hidden="true" className="shrink-0 text-xs font-medium text-emerald-700">
              {moreOpen ? "收起" : "展开"}
            </span>
          </button>

          {moreOpen ? (
            <div id="project-create-more" className="space-y-4 border-t border-slate-200 px-4 py-4">
              <div>
                <p className="mb-2 text-xs font-medium text-slate-600">创建方式</p>
                <div role="group" aria-label="创建方式" className="grid gap-2 sm:grid-cols-3">
                  {modeOptions.map(([value, label, hint]) => (
                    <button
                      key={value}
                      type="button"
                      aria-pressed={mode === value}
                      disabled={mutation.isPending}
                      onClick={() => switchMode(value)}
                      className={[
                        "rounded-xl border px-3 py-2.5 text-left transition-colors disabled:cursor-not-allowed disabled:opacity-60",
                        mode === value
                          ? "border-emerald-600 bg-emerald-50 text-emerald-900"
                          : "border-slate-200 bg-white text-slate-700 hover:bg-slate-50",
                      ].join(" ")}
                    >
                      <span className="block text-xs font-medium">{label}</span>
                      <span className="mt-0.5 block text-[11px] leading-4 text-slate-500">{hint}</span>
                    </button>
                  ))}
                </div>
              </div>

              {mode === "template" ? (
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
                    <>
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
                      {selectedTemplate ? (
                        <p className="mt-1.5 text-xs leading-5 text-slate-500">
                          类型：{projectTypeLabels[selectedTemplate.projectType]} · 当前 v
                          {selectedTemplate.currentVersion}
                          {selectedTemplate.description ? ` · ${selectedTemplate.description}` : ""}
                        </p>
                      ) : null}
                    </>
                  )}
                </div>
              ) : null}

              <div>
                <label htmlFor="project-create-name" className="mb-1.5 block text-sm font-medium text-slate-700">
                  项目名称
                  <span className="ml-1 font-normal text-slate-400">（可选）</span>
                </label>
                <input
                  id="project-create-name"
                  value={name}
                  onChange={(event) => setName(event.target.value)}
                  maxLength={120}
                  placeholder={
                    mode === "template"
                      ? "留空则使用模板名称"
                      : "留空则使用目标成果；都没有时为「未命名项目」"
                  }
                  className={inputClass}
                />
                <p className="mt-1 text-xs leading-5 text-slate-500">
                  {mode === "template"
                    ? "也可以给这次学习起一个自己的名字。"
                    : "如果已写下目标成果，可以留空；建议保持简短。"}
                </p>
              </div>

              {mode !== "template" ? (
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
                        父项目
                        <span className="ml-1 font-normal text-slate-400">（可选）</span>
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
              ) : null}

              <div>
                <label htmlFor="project-create-description" className="mb-1.5 block text-sm font-medium text-slate-700">
                  描述
                  <span className="ml-1 font-normal text-slate-400">（可选）</span>
                </label>
                <textarea
                  id="project-create-description"
                  value={description}
                  onChange={(event) => setDescription(event.target.value)}
                  maxLength={5000}
                  rows={2}
                  placeholder="还有什么需要特别记住的背景吗？"
                  className={textareaClass}
                />
              </div>

              <div className="grid gap-4 sm:grid-cols-2">
                <div>
                  <label htmlFor="project-create-start" className="mb-1.5 block text-sm font-medium text-slate-700">
                    开始日期
                  </label>
                  <input
                    id="project-create-start"
                    type="date"
                    value={startDate}
                    onChange={(event) => setStartDate(event.target.value)}
                    className={inputClass}
                  />
                  {mode === "template" ? (
                    <p className="mt-1 text-xs text-slate-500">模板中的相对日期以这一天为基准。</p>
                  ) : null}
                </div>
                <div>
                  <label htmlFor="project-create-due" className="mb-1.5 block text-sm font-medium text-slate-700">
                    截止日期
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

              {mode === "guided" ? (
                <section className="rounded-xl border border-slate-200 bg-slate-50 px-4 py-3">
                  <p className="text-sm font-medium text-slate-800">将自动创建以下起步结构</p>
                  <p className="mt-1 text-xs text-slate-500">
                    阶段：{blueprint.stage.name} · 目标：{blueprint.goal.title} ·{" "}
                    {blueprint.tasks.length} 个任务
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
          ) : null}
        </div>
      </div>
    </FormModal>
  );
}
