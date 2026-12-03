import {request} from "./http";

// ==================== 类型 ====================

export type ScheduleActivityType = "task" | "review" | "free_learning";
export type ScheduleActivityStatus =
  | "proposed"
  | "scheduled"
  | "completed"
  | "skipped"
  | "cancelled";

export interface DailyGoal {
  goal_date: string;
  target_minutes: number;
  note: string | null;
  created_at: string;
  updated_at: string;
}

export interface DailyGoalListData {
  items: DailyGoal[];
}

export interface UpsertDailyGoalInput {
  target_minutes: number;
  note?: string | null;
}

export interface ScheduledActivity {
  id: string;
  scheduled_date: string;
  starts_at: string | null;
  ends_at: string | null;
  planned_minutes: number;
  activity_type: ScheduleActivityType;
  task_id: string | null;
  review_item_id: string | null;
  content_id: string | null;
  project_id: string | null;
  title: string | null;
  status: ScheduleActivityStatus;
  source: "user" | "ai";
}

export interface ScheduledActivityListData {
  items: ScheduledActivity[];
}

export interface DailyGoalQuery {
  from?: string;
  to?: string;
}

export interface ScheduledActivityQuery {
  from?: string;
  to?: string;
  status?: ScheduleActivityStatus;
  project_id?: string;
}

export interface CreateScheduledActivityInput {
  scheduled_date: string;
  starts_at?: string;
  ends_at?: string;
  planned_minutes: number;
  activity_type: ScheduleActivityType;
  task_id?: string;
  review_item_id?: string;
  content_id?: string;
  project_id?: string;
  allow_conflict?: boolean;
}

export interface UpdateScheduledActivityInput {
  scheduled_date?: string;
  starts_at?: string | null;
  ends_at?: string | null;
  planned_minutes?: number;
  status?: ScheduleActivityStatus;
  allow_conflict?: boolean;
}

// ==================== API ====================

export function fetchDailyGoals(query: DailyGoalQuery = {}): Promise<DailyGoalListData> {
  return request<DailyGoalListData>({
    url: "/daily-goals",
    method: "GET",
    params: query,
  });
}

export function upsertDailyGoal(date: string, input: UpsertDailyGoalInput): Promise<DailyGoal> {
  return request<DailyGoal>({
    url: `/daily-goals/${date}`,
    method: "PUT",
    data: input,
  });
}

export function fetchScheduledActivities(
  query: ScheduledActivityQuery = {},
): Promise<ScheduledActivityListData> {
  return request<ScheduledActivityListData>({
    url: "/scheduled-activities",
    method: "GET",
    params: query,
  });
}

export function createScheduledActivity(
  input: CreateScheduledActivityInput,
): Promise<ScheduledActivity> {
  return request<ScheduledActivity>({
    url: "/scheduled-activities",
    method: "POST",
    data: input,
  });
}

export function fetchScheduledActivity(id: string): Promise<ScheduledActivity> {
  return request<ScheduledActivity>({
    url: `/scheduled-activities/${id}`,
    method: "GET",
  });
}

export function updateScheduledActivity(
  id: string,
  input: UpdateScheduledActivityInput,
): Promise<ScheduledActivity> {
  return request<ScheduledActivity>({
    url: `/scheduled-activities/${id}`,
    method: "PATCH",
    data: input,
  });
}

export function deleteScheduledActivity(id: string): Promise<null> {
  return request<null>({
    url: `/scheduled-activities/${id}`,
    method: "DELETE",
  });
}

// ==================== 计划-学习关联 ====================

export interface ScheduledActivitySessionItem {
  learning_session_id: string;
  linked_at: string;
  title: string | null;
  started_at: string;
  ended_at: string;
  duration_minutes: number;
  primary_project_id: string | null;
}

export interface ScheduledActivitySessionListData {
  items: ScheduledActivitySessionItem[];
}

export function fetchActivitySessions(
  activityId: string,
): Promise<ScheduledActivitySessionListData> {
  return request<ScheduledActivitySessionListData>({
    url: `/scheduled-activities/${activityId}/sessions`,
    method: "GET",
  });
}

export function linkActivitySession(
  activityId: string,
  sessionId: string,
): Promise<ScheduledActivitySessionItem> {
  return request<ScheduledActivitySessionItem>({
    url: `/scheduled-activities/${activityId}/sessions`,
    method: "POST",
    data: {learning_session_id: sessionId},
  });
}

export function unlinkActivitySession(activityId: string, sessionId: string): Promise<null> {
  return request<null>({
    url: `/scheduled-activities/${activityId}/sessions/${sessionId}`,
    method: "DELETE",
  });
}

export interface PriorityItem {
  project_id: string;
  project_name: string;
  status: string;
  importance_level: number;
  priority_score: number;
  priority_reasons: string[];
  deadline_risk: string;
  commitment_risk: string;
  confidence: string;
}

export interface PriorityListData {
  items: PriorityItem[];
  generated_at: string;
}

export interface SuggestionItem {
  project_id: string;
  project_name: string;
  priority_score: number;
  suggested_minutes: number;
  reason: string;
}

export interface ScheduleSuggestionData {
  date: string;
  target_minutes: number;
  scheduled_minutes: number;
  remaining_minutes: number;
  over_budget: boolean;
  items: SuggestionItem[];
  advice: string[];
  generated_at: string;
}

export function fetchSchedulingPriorities(): Promise<PriorityListData> {
  return request<PriorityListData>({url: "/scheduling/priorities", method: "GET"});
}

export function fetchScheduleSuggestions(date: string): Promise<ScheduleSuggestionData> {
  return request<ScheduleSuggestionData>({
    url: "/scheduling/suggestions",
    method: "GET",
    params: {date},
  });
}
