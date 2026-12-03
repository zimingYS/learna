import {request} from "./http";

export type PriorityMarkerType =
  | "this_week_focus"
  | "sprint"
  | "minimum_commitment"
  | "reduced_commitment"
  | "paused_commitment";

export type PriorityOverrideStatus = "active" | "expired" | "cancelled";

export type CommitmentPeriodType = "daily" | "weekly" | "monthly";

export type CommitmentMetricType = "learning_days" | "learning_minutes";

export type ProjectEventType =
  | "created"
  | "status_changed"
  | "importance_changed"
  | "deadline_changed"
  | "module_toggled"
  | "priority_override_changed"
  | "commitment_rule_changed"
  | "archived"
  | "reopened"
  | "deleted";

export type ProjectEventActor = "user" | "system" | "ai";

export interface SchedulingConflict {
  kind: string;
  message: string;
  related_type: "priority_override" | "commitment_rule";
  related_id: string;
}

export interface PriorityOverrideItem {
  id: string;
  project_id: string;
  marker_type: PriorityMarkerType;
  effective_from: string;
  effective_until: string | null;
  status: PriorityOverrideStatus;
  note: string | null;
  created_at: string;
  updated_at: string;
}

export interface PriorityOverrideListData {
  items: PriorityOverrideItem[];
  total: number;
  conflicts: SchedulingConflict[];
}

export interface PriorityOverrideResult {
  item: PriorityOverrideItem;
  conflicts: SchedulingConflict[];
}

export interface PriorityOverrideQuery {
  status?: PriorityOverrideStatus;
  page?: number;
  page_size?: number;
}

export interface CreatePriorityOverrideInput {
  marker_type: PriorityMarkerType;
  effective_from: string;
  effective_until?: string | null;
  note?: string;
}

export interface UpdatePriorityOverrideInput {
  effective_until?: string | null;
  note?: string | null;
}

export interface CommitmentRuleItem {
  id: string;
  project_id: string;
  period_type: CommitmentPeriodType;
  metric_type: CommitmentMetricType;
  target_value: number;
  effective_from: string;
  effective_until: string | null;
  enabled: boolean;
  note: string | null;
  created_at: string;
  updated_at: string;
}

export interface CommitmentRuleListData {
  items: CommitmentRuleItem[];
  total: number;
}

export interface CreateCommitmentRuleInput {
  period_type: CommitmentPeriodType;
  metric_type: CommitmentMetricType;
  target_value: number;
  effective_from: string;
  effective_until?: string | null;
  note?: string;
}

export interface UpdateCommitmentRuleInput {
  target_value?: number;
  effective_until?: string | null;
  enabled?: boolean;
  note?: string | null;
}

export interface CommitmentProgressItem {
  rule_id: string;
  period_type: CommitmentPeriodType;
  metric_type: CommitmentMetricType;
  target_value: number;
  achieved_value: number;
  remaining_value: number;
  period_start: string;
  period_end: string;
  elapsed_days: number;
  total_days: number;
  metric_basis: "learning_minutes" | "raw_activity_days";
  risk: "met" | "on_track" | "at_risk";
}

export interface CommitmentStatusData {
  items: CommitmentProgressItem[];
  conflicts: SchedulingConflict[];
  computed_at: string;
}

export interface ProjectEventItem {
  id: string;
  event_type: ProjectEventType;
  from_value: Record<string, unknown> | null;
  to_value: Record<string, unknown> | null;
  reason: string | null;
  actor: ProjectEventActor;
  occurred_at: string;
}

export interface ProjectEventListData {
  items: ProjectEventItem[];
  total: number;
}

export interface ProjectEventQuery {
  event_type?: ProjectEventType;
  from?: string;
  to?: string;
  page?: number;
  page_size?: number;
}

export function fetchPriorityOverrides(
  projectId: string,
  query: PriorityOverrideQuery = {},
): Promise<PriorityOverrideListData> {
  return request<PriorityOverrideListData>({
    url: `/projects/${projectId}/priority-overrides`,
    method: "GET",
    params: query,
  });
}

export function createPriorityOverride(
  projectId: string,
  input: CreatePriorityOverrideInput,
): Promise<PriorityOverrideResult> {
  return request<PriorityOverrideResult>({
    url: `/projects/${projectId}/priority-overrides`,
    method: "POST",
    data: input,
  });
}

export function updatePriorityOverride(
  projectId: string,
  overrideId: string,
  input: UpdatePriorityOverrideInput,
): Promise<PriorityOverrideResult> {
  return request<PriorityOverrideResult>({
    url: `/projects/${projectId}/priority-overrides/${overrideId}`,
    method: "PATCH",
    data: input,
  });
}

export function cancelPriorityOverride(
  projectId: string,
  overrideId: string,
): Promise<PriorityOverrideResult> {
  return request<PriorityOverrideResult>({
    url: `/projects/${projectId}/priority-overrides/${overrideId}/cancel`,
    method: "POST",
  });
}

export function fetchCommitmentRules(
  projectId: string,
  query: {enabled?: boolean; page?: number; page_size?: number} = {},
): Promise<CommitmentRuleListData> {
  return request<CommitmentRuleListData>({
    url: `/projects/${projectId}/commitment-rules`,
    method: "GET",
    params: query,
  });
}

export function createCommitmentRule(
  projectId: string,
  input: CreateCommitmentRuleInput,
): Promise<CommitmentRuleItem> {
  return request<CommitmentRuleItem>({
    url: `/projects/${projectId}/commitment-rules`,
    method: "POST",
    data: input,
  });
}

export function updateCommitmentRule(
  projectId: string,
  ruleId: string,
  input: UpdateCommitmentRuleInput,
): Promise<CommitmentRuleItem> {
  return request<CommitmentRuleItem>({
    url: `/projects/${projectId}/commitment-rules/${ruleId}`,
    method: "PATCH",
    data: input,
  });
}

export async function deleteCommitmentRule(projectId: string, ruleId: string): Promise<void> {
  await request<void>({
    url: `/projects/${projectId}/commitment-rules/${ruleId}`,
    method: "DELETE",
  });
}

export function fetchCommitmentStatus(projectId: string): Promise<CommitmentStatusData> {
  return request<CommitmentStatusData>({
    url: `/projects/${projectId}/commitment-status`,
    method: "GET",
  });
}

export function fetchProjectEvents(
  projectId: string,
  query: ProjectEventQuery = {},
): Promise<ProjectEventListData> {
  return request<ProjectEventListData>({
    url: `/projects/${projectId}/events`,
    method: "GET",
    params: query,
  });
}
