import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type Question = Schemas["Question"];
export type QuestionAttempt = Schemas["QuestionAttempt"];
export type MaterialRef = Schemas["MaterialRef"];
export type MaterialRefInput = Schemas["MaterialRefInput"];
export type AbilityEvidence = Schemas["AbilityEvidence"];
export type QaOverview = Schemas["QaOverview"];
export type CreateQuestionInput = Schemas["CreateQuestionRequest"];
export type ResolveQuestionInput = Schemas["ResolveQuestionRequest"];

export function listQuestions(filters: {
  status?: "open" | "resolved";
  projectId?: string;
} = {}): Promise<QaOverview> {
  const params = new URLSearchParams();
  if (filters.status) params.set("status", filters.status);
  if (filters.projectId) params.set("projectId", filters.projectId);
  const query = params.toString();
  return apiRequest<QaOverview>(`/learning-questions${query ? `?${query}` : ""}`);
}

export function createQuestion(input: CreateQuestionInput): Promise<Question> {
  return apiRequest<Question>("/learning-questions", { method: "POST", body: input });
}

export function addQuestionAttempt(questionId: string, note: string): Promise<Question> {
  return apiRequest<Question>(`/learning-questions/${encodeURIComponent(questionId)}/attempts`, {
    method: "POST",
    body: { note },
  });
}

export function updateQuestionMaterials(
  questionId: string,
  refs: MaterialRefInput[],
): Promise<Question> {
  return apiRequest<Question>(`/learning-questions/${encodeURIComponent(questionId)}/materials`, {
    method: "PUT",
    body: { refs },
  });
}

export function resolveQuestion(
  questionId: string,
  input: ResolveQuestionInput,
): Promise<Question> {
  return apiRequest<Question>(`/learning-questions/${encodeURIComponent(questionId)}/resolve`, {
    method: "POST",
    body: input,
  });
}

export function reopenQuestion(questionId: string): Promise<Question> {
  return apiRequest<Question>(`/learning-questions/${encodeURIComponent(questionId)}/reopen`, {
    method: "POST",
  });
}
