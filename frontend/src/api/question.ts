import {request} from "./http";

// ==================== 类型 ====================

export type QuestionType =
  | "single_choice"
  | "multiple_choice"
  | "true_false"
  | "fill_blank"
  | "short_answer"
  | "calculation"
  | "programming"
  | "essay"
  | "translation";

export type QuestionSource = "user_created" | "ai_generated" | "imported" | "image_ocr";
export type QuestionReviewStatus = "draft" | "pending_review" | "approved" | "rejected";
export type QuestionActor = "user" | "ai";
export type WrongQuestionStatus = "active" | "mastered" | "ignored";

export interface QuestionOption {
  option_key: string;
  content: string;
  is_correct: boolean;
  sequence_no: number;
}

export interface QuestionOptionInput {
  option_key: string;
  content: string;
  is_correct: boolean;
}

export interface KnowledgePointRef {
  content_id: string;
  title: string;
  is_primary: boolean;
}

export interface QuestionSummary {
  id: string;
  question_type: QuestionType;
  source: QuestionSource;
  review_status: QuestionReviewStatus;
  difficulty: number | null;
  stem: string;
  version_no: number;
  knowledge_points: KnowledgePointRef[];
  attempt_count: number;
  correct_count: number;
  archived_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface QuestionDetail extends QuestionSummary {
  answer_payload: Record<string, unknown>;
  answer_schema_version: string;
  analysis: string | null;
  options: QuestionOption[];
}

export interface QuestionVersion {
  id: string;
  version_no: number;
  stem: string;
  answer_payload: Record<string, unknown>;
  answer_schema_version: string;
  analysis: string | null;
  created_by: QuestionActor;
  options: QuestionOption[];
  created_at: string;
}

export interface QuestionListData {
  items: QuestionSummary[];
  total: number;
}

export interface QuestionVersionListData {
  items: QuestionVersion[];
  total: number;
}

export interface QuestionQuery {
  page?: number;
  page_size?: number;
  question_type?: QuestionType;
  review_status?: QuestionReviewStatus;
  source?: QuestionSource;
  content_id?: string;
  keyword?: string;
  include_archived?: boolean;
}

export interface CreateQuestionInput {
  question_type: QuestionType;
  stem: string;
  answer_payload: Record<string, unknown>;
  options?: QuestionOptionInput[];
  analysis?: string;
  difficulty?: number;
  knowledge_point_ids?: string[];
  review_status?: "draft" | "approved";
}

export interface UpdateQuestionInput {
  stem?: string;
  answer_payload?: Record<string, unknown>;
  options?: QuestionOptionInput[];
  analysis?: string | null;
  difficulty?: number | null;
  knowledge_point_ids?: string[];
}

export interface WrongQuestion {
  id: string;
  question_id: string;
  question_type: QuestionType;
  stem: string;
  project_id: string | null;
  wrong_count: number;
  consecutive_correct: number;
  status: WrongQuestionStatus;
  last_wrong_at: string | null;
  mastered_at: string | null;
  created_at: string;
  updated_at: string;
  knowledge_points: KnowledgePointRef[];
}

export interface WrongQuestionListData {
  items: WrongQuestion[];
  total: number;
}

export interface WrongQuestionQuery {
  page?: number;
  page_size?: number;
  status?: WrongQuestionStatus | "all";
  project_id?: string;
  content_id?: string;
}

// ==================== API ====================

export function fetchQuestions(query: QuestionQuery = {}): Promise<QuestionListData> {
  return request<QuestionListData>({url: "/questions", method: "GET", params: query});
}

export function fetchQuestion(id: string): Promise<QuestionDetail> {
  return request<QuestionDetail>({url: `/questions/${id}`, method: "GET"});
}

export function createQuestion(input: CreateQuestionInput): Promise<QuestionDetail> {
  return request<QuestionDetail>({url: "/questions", method: "POST", data: input});
}

export function updateQuestion(id: string, input: UpdateQuestionInput): Promise<QuestionDetail> {
  return request<QuestionDetail>({url: `/questions/${id}`, method: "PATCH", data: input});
}

export function archiveQuestion(id: string): Promise<QuestionDetail> {
  return request<QuestionDetail>({url: `/questions/${id}`, method: "DELETE"});
}

export function fetchQuestionVersions(id: string): Promise<QuestionVersionListData> {
  return request<QuestionVersionListData>({
    url: `/questions/${id}/versions`,
    method: "GET",
  });
}

export function reviewQuestion(
  id: string,
  action: "submit" | "approve" | "reject",
  reason?: string,
): Promise<QuestionDetail> {
  return request<QuestionDetail>({
    url: `/questions/${id}/review`,
    method: "POST",
    data: {action, reason},
  });
}

export function fetchWrongQuestions(query: WrongQuestionQuery = {}): Promise<WrongQuestionListData> {
  return request<WrongQuestionListData>({
    url: "/wrong-questions",
    method: "GET",
    params: query,
  });
}

export function joinWrongQuestion(input: {
  question_id: string;
  project_id?: string;
}): Promise<WrongQuestion> {
  return request<WrongQuestion>({
    url: "/wrong-questions",
    method: "POST",
    data: input,
  });
}

export function updateWrongQuestion(
  id: string,
  status: WrongQuestionStatus,
): Promise<WrongQuestion> {
  return request<WrongQuestion>({
    url: `/wrong-questions/${id}`,
    method: "PATCH",
    data: {status},
  });
}
// ==================== 题组（M08 Phase 2） ====================

export type QuestionSetType = "manual" | "auto" | "wrong_book";

export interface QuestionSetItem {
  question_id: string;
  question_type: QuestionType;
  stem: string;
  sequence_no: number;
}

export interface QuestionSetSummary {
  id: string;
  project_id: string | null;
  title: string;
  description: string | null;
  set_type: QuestionSetType;
  item_count: number;
  created_at: string;
  updated_at: string;
}

export interface QuestionSetDetail {
  id: string;
  project_id: string | null;
  title: string;
  description: string | null;
  set_type: QuestionSetType;
  items: QuestionSetItem[];
  created_at: string;
  updated_at: string;
}

export interface QuestionSetListData {
  items: QuestionSetSummary[];
  total: number;
}

export interface QuestionSetQuery {
  page?: number;
  page_size?: number;
  project_id?: string;
  set_type?: QuestionSetType;
}

export interface CreateQuestionSetInput {
  title: string;
  description?: string;
  project_id?: string;
  question_ids?: string[];
}

export interface UpdateQuestionSetInput {
  title?: string;
  description?: string | null;
  project_id?: string | null;
}

export function fetchQuestionSets(query: QuestionSetQuery = {}): Promise<QuestionSetListData> {
  return request<QuestionSetListData>({url: "/question-sets", method: "GET", params: query});
}

export function fetchQuestionSet(id: string): Promise<QuestionSetDetail> {
  return request<QuestionSetDetail>({url: `/question-sets/${id}`, method: "GET"});
}

export function createQuestionSet(input: CreateQuestionSetInput): Promise<QuestionSetDetail> {
  return request<QuestionSetDetail>({url: "/question-sets", method: "POST", data: input});
}

export function updateQuestionSet(
  id: string,
  input: UpdateQuestionSetInput,
): Promise<QuestionSetDetail> {
  return request<QuestionSetDetail>({url: `/question-sets/${id}`, method: "PATCH", data: input});
}

export function deleteQuestionSet(id: string): Promise<void> {
  return request<void>({url: `/question-sets/${id}`, method: "DELETE"});
}

export function replaceQuestionSetItems(
  id: string,
  questionIds: string[],
): Promise<QuestionSetDetail> {
  return request<QuestionSetDetail>({
    url: `/question-sets/${id}/items`,
    method: "PUT",
    data: {question_ids: questionIds},
  });
}
