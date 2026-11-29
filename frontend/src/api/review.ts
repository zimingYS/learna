import {request} from "./http";

// ==================== 类型 ====================

export type ReviewScopeType = "project_content" | "personal_content";
export type ReviewType = "spaced_repetition" | "wrong_question" | "manual";
export type ReviewItemStatus = "active" | "paused" | "completed" | "disabled";
export type ReviewPerformance = "again" | "hard" | "good" | "easy";
export type ReviewPolicyScopeType = "global" | "project" | "content";
export type RescheduleOperationSource = "user" | "ai" | "system";

export interface ReviewItem {
  id: string;
  project_content_id: string | null;
  content_id: string;
  content_title: string;
  content_type: string | null;
  scope_type: ReviewScopeType;
  review_type: ReviewType;
  status: ReviewItemStatus;
  next_review_at: string | null;
  interval_seconds: number;
  ease_factor: number | null;
  algorithm_version: string;
  auto_review_enabled: boolean;
  repetition_count: number;
  record_count: number;
  created_at: string;
  updated_at: string;
}

export interface ReviewRecord {
  id: string;
  review_item_id: string;
  learning_session_id: string | null;
  reviewed_at: string;
  performance: ReviewPerformance;
  user_feedback: string | null;
  error_count: number | null;
  duration_minutes: number | null;
  resulting_level: number | null;
  scheduler_snapshot: Record<string, unknown>;
}

export interface ReviewItemListData {
  items: ReviewItem[];
  total: number;
}

export interface ReviewRecordListData {
  items: ReviewRecord[];
  total: number;
}

export interface ReviewPolicy {
  id: string;
  scope_type: ReviewPolicyScopeType;
  project_id: string | null;
  content_id: string | null;
  content_type: string | null;
  enabled: boolean;
  algorithm_type: string;
  policy_config: Record<string, unknown>;
  created_at: string;
  updated_at: string;
}

export interface RescheduleHistory {
  id: string;
  review_item_id: string;
  original_next_review_at: string;
  suggested_next_review_at: string | null;
  confirmed_next_review_at: string | null;
  postpone_reason: string | null;
  operation_source: RescheduleOperationSource;
  created_at: string;
}

export interface ReviewShare {
  id: string;
  source_review_record_id: string;
  target_project_content_id: string;
  share_type: string;
  created_at: string;
  accepted_at: string | null;
}

export interface ReviewItemQuery {
  page?: number;
  page_size?: number;
  due?: "today" | "overdue" | "upcoming" | "all";
  project_id?: string;
  content_type?: string;
  status?: ReviewItemStatus;
}

export interface CreateReviewItemInput {
  project_content_id?: string;
  content_id?: string;
  review_type?: ReviewType;
}

export interface SubmitReviewInput {
  performance: ReviewPerformance;
  user_feedback?: string;
  learning_session_id?: string;
  error_count?: number;
  duration_minutes?: number;
}

export interface RescheduleInput {
  new_next_review_at: string;
  reason?: string;
}

export interface AcceptProposalInput {
  suggested_next_review_at: string;
  reason?: string;
}

export interface UpsertPolicyInput {
  scope_type: ReviewPolicyScopeType;
  project_id?: string;
  content_id?: string;
  content_type?: string;
  enabled?: boolean;
  algorithm_type?: string;
  policy_config?: Record<string, unknown>;
}

export interface ShareReviewInput {
  source_review_record_id: string;
  target_project_content_id: string;
  share_type?: string;
}

// ==================== API ====================

export function fetchReviewItems(query: ReviewItemQuery): Promise<ReviewItemListData> {
  return request<ReviewItemListData>({
    url: "/reviews",
    method: "GET",
    params: query,
  });
}

export function fetchReviewItem(id: string): Promise<ReviewItem> {
  return request<ReviewItem>({url: `/reviews/${id}`, method: "GET"});
}

export function createReviewItem(input: CreateReviewItemInput): Promise<ReviewItem> {
  return request<ReviewItem>({url: "/reviews", method: "POST", data: input});
}

export function submitReview(id: string, input: SubmitReviewInput): Promise<ReviewRecord> {
  return request<ReviewRecord>({url: `/reviews/${id}/records`, method: "POST", data: input});
}

export function fetchReviewRecords(
  id: string,
  page = 1,
  pageSize = 20,
): Promise<ReviewRecordListData> {
  return request<ReviewRecordListData>({
    url: `/reviews/${id}/records`,
    method: "GET",
    params: {page, page_size: pageSize},
  });
}

export function pauseReview(id: string): Promise<ReviewItem> {
  return request<ReviewItem>({url: `/reviews/${id}/pause`, method: "POST"});
}

export function resumeReview(id: string): Promise<ReviewItem> {
  return request<ReviewItem>({url: `/reviews/${id}/resume`, method: "POST"});
}

export function archiveReview(id: string): Promise<ReviewItem> {
  return request<ReviewItem>({url: `/reviews/${id}/archive`, method: "POST"});
}

export function rescheduleReview(id: string, input: RescheduleInput): Promise<ReviewItem> {
  return request<ReviewItem>({url: `/reviews/${id}/reschedule`, method: "POST", data: input});
}

export function acceptProposal(id: string, input: AcceptProposalInput): Promise<ReviewItem> {
  return request<ReviewItem>({
    url: `/reviews/${id}/accept-proposal`,
    method: "POST",
    data: input,
  });
}

export function fetchRescheduleHistory(id: string): Promise<RescheduleHistory[]> {
  return request<RescheduleHistory[]>({url: `/reviews/${id}/reschedule-history`, method: "GET"});
}

export function fetchPolicies(): Promise<ReviewPolicy[]> {
  return request<ReviewPolicy[]>({url: "/review-policies", method: "GET"});
}

export function upsertPolicy(input: UpsertPolicyInput): Promise<ReviewPolicy> {
  return request<ReviewPolicy>({url: "/review-policies", method: "PUT", data: input});
}

export function shareReview(input: ShareReviewInput): Promise<ReviewShare> {
  return request<ReviewShare>({url: "/review-shares", method: "POST", data: input});
}

export function fetchShares(targetProjectContentId: string): Promise<ReviewShare[]> {
  return request<ReviewShare[]>({
    url: "/review-shares",
    method: "GET",
    params: {target_project_content_id: targetProjectContentId},
  });
}
