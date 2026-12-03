import type {
  ScheduleActivityStatus,
  ScheduleActivityType,
} from "../../api/schedule";
import {businessToday} from "../../lib/business-date";

export const ACTIVITY_TYPE_LABELS: Record<ScheduleActivityType, string> = {
  task: "任务",
  review: "复习",
  free_learning: "自由学习",
};

export const ACTIVITY_TYPE_OPTIONS: {value: ScheduleActivityType; label: string}[] = [
  {value: "task", label: "任务"},
  {value: "review", label: "复习"},
  {value: "free_learning", label: "自由学习"},
];

export const STATUS_LABELS: Record<ScheduleActivityStatus, string> = {
  proposed: "待确认",
  scheduled: "已计划",
  completed: "已完成",
  skipped: "已跳过",
  cancelled: "已取消",
};

export const STATUS_TONES: Record<
  ScheduleActivityStatus,
  "neutral" | "primary" | "success" | "warning" | "danger"
> = {
  proposed: "neutral",
  scheduled: "primary",
  completed: "success",
  skipped: "neutral",
  cancelled: "danger",
};

export function todayShanghai(): string {
  return businessToday();
}

export function formatDateLabel(value: string): string {
  const date = new Date(`${value}T00:00:00+08:00`);
  return date.toLocaleDateString("zh-CN", {
    month: "long",
    day: "numeric",
    weekday: "long",
  });
}

export function formatTimeRange(startsAt: string | null, endsAt: string | null): string {
  if (startsAt === null) {
    return "未定时间";
  }
  const start = new Date(startsAt).toLocaleTimeString("zh-CN", {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
  if (endsAt === null) {
    return start;
  }
  const end = new Date(endsAt).toLocaleTimeString("zh-CN", {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
  return `${start} – ${end}`;
}

export function formatMinutes(minutes: number): string {
  if (minutes <= 0) {
    return "0 分钟";
  }
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (hours === 0) {
    return `${rest} 分钟`;
  }
  if (rest === 0) {
    return `${hours} 小时`;
  }
  return `${hours} 小时 ${rest} 分钟`;
}

export function toRfc3339(local: string): string {
  if (local.length === 16) {
    return `${local}:00+08:00`;
  }
  return `${local}+08:00`;
}

export function statusActions(
  status: ScheduleActivityStatus,
): {value: ScheduleActivityStatus; label: string}[] {
  if (status !== "scheduled") {
    return [];
  }
  return [
    {value: "completed", label: "完成"},
    {value: "skipped", label: "跳过"},
    {value: "cancelled", label: "取消"},
  ];
}

export function validateActivityDraft(
  date: string,
  startsAt: string,
  endsAt: string,
  minutes: number,
  type: ScheduleActivityType,
  taskId: string,
  reviewItemId: string,
): string | null {
  if (date === "") {
    return "请选择计划日期";
  }
  if (minutes < 0 || minutes > 1440) {
    return "计划分钟数必须在 0–1440 之间";
  }
  if (startsAt !== "" && endsAt !== "" && endsAt < startsAt) {
    return "结束时间不能早于开始时间";
  }
  if (type === "task" && taskId === "") {
    return "任务类型必须选择任务";
  }
  if (type === "review" && reviewItemId === "") {
    return "复习类型必须选择复习项";
  }
  return null;
}
