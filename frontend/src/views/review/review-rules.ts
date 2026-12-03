import type {ReviewItem, ReviewPerformance} from "../../api/review";

export const REVIEW_PERFORMANCE_OPTIONS: {value: ReviewPerformance; label: string; hint: string}[] = [
  {value: "again", label: "没想起来", hint: "Again：完全忘了，间隔会明显缩短"},
  {value: "hard", label: "有点难", hint: "Hard：想起来但很吃力，间隔缩短"},
  {value: "good", label: "正常", hint: "Good：正常回忆，按计划推进"},
  {value: "easy", label: "很容易", hint: "Easy：非常轻松，间隔延长"},
];

export const REVIEW_STATUS_LABELS: Record<string, string> = {
  active: "进行中",
  paused: "已暂停",
  completed: "已完成",
  disabled: "已归档",
};

export const REVIEW_TYPE_LABELS: Record<string, string> = {
  spaced_repetition: "间隔重复",
  wrong_question: "错题",
  manual: "手动",
};

export const SCOPE_TYPE_LABELS: Record<string, string> = {
  project_content: "项目",
  personal_content: "个人",
};

/** 队列项的到期状态 */
export function dueStatus(item: ReviewItem): "overdue" | "today" | "upcoming" | "none" {
  if (item.next_review_at === null) return "none";
  const now = new Date();
  const due = new Date(item.next_review_at);
  const endOfToday = new Date(now);
  endOfToday.setHours(23, 59, 59, 999);

  if (due < now) return "overdue";
  if (due <= endOfToday) return "today";
  return "upcoming";
}

export function dueStatusLabel(status: ReturnType<typeof dueStatus>): string {
  switch (status) {
    case "overdue":
      return "已逾期";
    case "today":
      return "今日到期";
    case "upcoming":
      return "待复习";
    default:
      return "未排期";
  }
}

export function dueStatusTone(status: ReturnType<typeof dueStatus>): string {
  switch (status) {
    case "overdue":
      return "danger";
    case "today":
      return "warning";
    case "upcoming":
      return "primary";
    default:
      return "neutral";
  }
}

/** 间隔秒数 → 人类可读 */
export function formatInterval(seconds: number): string {
  if (seconds < 3600) return `${Math.round(seconds / 60)} 分钟`;
  if (seconds < 86400) return `${Math.round(seconds / 3600)} 小时`;
  return `${Math.round(seconds / 86400)} 天`;
}

/** 下次复习时间格式化 */
export function formatNextReview(iso: string | null): string {
  if (iso === null) return "—";
  const d = new Date(iso);
  const now = new Date();
  const diffMs = d.getTime() - now.getTime();
  const diffDays = Math.ceil(diffMs / 86_400_000);

  if (diffDays < 0) return `逾期 ${-diffDays} 天`;
  if (diffDays === 0) return "今天";
  if (diffDays === 1) return "明天";
  return `${diffDays} 天后`;
}

export function performanceLabel(p: ReviewPerformance): string {
  return REVIEW_PERFORMANCE_OPTIONS.find((o) => o.value === p)?.label ?? p;
}
