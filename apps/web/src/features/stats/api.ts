import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type PlanCompletion = Schemas["PlanCompletion"];
export type PlanAdjustment = Schemas["PlanAdjustment"];
export type EstimateVariance = Schemas["EstimateVariance"];
export type ProjectMinutes = Schemas["ProjectMinutes"];
export type PeriodStats = Schemas["PeriodStats"];
export type OverviewGoal = Schemas["OverviewGoal"];
export type OverviewStats = Schemas["OverviewStats"];
export type ProjectPeriodStats = Schemas["ProjectPeriodStats"];
export type ProjectStats = Schemas["ProjectStats"];

export function getOverviewStats(): Promise<OverviewStats> {
  return apiRequest<OverviewStats>("/stats/overview");
}

export function getProjectStats(projectId: string): Promise<ProjectStats> {
  return apiRequest<ProjectStats>(`/projects/${encodeURIComponent(projectId)}/stats`);
}
