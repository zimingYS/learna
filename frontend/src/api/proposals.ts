import {request} from "./http";

// ==================== 类型 ====================

export type ProposalType =
  | "content_create"
  | "roadmap_change"
  | "schedule_change"
  | "mastery_change";

export type ProposalStatus = "pending" | "accepted" | "rejected" | "expired" | "applied";

export interface ScheduleChangePayload {
  action: "reschedule" | "change_duration" | "cancel";
  scheduled_activity_id: string;
  scheduled_date: string | null;
  starts_at: string | null;
  ends_at: string | null;
  planned_minutes: number | null;
}

export interface RoadmapChangePayload {
  action: "create_task";
  project_id: string;
  title: string;
  description: string | null;
  stage_id: string | null;
  priority: number | null;
  estimated_minutes: number | null;
}

export type ProposalPayload = ScheduleChangePayload | RoadmapChangePayload;

export interface ProposalItem {
  id: string;
  proposal_type: ProposalType;
  target_type: string;
  target_id: string | null;
  payload: ProposalPayload;
  reason: string;
  status: ProposalStatus;
  is_expired: boolean;
  created_at: string;
  reviewed_at: string | null;
  applied_at: string | null;
}

export interface ProposalListData {
  items: ProposalItem[];
  total: number;
}

export interface ProposalQuery {
  status?: ProposalStatus;
  project_id?: string;
  page?: number;
  page_size?: number;
}

export interface ProposeRequest {
  period_days?: number;
  project_id?: string;
}

export interface ProposeContext {
  period_days: number;
  project_id: string | null;
  planned_count: number;
  task_count: number;
  session_count: number;
  truncated: boolean;
}

export interface ProposeResult {
  items: ProposalItem[];
  model: string;
  generated_at: string;
  context: ProposeContext;
}

// ==================== API ====================

// AI 生成提案是一次同步模型往返；后端 ai-service 超时为 90s，前端留 10s 余量。
const PROPOSAL_TIMEOUT_MS = 100_000;

export function fetchProposals(query: ProposalQuery = {}): Promise<ProposalListData> {
  return request<ProposalListData>({url: "/proposals", method: "GET", params: query});
}

export function fetchProposal(id: string): Promise<ProposalItem> {
  return request<ProposalItem>({url: `/proposals/${id}`, method: "GET"});
}

export function proposePlanAdjustment(input: ProposeRequest = {}): Promise<ProposeResult> {
  return request<ProposeResult>({
    url: "/ai/plans/propose",
    method: "POST",
    data: input,
    timeout: PROPOSAL_TIMEOUT_MS,
  });
}

export function acceptProposal(id: string): Promise<ProposalItem> {
  return request<ProposalItem>({url: `/proposals/${id}/accept`, method: "POST"});
}

export function rejectProposal(id: string): Promise<ProposalItem> {
  return request<ProposalItem>({url: `/proposals/${id}/reject`, method: "POST"});
}
