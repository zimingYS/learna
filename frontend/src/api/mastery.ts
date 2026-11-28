import {request} from "./http";
import type {EvidenceItem} from "./sessions";

// 与 openapi DisagreementStatus 一致；阶段一恒为 null（没有系统评价即未比较）
export type DisagreementStatus = "none" | "mild" | "significant";

// 评价来源：self_report / user_confirm；阶段二由算法写入时会是 rule:<版本>
export type AssessmentMethod = string;

export interface MasteryAssessmentItem {
  id: string;
  project_content_id: string;
  self_level: number | null;
  system_level: number | null;
  recognized_level: number;
  disagreement_status: DisagreementStatus | null;
  assessment_reason: string | null;
  assessment_method: AssessmentMethod;
  assessed_at: string;
  confirmed_at: string | null;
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

// 阶段一没有系统评价，真实数据上必然 409；留着是为了让阶段二的确认流程前端提前就位
export function confirmAssessment(id: string): Promise<MasteryAssessmentItem> {
  return request<MasteryAssessmentItem>({
    url: `/mastery-assessments/${id}/confirm`,
    method: "POST",
  });
}
