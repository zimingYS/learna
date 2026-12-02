import type {
  ProposalItem,
  ProposalStatus,
  ProposalType,
  RoadmapChangePayload,
  ScheduleChangePayload,
} from "../../api/proposals";

export const PROPOSAL_TYPE_LABELS: Record<ProposalType, string> = {
  content_create: "内容建议",
  roadmap_change: "任务建议",
  schedule_change: "计划调整",
  mastery_change: "掌握度建议",
};

export const PROPOSAL_STATUS_LABELS: Record<ProposalStatus, string> = {
  pending: "待处理",
  accepted: "已接受",
  rejected: "已拒绝",
  expired: "已过期",
  applied: "已应用",
};

export const PROPOSAL_STATUS_OPTIONS: {value: ProposalStatus; label: string}[] = [
  {value: "pending", label: "待处理"},
  {value: "applied", label: "已应用"},
  {value: "accepted", label: "已接受"},
  {value: "rejected", label: "已拒绝"},
  {value: "expired", label: "已过期"},
];

export const SCHEDULE_ACTION_LABELS: Record<ScheduleChangePayload["action"], string> = {
  reschedule: "改期",
  change_duration: "调整时长",
  cancel: "取消计划",
};

export function proposalTypeLabel(item: ProposalItem): string {
  return PROPOSAL_TYPE_LABELS[item.proposal_type] ?? item.proposal_type;
}

export function proposalStatusLabel(item: ProposalItem): string {
  if (item.is_expired && item.status === "pending") return "已过期";
  return PROPOSAL_STATUS_LABELS[item.status] ?? item.status;
}

export function proposalSummary(item: ProposalItem): string {
  if (item.proposal_type === "schedule_change") {
    const payload = item.payload as ScheduleChangePayload;
    return `${SCHEDULE_ACTION_LABELS[payload.action] ?? payload.action} · ${payload.scheduled_date ?? "未指定日期"}`;
  }
  if (item.proposal_type === "roadmap_change") {
    const payload = item.payload as RoadmapChangePayload;
    return `创建任务「${payload.title}」`;
  }
  return "本阶段尚不支持该提案类型";
}

export function payloadDetail(item: ProposalItem): string[] {
  if (item.proposal_type === "schedule_change") {
    const payload = item.payload as ScheduleChangePayload;
    const lines = [`计划活动 ${payload.scheduled_activity_id}`];
    if (payload.scheduled_date) lines.push(`日期 ${payload.scheduled_date}`);
    if (payload.starts_at && payload.ends_at) {
      lines.push(`时间 ${formatProposalTime(payload.starts_at)} – ${formatProposalTime(payload.ends_at)}`);
    }
    if (payload.planned_minutes !== null) lines.push(`时长 ${payload.planned_minutes} 分钟`);
    return lines;
  }
  if (item.proposal_type === "roadmap_change") {
    const payload = item.payload as RoadmapChangePayload;
    const lines = [`项目 ${payload.project_id}`, `优先级 ${payload.priority ?? 3}`];
    if (payload.estimated_minutes !== null) {
      lines.push(`预计 ${payload.estimated_minutes} 分钟`);
    }
    return lines;
  }
  return [];
}

export function canDecide(item: ProposalItem): boolean {
  return item.status === "pending" && !item.is_expired;
}

export function formatProposalTime(value: string | null): string {
  if (value === null) return "—";
  return new Date(value).toLocaleString("zh-CN", {hour12: false});
}
