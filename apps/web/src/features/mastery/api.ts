import { apiRequest } from "../../shared/api/client";

export interface KnowledgePoint {
  id: string;
  name: string;
  description: string;
  aliases: string[];
  createdAt: string;
  updatedAt: string;
}

export interface MasteryView {
  knowledgePointId: string;
  name: string;
  score: number;
  level: string;
  levelRank: number;
  needsReview: boolean;
  fullyMastered: boolean;
  pendingRetest: boolean;
  evidenceCount: number;
  lastEvidenceOn: string | null;
  channelScores: { t: number; s: number; r: number };
  algorithmVersion: string;
}

export interface GoalKnowledgePoint {
  knowledgePointId: string;
  name: string;
  targetLevel: number;
  weight: number;
  currentScore: number | null;
  currentLevel: string;
  needsReview: boolean;
  achieved: boolean;
}

export function listKnowledgePoints(): Promise<{ items: KnowledgePoint[] }> {
  return apiRequest("/knowledge-points");
}

export function createKnowledgePoint(input: {
  name: string;
  description?: string;
  aliases?: string[];
}): Promise<KnowledgePoint> {
  return apiRequest("/knowledge-points", { method: "POST", body: input });
}

export function listMastery(): Promise<MasteryView[]> {
  return apiRequest("/mastery");
}

export function addEvidence(
  knowledgePointId: string,
  input: { channel: string; scorePercent: number; quality?: number; source?: string; sourceLabel?: string },
): Promise<{ mastery: MasteryView }> {
  return apiRequest(`/knowledge-points/${encodeURIComponent(knowledgePointId)}/evidence`, {
    method: "POST",
    body: input,
  });
}

export function projectMastery(
  projectId: string,
): Promise<{ projectId: string; items: MasteryView[] }> {
  return apiRequest(`/projects/${encodeURIComponent(projectId)}/mastery`);
}

export function setGoalKnowledgePoints(
  goalId: string,
  items: { knowledgePointId: string; targetLevel: number; weight: number }[],
): Promise<GoalKnowledgePoint[]> {
  return apiRequest(`/goals/${encodeURIComponent(goalId)}/knowledge-points`, {
    method: "PUT",
    body: { items },
  });
}

export function linkProjectKnowledgePoint(
  projectId: string,
  knowledgePointId: string,
  note?: string,
): Promise<void> {
  return apiRequest(`/projects/${encodeURIComponent(projectId)}/knowledge-points`, {
    method: "POST",
    body: { knowledgePointId, ...(note ? { note } : {}) },
  });
}

export function unlinkProjectKnowledgePoint(
  projectId: string,
  knowledgePointId: string,
): Promise<void> {
  return apiRequest(
    `/projects/${encodeURIComponent(projectId)}/knowledge-points/${encodeURIComponent(knowledgePointId)}`,
    { method: "DELETE" },
  );
}

export function confirmEvidence(evidenceId: string, scorePercent?: number): Promise<unknown> {
  return apiRequest(`/mastery/evidence/${encodeURIComponent(evidenceId)}/confirm`, {
    method: "POST",
    body: scorePercent === undefined ? {} : { scorePercent },
  });
}

export function invalidateEvidence(evidenceId: string, reason: string): Promise<unknown> {
  return apiRequest(`/mastery/evidence/${encodeURIComponent(evidenceId)}/invalidate`, {
    method: "POST",
    body: { reason },
  });
}
