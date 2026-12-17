import { apiRequest } from "../../shared/api/client";

export type PrivacyLevel = "p0" | "p1" | "p2";

export interface AccountAiSettings {
  allowInternalAi: boolean;
  allowExternalAi: boolean;
}

export interface PrivacyGrant {
  id: string;
  projectId: string;
  purpose: string;
  fieldScope: string;
  grantedAt: string;
  revokedAt: string | null;
}

export interface AuditEntry {
  id: string;
  action: string;
  objectType: string | null;
  objectId: string | null;
  actor: string;
  detail: unknown;
  createdAt: string;
}

export interface ProjectPrivacy {
  projectId: string;
  level: PrivacyLevel;
  grants: PrivacyGrant[];
  audit: AuditEntry[];
}

export interface AiMemory {
  id: string;
  projectId: string | null;
  content: string;
  sourceSessionId: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface MemoryList {
  items: AiMemory[];
}

export function getAccountAiSettings(): Promise<AccountAiSettings> {
  return apiRequest<AccountAiSettings>("/account/ai-settings");
}

export function updateAccountAiSettings(
  input: Partial<AccountAiSettings>,
): Promise<AccountAiSettings> {
  return apiRequest<AccountAiSettings>("/account/ai-settings", {
    method: "PUT",
    body: input,
  });
}

export function getProjectPrivacy(projectId: string): Promise<ProjectPrivacy> {
  return apiRequest<ProjectPrivacy>(`/projects/${projectId}/privacy`);
}

export function updateProjectPrivacy(
  projectId: string,
  level: PrivacyLevel,
): Promise<ProjectPrivacy> {
  return apiRequest<ProjectPrivacy>(`/projects/${projectId}/privacy`, {
    method: "PUT",
    body: { level },
  });
}

export function grantProjectPrivacy(
  projectId: string,
  purpose: "internal_ai" | "external_ai",
): Promise<PrivacyGrant> {
  return apiRequest<PrivacyGrant>(`/projects/${projectId}/privacy/grants`, {
    method: "POST",
    body: { purpose },
  });
}

export function revokeProjectPrivacy(projectId: string, grantId: string): Promise<void> {
  return apiRequest<void>(`/projects/${projectId}/privacy/grants/${grantId}`, {
    method: "DELETE",
  });
}

export function listMemories(projectId?: string): Promise<MemoryList> {
  const query = projectId ? `?projectId=${encodeURIComponent(projectId)}` : "";
  return apiRequest<MemoryList>(`/ai/memories${query}`);
}

export function createMemory(input: {
  content: string;
  projectId?: string | null;
}): Promise<AiMemory> {
  return apiRequest<AiMemory>("/ai/memories", {
    method: "POST",
    body: input,
  });
}

export function updateMemory(memoryId: string, content: string): Promise<AiMemory> {
  return apiRequest<AiMemory>(`/ai/memories/${memoryId}`, {
    method: "PATCH",
    body: { content },
  });
}

export function deleteMemory(memoryId: string): Promise<void> {
  return apiRequest<void>(`/ai/memories/${memoryId}`, { method: "DELETE" });
}
