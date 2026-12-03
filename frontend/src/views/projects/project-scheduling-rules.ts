import type {
  CommitmentMetricType,
  CommitmentPeriodType,
  PriorityMarkerType,
  PriorityOverrideStatus,
  ProjectEventType,
  SchedulingConflict,
} from "../../api/projectScheduling";

export const PRIORITY_MARKER_LABELS: Record<PriorityMarkerType, string> = {
  this_week_focus: "本周重点",
  sprint: "冲刺项目",
  minimum_commitment: "保持最低投入",
  reduced_commitment: "降低投入",
  paused_commitment: "暂停投入",
};

export const PRIORITY_MARKER_HINTS: Record<PriorityMarkerType, string> = {
  this_week_focus: "本周优先安排该项目的任务",
  sprint: "短期集中投入，需注意与其他项目冲突",
  minimum_commitment: "只保证最低限度的学习投入",
  reduced_commitment: "主动降低该项目的资源倾向",
  paused_commitment: "暂停该项目的调度建议",
};

export const PRIORITY_STATUS_LABELS: Record<PriorityOverrideStatus, string> = {
  active: "生效中",
  expired: "已到期",
  cancelled: "已取消",
};

export const COMMITMENT_PERIOD_LABELS: Record<CommitmentPeriodType, string> = {
  daily: "每日",
  weekly: "每周",
  monthly: "每月",
};

export const COMMITMENT_METRIC_LABELS: Record<CommitmentMetricType, string> = {
  learning_days: "学习天数",
  learning_minutes: "学习时长（分钟）",
};

export const COMMITMENT_RISK_LABELS: Record<"met" | "on_track" | "at_risk", string> = {
  met: "已达标",
  on_track: "进行中",
  at_risk: "有风险",
};

export const PROJECT_EVENT_LABELS: Record<ProjectEventType, string> = {
  created: "创建项目",
  status_changed: "状态变更",
  importance_changed: "重要程度变更",
  deadline_changed: "截止日期变更",
  module_toggled: "模块开关",
  priority_override_changed: "临时标记变更",
  commitment_rule_changed: "投入保障变更",
  archived: "归档",
  reopened: "重新开启",
  deleted: "删除",
};

export const PRIORITY_MARKER_OPTIONS = (
  Object.keys(PRIORITY_MARKER_LABELS) as PriorityMarkerType[]
).map((value) => ({value, label: PRIORITY_MARKER_LABELS[value]}));

export const COMMITMENT_PERIOD_OPTIONS = (
  Object.keys(COMMITMENT_PERIOD_LABELS) as CommitmentPeriodType[]
).map((value) => ({value, label: COMMITMENT_PERIOD_LABELS[value]}));

export const COMMITMENT_METRIC_OPTIONS = (
  Object.keys(COMMITMENT_METRIC_LABELS) as CommitmentMetricType[]
).map((value) => ({value, label: COMMITMENT_METRIC_LABELS[value]}));

export const PROJECT_EVENT_OPTIONS = (
  Object.keys(PROJECT_EVENT_LABELS) as ProjectEventType[]
).map((value) => ({value, label: PROJECT_EVENT_LABELS[value]}));

export function describeConflict(conflict: SchedulingConflict): string {
  return conflict.message;
}

export function progressPercent(target: number, achieved: number): number {
  if (target <= 0) {
    return 0;
  }

  return Math.min(100, Math.max(0, Math.round((achieved / target) * 100)));
}

export function formatRuleTarget(
  period: CommitmentPeriodType,
  metric: CommitmentMetricType,
  target: number,
): string {
  return `${COMMITMENT_PERIOD_LABELS[period]} · ${COMMITMENT_METRIC_LABELS[metric]} ${target}`;
}

export function formatProgressValue(
  metric: CommitmentMetricType,
  value: number,
): string {
  return metric === "learning_minutes" ? `${value} 分钟` : `${value} 天`;
}
