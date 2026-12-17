import type { CriterionType, GoalProgress, ProjectType } from "./api";

export const projectTypeLabels: Record<ProjectType, string> = {
  exam: "考试/证书备考",
  skill: "技能学习",
  short_term: "短期主题学习",
  other: "其他",
};

export const criterionTypeLabels: Record<CriterionType, string> = {
  checklist: "清单完成",
  quantity: "数量目标",
  exam: "考试结果",
  artifact: "产出物清单",
  mastery: "掌握度（后续接入）",
  ai_judgment: "AI 判定（后续接入）",
};

export const criterionTypeHelp: Record<CriterionType, string> = {
  checklist: "必需子目标、必需任务和必需清单项全部完成才达成。",
  quantity: "按当前值 / 目标值计算，进度 = 当前值 ÷ 目标值。",
  exam: "以最近一次考试结果为准：通过即达成。",
  artifact: "按必需产出物清单项的完成比例计算。",
  mastery: "V0.2 只保留结构，进度显示为未知且不能确认完成。",
  ai_judgment: "V0.2 只保留结构，进度显示为未知且不能确认完成。",
};

export function formatPercent(percent: number | null | undefined): string {
  if (percent == null || !Number.isFinite(percent)) return "未知";
  return `${Math.round(percent)}%`;
}

export function priorityLabel(priority: number | null | undefined): string {
  return priority == null ? "未设置" : `P${priority}`;
}

export function effectivePriorityLabel(
  effective: number,
  explicit: number | null | undefined,
): string {
  return explicit == null ? `继承 P${effective}` : `P${explicit}`;
}

export function progressCountText(progress: GoalProgress): string {
  if (progress.total != null) {
    return `${progress.done ?? 0} / ${progress.total}`;
  }
  const unknown = progress.totalCount - progress.computableCount;
  if (unknown > 0 && progress.computableCount === 0) return "标准尚未接入";
  return `${progress.computableCount} 项可计算`;
}

export function progressSummary(progress: GoalProgress): string {
  if (progress.percent == null) {
    if (progress.totalCount > 0 && progress.computableCount === 0) {
      return "进度未知（后续版本接入）";
    }
    return "进度未知";
  }
  const base = `${formatPercent(progress.percent)} · ${progressCountText(progress)}`;
  const unknown = progress.totalCount - progress.computableCount;
  return unknown > 0 ? `${base}（另有 ${unknown} 项标准待接入）` : base;
}

export function quantitySummary(
  current: number | null | undefined,
  target: number | null | undefined,
  unit: string | null | undefined,
): string {
  return `${current ?? 0} / ${target ?? 0}${unit ? ` ${unit}` : ""}`;
}
