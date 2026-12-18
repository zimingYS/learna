import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type KbFolder = Schemas["KbFolder"];
export type KbDocumentSummary = Schemas["KbDocumentSummary"];
export type KbDocument = Schemas["KbDocument"];
export type KbSearchItem = Schemas["KbSearchItem"];
export type KbDocumentVersion = Schemas["KbDocumentVersion"];
export type KbAnnotation = Schemas["V05KbAnnotation"];
export type KbDocumentRef = Schemas["V05KbDocumentRef"];
export type KbTree = Omit<Schemas["KbTree"], "references"> & {
  references: KbDocumentRef[];
};
export type KbVersionList = { items: KbDocumentVersion[] };
export type KbAnnotationList = { items: KbAnnotation[] };
export type KbDocumentList = { items: KbDocumentSummary[] };
export type KbDocumentReferencingProject = { projectId: string; name: string };
export type KbDocumentReferenceList = { items: KbDocumentReferencingProject[] };

export type CreateFolderRequest = Schemas["CreateFolderRequest"];
export type UpdateFolderRequest = Schemas["UpdateFolderRequest"];
export type CreateDocumentRequest = Schemas["CreateDocumentRequest"];
export type UpdateDocumentRequest = Schemas["UpdateDocumentRequest"];
export interface PublishDocumentInput {
  expectedVersion?: number;
  changeNote?: string;
  attachmentId?: string;
}
export interface RestoreVersionInput {
  version: number;
  expectedVersion?: number;
  changeNote?: string;
}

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

export function deleteDocument(documentId: string, confirm = false): Promise<void> {
  const query = confirm ? "?confirm=true" : "";
  return apiRequest<void>(`/kb/documents/${encodeURIComponent(documentId)}${query}`, {
    method: "DELETE",
  });
}

export function getPublicKbTree(): Promise<KbTree> {
  return apiRequest<KbTree>("/kb/public/tree");
}

export function createPublicFolder(input: CreateFolderRequest): Promise<KbFolder> {
  return apiRequest<KbFolder>("/kb/public/folders", { method: "POST", body: input });
}

export function createPublicDocument(input: CreateDocumentRequest): Promise<KbDocument> {
  return apiRequest<KbDocument>("/kb/public/documents", { method: "POST", body: input });
}

export function listRecycle(): Promise<KbDocumentSummary[]> {
  return apiRequest<KbDocumentList>("/kb/recycle").then((response) => response.items);
}

export function restoreFromRecycle(documentId: string): Promise<KbDocument> {
  return apiRequest<KbDocument>(`/kb/recycle/${encodeURIComponent(documentId)}/restore`, {
    method: "POST",
  });
}

export function purgeDocument(documentId: string): Promise<void> {
  return apiRequest<void>(`/kb/recycle/${encodeURIComponent(documentId)}`, {
    method: "DELETE",
  });
}

export function listVersions(documentId: string): Promise<KbDocumentVersion[]> {
  return apiRequest<KbVersionList>(
    `/kb/documents/${encodeURIComponent(documentId)}/versions`,
  ).then((response) => response.items);
}

export function publishDocument(
  documentId: string,
  input: PublishDocumentInput = {},
): Promise<KbDocumentVersion> {
  return apiRequest<KbDocumentVersion>(
    `/kb/documents/${encodeURIComponent(documentId)}/publish`,
    { method: "POST", body: input },
  );
}

export function restoreVersion(
  documentId: string,
  input: RestoreVersionInput,
): Promise<KbDocumentVersion> {
  return apiRequest<KbDocumentVersion>(
    `/kb/documents/${encodeURIComponent(documentId)}/versions/restore`,
    { method: "POST", body: input },
  );
}

export function listDocumentReferences(
  documentId: string,
): Promise<KbDocumentReferencingProject[]> {
  return apiRequest<KbDocumentReferenceList>(
    `/kb/documents/${encodeURIComponent(documentId)}/references`,
  ).then((response) => response.items);
}

export function makeDocumentPublic(documentId: string): Promise<KbDocument> {
  return apiRequest<KbDocument>(
    `/kb/documents/${encodeURIComponent(documentId)}/make-public`,
    { method: "POST" },
  );
}

export function addKbReference(projectId: string, documentId: string): Promise<KbTree> {
  return apiRequest<KbTree>(`/projects/${encodeURIComponent(projectId)}/kb/references`, {
    method: "POST",
    body: { documentId },
  });
}

export function removeKbReference(projectId: string, documentId: string): Promise<void> {
  return apiRequest<void>(
    `/projects/${encodeURIComponent(projectId)}/kb/references/${encodeURIComponent(documentId)}`,
    { method: "DELETE" },
  );
}

export function listAnnotations(projectId: string, documentId: string): Promise<KbAnnotation[]> {
  return apiRequest<KbAnnotationList>(
    `/projects/${encodeURIComponent(projectId)}/kb/documents/${encodeURIComponent(documentId)}/annotations`,
  ).then((response) => response.items);
}

export function createAnnotation(
  projectId: string,
  documentId: string,
  body: string,
): Promise<KbAnnotation> {
  return apiRequest<KbAnnotation>(
    `/projects/${encodeURIComponent(projectId)}/kb/documents/${encodeURIComponent(documentId)}/annotations`,
    { method: "POST", body: { body } },
  );
}

export function updateAnnotation(annotationId: string, body: string): Promise<KbAnnotation> {
  return apiRequest<KbAnnotation>(`/kb/annotations/${encodeURIComponent(annotationId)}`, {
    method: "PATCH",
    body: { body },
  });
}

export function deleteAnnotation(annotationId: string): Promise<void> {
  return apiRequest<void>(`/kb/annotations/${encodeURIComponent(annotationId)}`, {
    method: "DELETE",
  });
}
