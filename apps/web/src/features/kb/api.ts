import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type KbFolder = Schemas["KbFolder"];
export type KbDocumentSummary = Schemas["KbDocumentSummary"];
export type KbDocument = Schemas["KbDocument"];
export type KbTree = Schemas["KbTree"];
export type KbSearchItem = Schemas["KbSearchItem"];

export type CreateFolderRequest = Schemas["CreateFolderRequest"];
export type UpdateFolderRequest = Schemas["UpdateFolderRequest"];
export type CreateDocumentRequest = Schemas["CreateDocumentRequest"];
export type UpdateDocumentRequest = Schemas["UpdateDocumentRequest"];

export function getKbTree(projectId: string): Promise<KbTree> {
  return apiRequest<KbTree>(`/projects/${encodeURIComponent(projectId)}/kb/tree`);
}

export function searchKb(projectId: string, query: string): Promise<KbSearchItem[]> {
  const params = new URLSearchParams({ q: query });
  return apiRequest<Schemas["KbSearchResponse"]>(
    `/projects/${encodeURIComponent(projectId)}/kb/search?${params.toString()}`,
  ).then((response) => response.items);
}

export function createFolder(
  projectId: string,
  input: CreateFolderRequest,
): Promise<KbFolder> {
  return apiRequest<KbFolder>(`/projects/${encodeURIComponent(projectId)}/kb/folders`, {
    method: "POST",
    body: input,
  });
}

export function updateFolder(
  folderId: string,
  input: UpdateFolderRequest,
): Promise<KbFolder> {
  return apiRequest<KbFolder>(`/kb/folders/${encodeURIComponent(folderId)}`, {
    method: "PATCH",
    body: input,
  });
}

export function deleteFolder(folderId: string): Promise<void> {
  return apiRequest<void>(`/kb/folders/${encodeURIComponent(folderId)}`, {
    method: "DELETE",
  });
}

export function getDocument(documentId: string): Promise<KbDocument> {
  return apiRequest<KbDocument>(`/kb/documents/${encodeURIComponent(documentId)}`);
}

export function createDocument(
  projectId: string,
  input: CreateDocumentRequest,
): Promise<KbDocument> {
  return apiRequest<KbDocument>(`/projects/${encodeURIComponent(projectId)}/kb/documents`, {
    method: "POST",
    body: input,
  });
}

export function updateDocument(
  documentId: string,
  input: UpdateDocumentRequest,
): Promise<KbDocument> {
  return apiRequest<KbDocument>(`/kb/documents/${encodeURIComponent(documentId)}`, {
    method: "PATCH",
    body: input,
  });
}

export function deleteDocument(documentId: string): Promise<void> {
  return apiRequest<void>(`/kb/documents/${encodeURIComponent(documentId)}`, {
    method: "DELETE",
  });
}
