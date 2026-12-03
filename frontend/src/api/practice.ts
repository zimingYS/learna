import {request} from "./http";
import type {QuestionType} from "./question";

// ==================== 类型 ====================

export type PracticeMode =
  | "knowledge_point"
  | "random"
  | "wrong_question"
  | "custom"
  | "question_set"
  | "timed";

export type PracticeSessionStatus = "in_progress" | "completed" | "abandoned";
export type PracticeGradedBy = "auto" | "self" | "ai_assisted" | "user_corrected";

export interface PracticeSession {
  id: string;
  mode: PracticeMode;
  project_id: string | null;
  content_id: string | null;
  question_set_id: string | null;
  time_limit_seconds: number | null;
  status: PracticeSessionStatus;
  started_at: string;
  finished_at: string | null;
  total_questions: number;
  answered_count: number;
  correct_count: number;
  learning_session_id: string | null;
}

export interface PracticeOption {
  option_key: string;
  content: string;
  sequence_no: number;
  is_correct?: boolean;
}

export interface PracticeQuestion {
  question_id: string;
  version_id: string;
  sequence_no: number;
  question_type: QuestionType;
  stem: string;
  options: PracticeOption[];
  knowledge_point_ids: string[];
}

export interface PracticeStartData {
  session: PracticeSession;
  questions: PracticeQuestion[];
}

export interface SubmitAnswerResult {
  question_id: string;
  is_correct: boolean | null;
  score: number | null;
  max_score: number | null;
  graded_by: PracticeGradedBy | null;
  requires_self_grading: boolean;
  correct_answer: Record<string, unknown>;
  analysis: string | null;
  answered_count: number;
  correct_count: number;
  session_status: PracticeSessionStatus;
}

export interface GradeAnswerResult {
  question_id: string;
  score: number;
  max_score: number;
  graded_by: PracticeGradedBy;
}

export interface PracticeAnswerDetail {
  question_id: string;
  version_id: string;
  sequence_no: number;
  question_type: QuestionType;
  stem: string;
  options: PracticeOption[];
  knowledge_point_ids: string[];
  user_answer: Record<string, unknown> | null;
  correct_answer: Record<string, unknown> | null;
  is_correct: boolean | null;
  score: number | null;
  max_score: number | null;
  graded_by: PracticeGradedBy | null;
  analysis: string | null;
  answered_at: string | null;
  duration_seconds: number | null;
}

export interface PracticeResultData {
  session: PracticeSession;
  answers: PracticeAnswerDetail[];
}

export interface PracticeSessionListData {
  items: PracticeSession[];
  total: number;
}

export interface StartPracticeInput {
  mode: PracticeMode;
  content_id?: string;
  project_id?: string;
  question_ids?: string[];
  question_count?: number;
  question_set_id?: string;
  time_limit_seconds?: number;
  learning_session_id?: string;
}

export interface SubmitAnswerInput {
  question_id: string;
  answer: Record<string, unknown>;
  duration_seconds?: number;
}

export interface PracticeSessionQuery {
  page?: number;
  page_size?: number;
  status?: PracticeSessionStatus;
  mode?: PracticeMode;
  project_id?: string;
  content_id?: string;
}

// ==================== API ====================

export function startPractice(input: StartPracticeInput): Promise<PracticeStartData> {
  return request<PracticeStartData>({
    url: "/practice-sessions",
    method: "POST",
    data: input,
  });
}

export function fetchPracticeSessions(
  query: PracticeSessionQuery = {},
): Promise<PracticeSessionListData> {
  return request<PracticeSessionListData>({
    url: "/practice-sessions",
    method: "GET",
    params: query,
  });
}

export function fetchPracticeResult(id: string): Promise<PracticeResultData> {
  return request<PracticeResultData>({
    url: `/practice-sessions/${id}`,
    method: "GET",
  });
}

export function submitPracticeAnswer(
  sessionId: string,
  input: SubmitAnswerInput,
): Promise<SubmitAnswerResult> {
  return request<SubmitAnswerResult>({
    url: `/practice-sessions/${sessionId}/answers`,
    method: "POST",
    data: input,
  });
}

export function submitPracticeSession(id: string): Promise<PracticeSession> {
  return request<PracticeSession>({
    url: `/practice-sessions/${id}/submit`,
    method: "POST",
  });
}
export function abandonPracticeSession(id: string): Promise<PracticeSession> {
  return request<PracticeSession>({
    url: `/practice-sessions/${id}/abandon`,
    method: "POST",
  });
}

export function gradePracticeAnswer(
  sessionId: string,
  questionId: string,
  score: number,
): Promise<GradeAnswerResult> {
  return request<GradeAnswerResult>({
    url: `/practice-sessions/${sessionId}/answers/${questionId}/grade`,
    method: "POST",
    data: {score},
  });
}
