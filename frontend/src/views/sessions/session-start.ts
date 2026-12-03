import type {LocationQuery} from "vue-router";
import type {ActivityType} from "../../api/sessions";
import type {ScheduledActivity} from "../../api/schedule";

/** 从计划/任务/内容进入“开始学习”时需要携带的业务上下文。 */
export interface SessionStartContext {
  projectId?: string;
  taskId?: string;
  contentId?: string;
  contentIds?: string[];
  scheduledActivityId?: string;
  activityType?: ActivityType;
  title?: string;
  plannedMinutes?: number;
}

/** 学习记录表单的预填内容：计时快照与业务上下文共用。 */
export interface SessionPreset extends SessionStartContext {
  startedAt?: string;
  endedAt?: string;
  durationMinutes?: number;
  source?: "timer";
}

function text(value: LocationQuery[string]): string | undefined {
  if (typeof value !== "string") {
    return undefined;
  }

  const trimmed = value.trim();
  return trimmed === "" ? undefined : trimmed;
}

function positiveInteger(value: string | undefined): number | undefined {
  if (value === undefined) {
    return undefined;
  }

  const parsed = Number(value);
  return Number.isSafeInteger(parsed) && parsed > 0 ? parsed : undefined;
}

function sessionActivityType(activity: ScheduledActivity): ActivityType {
  return activity.activity_type === "review" ? "review" : "mixed";
}

/** 计划活动 → 开始学习上下文；不臆造任务/内容，只带后端已有的引用。 */
export function activityStartContext(activity: ScheduledActivity): SessionStartContext {
  return {
    projectId: activity.project_id ?? undefined,
    taskId: activity.task_id ?? undefined,
    contentId: activity.content_id ?? undefined,
    scheduledActivityId: activity.id,
    activityType: sessionActivityType(activity),
    title: activity.title?.trim() || undefined,
    plannedMinutes: activity.planned_minutes > 0 ? activity.planned_minutes : undefined,
  };
}

export function sessionStartQuery(context: SessionStartContext): Record<string, string> {
  const query: Record<string, string> = {create: "1"};

  if (context.projectId) query.project_id = context.projectId;
  if (context.taskId) query.task_id = context.taskId;
  if (context.contentId) query.content_id = context.contentId;
  if (context.contentIds && context.contentIds.length > 0) {
    query.content_ids = [...new Set(context.contentIds)].join(",");
  }
  if (context.scheduledActivityId) query.scheduled_activity_id = context.scheduledActivityId;
  if (context.activityType) query.activity_type = context.activityType;
  if (context.title) query.title = context.title;
  if (context.plannedMinutes) query.planned_minutes = String(context.plannedMinutes);

  return query;
}

export function sessionStartPath(context: SessionStartContext): string {
  const params = new URLSearchParams(sessionStartQuery(context));
  return `/sessions?${params.toString()}`;
}

const ACTIVITY_TYPES: readonly ActivityType[] = ["theory", "practice", "review", "mixed", "other"];

export function parseSessionStartQuery(query: LocationQuery): SessionStartContext {
  const activityType = text(query.activity_type);
  const contentIdsText = text(query.content_ids);

  return {
    projectId: text(query.project_id),
    taskId: text(query.task_id),
    contentId: text(query.content_id),
    contentIds: contentIdsText
      ?.split(",")
      .map((item) => item.trim())
      .filter((item) => item !== ""),
    scheduledActivityId: text(query.scheduled_activity_id),
    activityType:
      activityType && (ACTIVITY_TYPES as readonly string[]).includes(activityType)
        ? (activityType as ActivityType)
        : undefined,
    title: text(query.title),
    plannedMinutes: positiveInteger(text(query.planned_minutes)),
  };
}
