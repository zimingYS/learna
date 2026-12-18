import { apiRequest } from "../../shared/api/client";

export interface Question {
  id: string;
  projectId: string | null;
  knowledgePointId: string | null;
  questionType: string;
  body: string;
  options: string[];
  difficulty: number;
  scoringRubric: string | null;
  source: string;
  status: string;
  hasCard: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface QuestionDetail extends Question {
  answer: unknown;
  explanation: string;
}

export interface Card {
  id: string;
  questionId: string;
  projectId: string | null;
  knowledgePointId: string | null;
  kind: string;
  state: string;
  dueDate: string;
  stability: number;
  difficulty: number;
  elapsedDays: number;
  scheduledDays: number;
  reps: number;
  lapses: number;
  lastReviewedAt: string | null;
}

export interface ReviewItem {
  cardId: string;
  question: Question;
  kind: string;
  state: string;
  dueDate: string;
  overdueDays: number;
}

export interface ReviewQueue {
  today: string;
  dueCount: number;
  overdueCount: number;
  newAvailable: number;
  due: ReviewItem[];
  newCards: ReviewItem[];
  settings: ReviewSettings;
  estimatedMinutes: number;
}

export interface ReviewSettings {
  desiredRetention: number;
  newCardsPerDay: number;
  reviewsPerDay: number;
}

export interface AttemptResult {
  attemptId: string;
  questionId: string;
  feedback: {
    correct: boolean | null;
    scorePercent: number | null;
    answer: unknown;
    explanation: string;
    rating: number | null;
    status: string;
  };
  nextDueDate: string | null;
}

export interface WrongQuestion {
  questionId: string;
  question: Question;
  status: string;
  wrongCount: number;
  note: string;
}

export function listQuestions(params?: { projectId?: string }): Promise<{ items: Question[] }> {
  const query = params?.projectId ? `?projectId=${encodeURIComponent(params.projectId)}` : "";
  return apiRequest(`/questions${query}`);
}

export function createQuestion(input: {
  projectId?: string;
  knowledgePointId?: string;
  questionType: string;
  body: string;
  options?: string[];
  answer?: unknown;
  explanation?: string;
  difficulty?: number;
}): Promise<QuestionDetail> {
  return apiRequest("/questions", { method: "POST", body: input });
}

export function getQuestion(questionId: string): Promise<QuestionDetail> {
  return apiRequest(`/questions/${encodeURIComponent(questionId)}`);
}

export function createCard(questionId: string): Promise<Card> {
  return apiRequest("/cards", { method: "POST", body: { questionId } });
}

export function attemptQuestion(
  questionId: string,
  input: { answer?: unknown; rating?: number; durationSeconds?: number; scorePercent?: number },
): Promise<AttemptResult> {
  return apiRequest(`/questions/${encodeURIComponent(questionId)}/attempts`, {
    method: "POST",
    body: input,
  });
}

export function getReviewQueue(): Promise<ReviewQueue> {
  return apiRequest("/reviews/queue");
}

export function getReviewSettings(): Promise<ReviewSettings> {
  return apiRequest("/reviews/settings");
}

export function updateReviewSettings(input: Partial<ReviewSettings>): Promise<ReviewSettings> {
  return apiRequest("/reviews/settings", { method: "PUT", body: input });
}

export function listWrongQuestions(): Promise<{ items: WrongQuestion[] }> {
  return apiRequest("/wrong-questions");
}

export function updateWrongQuestion(
  questionId: string,
  input: { status?: string; note?: string },
): Promise<WrongQuestion> {
  return apiRequest(`/wrong-questions/${encodeURIComponent(questionId)}`, {
    method: "PATCH",
    body: input,
  });
}
