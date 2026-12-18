import { apiDownload, apiRequest } from "../../shared/api/client";
import { saveBlob } from "../attachments/api";

export interface ArchiveShare {
  id: string;
  sourceProjectId: string;
  targetProjectId: string;
  sourceProjectName: string;
  targetProjectName: string;
  viewAllowed: boolean;
  aiRead: boolean;
  entryIds: string[];
  createdAt: string;
  updatedAt: string;
  revokedAt: string | null;
}

export interface ArchiveAnnotation {
  id: string;
  projectId: string;
  shareId: string | null;
  entryId: string;
  body: string;
  createdAt: string;
  updatedAt: string;
}

export interface SharedEntryView {
  shareId: string;
  sourceProjectId: string;
  sourceProjectName: string;
  aiRead: boolean;
  recordId: string;
  entryId: string;
  content: string;
  minutes: number;
  learnedOn: string;
  occurredAt: string;
  annotations: ArchiveAnnotation[];
}

export interface UnavailableSharedEntry {
  shareId: string | null;
  sourceProjectId: string | null;
  sourceProjectName: string | null;
  entryId: string;
  annotations: ArchiveAnnotation[];
}

export interface SharedEntryList {
  items: SharedEntryView[];
  unavailable: UnavailableSharedEntry[];
}

export interface CopySharedEntryResult {
  recordId: string;
  entryId: string;
  learnedOn: string;
}

export interface ExportJob {
  id: string;
  projectId: string | null;
  fileName: string;
  status: string;
  filters: Record<string, unknown>;
  sizeBytes: number;
  createdAt: string;
  expiresAt: string;
}

export interface CreateArchiveShareInput {
  sourceProjectId: string;
  targetProjectId: string;
  entryIds: string[];
  aiRead: boolean;
}

export function createShare(input: CreateArchiveShareInput): Promise<ArchiveShare> {
  return apiRequest<ArchiveShare>("/archive-shares", { method: "POST", body: input });
}

export function listShares(
  projectId: string,
  includeRevoked = false,
): Promise<ArchiveShare[]> {
  const query = includeRevoked ? "?includeRevoked=true" : "";
  return apiRequest<{ items: ArchiveShare[] }>(
    `/projects/${encodeURIComponent(projectId)}/archive-shares${query}`,
  ).then((response) => response.items);
}

export function revokeShare(shareId: string): Promise<void> {
  return apiRequest<void>(`/archive-shares/${encodeURIComponent(shareId)}`, {
    method: "DELETE",
  });
}

export function listSharedEntries(projectId: string): Promise<SharedEntryList> {
  return apiRequest<SharedEntryList>(`/projects/${encodeURIComponent(projectId)}/shared-entries`);
}

export function createShareAnnotation(
  shareId: string,
  entryId: string,
  body: string,
): Promise<ArchiveAnnotation> {
  return apiRequest<ArchiveAnnotation>(
    `/archive-shares/${encodeURIComponent(shareId)}/annotations`,
    { method: "POST", body: { entryId, body } },
  );
}

export function deleteShareAnnotation(annotationId: string): Promise<void> {
  return apiRequest<void>(`/archive-annotations/${encodeURIComponent(annotationId)}`, {
    method: "DELETE",
  });
}

export function copySharedEntry(
  projectId: string,
  entryId: string,
  learnedOn: string,
): Promise<CopySharedEntryResult> {
  return apiRequest<CopySharedEntryResult>(
    `/projects/${encodeURIComponent(projectId)}/archive-copies`,
    { method: "POST", body: { entryId, learnedOn } },
  );
}

export function listExports(): Promise<ExportJob[]> {
  return apiRequest<{ items: ExportJob[] }>("/exports").then((response) => response.items);
}

export function createExport(input: {
  projectId?: string | null;
  from?: string;
  to?: string;
  includeP0?: boolean;
}): Promise<ExportJob> {
  return apiRequest<ExportJob>("/exports", { method: "POST", body: input });
}

export function deleteExport(exportId: string): Promise<void> {
  return apiRequest<void>(`/exports/${encodeURIComponent(exportId)}`, { method: "DELETE" });
}

export async function downloadExport(job: ExportJob): Promise<void> {
  const { blob, fileName } = await apiDownload(`/exports/${encodeURIComponent(job.id)}/download`);
  saveBlob(blob, fileName ?? job.fileName);
}
