import { apiRequest } from "../../shared/api/client";

export interface ChangeSetRow {
  id: string;
  projectId: string;
  sessionId: string | null;
  changeType: string;
  riskLevel: string;
  status: string;
  payload: unknown;
  result: unknown;
  error: string | null;
  createdAt: string;
  updatedAt: string;
  appliedAt: string | null;
  rejectedAt: string | null;
  undoneAt: string | null;
  expiresAt: string;
}

export interface ChangeSetList {
  items: ChangeSetRow[];
}

export interface PreauthItem {
  actionType: string;
  enabled: boolean;
  config: unknown;
  lastRunAt: string | null;
}

export interface PreauthList {
  items: PreauthItem[];
}

export function listChangeSets(projectId: string, status?: string): Promise<ChangeSetList> {
  const query = status ? `?status=${encodeURIComponent(status)}` : "";
  return apiRequest<ChangeSetList>(`/projects/${projectId}/ai/change-sets${query}`);
}

export function createPlanProposal(
  projectId: string,
  maxItems = 40,
): Promise<ChangeSetRow> {
  return apiRequest<ChangeSetRow>(`/projects/${projectId}/ai/plan-proposal`, {
    method: "POST",
    body: { maxItems },
  });
}

export function applyChangeSet(projectId: string, changeSetId: string): Promise<ChangeSetRow> {
  return apiRequest<ChangeSetRow>(`/projects/${projectId}/ai/change-sets/${changeSetId}/apply`, {
    method: "POST",
  });
}

export function rejectChangeSet(projectId: string, changeSetId: string): Promise<ChangeSetRow> {
  return apiRequest<ChangeSetRow>(`/projects/${projectId}/ai/change-sets/${changeSetId}/reject`, {
    method: "POST",
  });
}

export function undoChangeSet(projectId: string, changeSetId: string): Promise<ChangeSetRow> {
  return apiRequest<ChangeSetRow>(`/projects/${projectId}/ai/change-sets/${changeSetId}/undo`, {
    method: "POST",
    body: {},
  });
}

export function listPreauthorizations(projectId: string): Promise<PreauthList> {
  return apiRequest<PreauthList>(`/projects/${projectId}/ai/preauthorizations`);
}

export function updatePreauthorization(
  projectId: string,
  actionType: string,
  input: { enabled?: boolean; config?: unknown },
): Promise<PreauthItem> {
  return apiRequest<PreauthItem>(`/projects/${projectId}/ai/preauthorizations/${actionType}`, {
    method: "PUT",
    body: input,
  });
}

export function pausePreauthorizations(projectId: string): Promise<PreauthList> {
  return apiRequest<PreauthList>(`/projects/${projectId}/ai/preauthorizations/pause`, {
    method: "POST",
    body: {},
  });
}

export function runPreauthorization(
  projectId: string,
  actionType: string,
): Promise<ChangeSetRow | null> {
  return apiRequest<ChangeSetRow | null>(
    `/projects/${projectId}/ai/preauthorizations/${actionType}/run`,
    { method: "POST", body: {} },
  );
}
