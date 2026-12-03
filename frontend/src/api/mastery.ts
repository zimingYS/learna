import type {ContentType} from "./contents";
import {request} from "./http";
import type {EvidenceItem} from "./sessions";

// 与 openapi DisagreementStatus 一致；null = 未比较（≠ none 的「比较过且一致」）
export type DisagreementStatus = "none" | "mild" | "significant";

// 证据充分程度四级（PRD §7.3 / ADR-011 D2）；自评行无证据分析恒为 null
export type EvidenceAdequacy =
  | "insufficient"
  | "limited"
  | "fairly_sufficient"
  | "sufficient";

// 评价来源：self_report / user_confirm / rule:<版本> / ai:<模型名>
export type AssessmentMethod = string;

export interface MasteryAssessmentItem {
  id: string;
  project_content_id: string;
  self_level: number | null;
  system_level: number | null;
  /** 建议行可能产生于尚无认定时 → null（ADR-011 D5） */
  recognized_level: number | null;
  /** AI 建议的自评可信度（0-1）；规则行与自评行为 null */
  confidence: number | null;
  disagreement_status: DisagreementStatus | null;
  assessment_reason: string | null;
  assessment_method: AssessmentMethod;
  evidence_adequacy: EvidenceAdequacy | null;
  evidence_summary: string | null;
  assessed_at: string;
  confirmed_at: string | null;
  rejected_at: string | null;
  reject_reason: string | null;
  evidence: EvidenceItem[];
}

export interface MasteryAssessmentListData {
  items: MasteryAssessmentItem[];
  total: number;
}

export interface MasteryAssessmentQuery {
  page?: number;
  page_size?: number;
  project_content_id?: string;
  content_id?: string;
  project_id?: string;
}

export interface CreateMasteryAssessmentInput {
  project_content_id: string;
  self_level: number;
  assessment_reason?: string | null;
  evidence_ids?: string[];
  declare_achieved?: boolean;
}

/** 判定信号（ADR-011 D2 五路计数），系统评价/AI 建议响应带回供展示 */
export interface EvidenceSignalsView {
  objective_count: number;
  practice_sessions: number;
  session_count: number;
  active_days: number;
  evidence_count: number;
}

/** 系统评价 / AI 建议响应：证据不足时 assessment 为 null 且带 message */
export interface SuggestionData {
  assessment: MasteryAssessmentItem | null;
  evidence_adequacy: EvidenceAdequacy;
  signals: EvidenceSignalsView;
  message: string | null;
}

export function fetchAssessments(
  query: MasteryAssessmentQuery,
): Promise<MasteryAssessmentListData> {
  return request<MasteryAssessmentListData>({
    url: "/mastery-assessments",
    method: "GET",
    params: query,
  });
}

export function fetchAssessment(id: string): Promise<MasteryAssessmentItem> {
  return request<MasteryAssessmentItem>({
    url: `/mastery-assessments/${id}`,
    method: "GET",
  });
}

export function createAssessment(
  input: CreateMasteryAssessmentInput,
): Promise<MasteryAssessmentItem> {
  return request<MasteryAssessmentItem>({
    url: "/mastery-assessments",
    method: "POST",
    data: input,
  });
}

/** 生成系统评价（规则引擎，ADR-011 D3/D4）；证据不足返回 assessment=null */
export function createSystemEvaluation(
  projectContentId: string,
): Promise<SuggestionData> {
  return request<SuggestionData>({
    url: "/mastery-assessments/system-evaluations",
    method: "POST",
    data: {project_content_id: projectContentId},
  });
}

/** 生成 AI 掌握度建议（ADR-011 D8）；证据不足时后端短路，不调模型 */
export function createAiSuggestion(
  projectContentId: string,
): Promise<SuggestionData> {
  return request<SuggestionData>({
    url: "/mastery-assessments/ai-suggestions",
    method: "POST",
    data: {project_content_id: projectContentId},
  });
}

/** 确认系统评价建议：追加认定行，原建议行打 confirmed_at */
export function confirmAssessment(id: string): Promise<MasteryAssessmentItem> {
  return request<MasteryAssessmentItem>({
    url: `/mastery-assessments/${id}/confirm`,
    method: "POST",
  });
}

/** 拒绝建议：只打消费标记，不改认定（坚持不同等级不需要专门动作，ADR-011 D7） */
export function rejectAssessment(
  id: string,
  reason?: string,
): Promise<MasteryAssessmentItem> {
  return request<MasteryAssessmentItem>({
    url: `/mastery-assessments/${id}/reject`,
    method: "POST",
    data: reason ? {reason} : {},
  });
}
/** 个人总体掌握当前快照 */
export interface OverallMasteryItem {
  content_id: string;
  content_title: string;
  content_type: ContentType;
  latest_assessment_id: string;
  current_level: number;
  confidence: number;
  evaluated_at: string;
  assessment_method: string;
  explanation: string | null;
}

export interface OverallMasteryListData {
  items: OverallMasteryItem[];
  total: number;
}

export interface OverallMasteryListQuery {
  page?: number;
  page_size?: number;
}

export interface OverallMasteryHistoryItem {
  id: string;
  system_level: number;
  confidence: number;
  assessment_method: string;
  evidence_cutoff_at: string;
  explanation: string | null;
  evaluated_at: string;
}

export interface OverallMasteryDetailData {
  current: OverallMasteryItem | null;
  history: OverallMasteryHistoryItem[];
}

export function fetchOverallMastery(
  query: OverallMasteryListQuery = {},
): Promise<OverallMasteryListData> {
  return request<OverallMasteryListData>({
    url: "/overall-mastery",
    method: "GET",
    params: query,
  });
}

export function fetchOverallMasteryDetail(
  contentId: string,
): Promise<OverallMasteryDetailData> {
  return request<OverallMasteryDetailData>({
    url: `/overall-mastery/${contentId}`,
    method: "GET",
  });
}

/** 手动重算：追加一条 OverallMasteryAssessment 并更新快照 */
export function evaluateOverallMastery(contentId: string): Promise<OverallMasteryItem> {
  return request<OverallMasteryItem>({
    url: `/overall-mastery/${contentId}/evaluate`,
    method: "POST",
  });
}
