import {request} from "./http";
import type {ActivityType, CreateSessionInput, SessionDetailItem} from "./sessions";

export interface SessionTimerItem {
  id: string;
  title: string | null;
  activity_type: ActivityType;
  primary_project_id: string | null;
  stage_id: string | null;
  task_id: string | null;
  state: "running" | "paused";
  started_at: string;
  accumulated_seconds: number;
  effective_seconds: number;
  contents: string[];
}

export interface StartTimerInput {
  title?: string | null;
  activity_type?: ActivityType;
  primary_project_id?: string | null;
  stage_id?: string | null;
  task_id?: string | null;
  content_ids?: string[];
}

export interface FinishTimerInput {
  title?: string | null;
  summary?: string | null;
  what_done?: string | null;
  problems?: string | null;
  next_steps?: string | null;
  duration_minutes?: number;
  contents?: CreateSessionInput["contents"];
  tasks?: CreateSessionInput["tasks"];
}

export function fetchCurrentTimer(): Promise<SessionTimerItem | null> {
  return request<SessionTimerItem | null>({url: "/learning-session-timer", method: "GET"});
}

export function startTimer(input: StartTimerInput): Promise<SessionTimerItem> {
  return request<SessionTimerItem>({url: "/learning-session-timer/start", method: "POST", data: input});
}

export function pauseTimer(id: string): Promise<SessionTimerItem> {
  return request<SessionTimerItem>({url: `/learning-session-timer/${id}/pause`, method: "POST"});
}

export function resumeTimer(id: string): Promise<SessionTimerItem> {
  return request<SessionTimerItem>({url: `/learning-session-timer/${id}/resume`, method: "POST"});
}

export function finishTimer(id: string, input: FinishTimerInput): Promise<SessionDetailItem> {
  return request<SessionDetailItem>({url: `/learning-session-timer/${id}/finish`, method: "POST", data: input});
}

export function cancelTimer(id: string): Promise<void> {
  return request<void>({url: `/learning-session-timer/${id}`, method: "DELETE"});
}
