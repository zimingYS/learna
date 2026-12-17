import { apiRequest } from "../../shared/api/client";

export interface GoalAiEvaluation {
  id: string;
  projectId: string;
  goalId: string;
  evidence: string;
  estimatedPercent: number;
  confidence: number;
  summary: string;
  status: "pending" | "accepted" | "rejected";
  model: string | null;
  createdAt: string;
  decidedAt: string | null;
}

export interface GoalAiEvaluationList {
  items: GoalAiEvaluation[];
}

export function listGoalEvaluations(
  projectId: string,
  goalId: string,
): Promise<GoalAiEvaluationList> {
  return apiRequest<GoalAiEvaluationList>(
    `/projects/${encodeURIComponent(projectId)}/ai/goals/${encodeURIComponent(goalId)}/evaluations`,
  );
}

export function createGoalEvaluation(
  projectId: string,
  goalId: string,
  evidence: string,
): Promise<GoalAiEvaluation> {
  return apiRequest<GoalAiEvaluation>(
    `/projects/${encodeURIComponent(projectId)}/ai/goals/${encodeURIComponent(goalId)}/evaluations`,
    { method: "POST", body: { evidence } },
  );
}

export function decideGoalEvaluation(
  projectId: string,
  evaluationId: string,
  accept: boolean,
): Promise<GoalAiEvaluation> {
  return apiRequest<GoalAiEvaluation>(
    `/projects/${encodeURIComponent(projectId)}/ai/goal-evaluations/${encodeURIComponent(evaluationId)}`,
    { method: "PATCH", body: { accept } },
  );
}
