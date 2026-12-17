import { apiRequest } from "../../shared/api/client";

export type ReportType = "weekly" | "monthly" | "stage" | "project";

export interface AnalysisReport {
  id: string;
  projectId: string;
  reportType: ReportType;
  stageId: string | null;
  periodStart: string;
  periodEnd: string;
  title: string;
  contentMd: string;
  citations: unknown;
  risks: unknown;
  aiGenerated: boolean;
  model: string | null;
  kbDocumentId: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface ReportList {
  items: AnalysisReport[];
}

export interface ReportSettings {
  projectId: string;
  weeklyEnabled: boolean;
}

export function listReports(projectId: string): Promise<ReportList> {
  return apiRequest<ReportList>(`/projects/${projectId}/reports`);
}

export function generateReport(
  projectId: string,
  reportType: ReportType,
  stageId?: string,
): Promise<AnalysisReport> {
  return apiRequest<AnalysisReport>(`/projects/${projectId}/reports`, {
    method: "POST",
    body: { reportType, stageId },
  });
}

export function getReport(projectId: string, reportId: string): Promise<AnalysisReport> {
  return apiRequest<AnalysisReport>(`/projects/${projectId}/reports/${reportId}`);
}

export function getReportSettings(projectId: string): Promise<ReportSettings> {
  return apiRequest<ReportSettings>(`/projects/${projectId}/report-settings`);
}

export function updateReportSettings(
  projectId: string,
  weeklyEnabled: boolean,
): Promise<ReportSettings> {
  return apiRequest<ReportSettings>(`/projects/${projectId}/report-settings`, {
    method: "PUT",
    body: { weeklyEnabled },
  });
}
