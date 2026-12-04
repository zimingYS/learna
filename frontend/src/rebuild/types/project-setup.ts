export type ProjectSetupStep =
  | "outcome"
  | "planning"
  | "stage-goals"
  | "tasks"
  | "first-schedule";

export type ProjectSetupStage = ProjectSetupStep | "completed";

export interface ProjectSetupProgress {
  projectId: string;
  currentStep: ProjectSetupStage;
  completedSteps: ProjectSetupStep[];
  skippedSteps: ProjectSetupStep[];
  draftUpdatedAt: string;
}

export interface ProjectSetupStepMeta {
  id: ProjectSetupStep;
  label: string;
  title: string;
  description: string;
}

export const PROJECT_SETUP_STEPS: ProjectSetupStepMeta[] = [
  {
    id: "outcome",
    label: "最终成果",
    title: "项目最终成果",
    description: "先确定最终方向，具体学习过程可以稍后规划。",
  },
  {
    id: "planning",
    label: "阶段规划",
    title: "阶段规划",
    description: "你可以让 AI 帮助搭建学习路线，也可以完全自主规划。",
  },
  {
    id: "stage-goals",
    label: "阶段目标",
    title: "当前阶段目标",
    description: "先聚焦当前阶段，设定具体的学习目标与完成条件。",
  },
  {
    id: "tasks",
    label: "任务拆解",
    title: "任务拆解",
    description: "把阶段目标拆解为可执行的学习任务。",
  },
  {
    id: "first-schedule",
    label: "第一次学习",
    title: "第一次学习",
    description: "从刚创建的任务中选择一项，安排第一次学习。",
  },
];

export const PROJECT_SETUP_STORAGE_PREFIX = "learna:project-setup:";

export function projectSetupStorageKey(projectId: string): string {
  return `${PROJECT_SETUP_STORAGE_PREFIX}${projectId}`;
}

export function isProjectSetupStep(value: unknown): value is ProjectSetupStep {
  return (
    typeof value === "string" &&
    PROJECT_SETUP_STEPS.some((step) => step.id === value)
  );
}

export function setupStepIndex(step: ProjectSetupStage): number {
  if (step === "completed") return PROJECT_SETUP_STEPS.length;
  return PROJECT_SETUP_STEPS.findIndex((item) => item.id === step);
}