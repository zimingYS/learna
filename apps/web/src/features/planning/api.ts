import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type TaskSummary = Schemas["Task"];
export type PlanProjectRef = Schemas["ProjectRef"];
export type PlanItem = Schemas["PlanItem"];
export type PlanResponse = Schemas["PlanResponse"];

export function getPlan(input: {
  date?: string;
  projectId?: string;
} = {}): Promise<PlanResponse> {
  const params = new URLSearchParams();
  if (input.date) {
    params.set("date", input.date);
  }
  if (input.projectId) {
    params.set("projectId", input.projectId);
  }
  const query = params.toString();
  return apiRequest<PlanResponse>(`/plan${query ? `?${query}` : ""}`);
}

export function setQaMode(date: string, enabled: boolean): Promise<PlanResponse> {
  return apiRequest<PlanResponse>("/plan/qa-mode", {
    method: "PUT",
    body: { date, enabled },
  });
}

export function createPlanItem(taskId: string, plannedFor: string): Promise<PlanItem> {
  return apiRequest<PlanItem>("/plan-items", {
    method: "POST",
    body: { taskId, plannedFor },
  });
}

export function updatePlanItem(planItemId: string, plannedFor: string): Promise<PlanItem> {
  return apiRequest<PlanItem>(`/plan-items/${encodeURIComponent(planItemId)}`, {
    method: "PATCH",
    body: { plannedFor },
  });
}

export function completePlanItem(planItemId: string): Promise<PlanItem> {
  return apiRequest<PlanItem>(`/plan-items/${encodeURIComponent(planItemId)}/complete`, {
    method: "POST",
  });
}

export function pinPlanItem(planItemId: string): Promise<PlanItem> {
  return apiRequest<PlanItem>(`/plan-items/${encodeURIComponent(planItemId)}/pin`, {
    method: "POST",
  });
}

export function unpinPlanItem(planItemId: string): Promise<PlanItem> {
  return apiRequest<PlanItem>(`/plan-items/${encodeURIComponent(planItemId)}/pin`, {
    method: "DELETE",
  });
}

export function cancelPlanItem(planItemId: string): Promise<void> {
  return apiRequest<void>(`/plan-items/${encodeURIComponent(planItemId)}`, {
    method: "DELETE",
  });
}
