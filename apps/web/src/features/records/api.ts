import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type RecordEntry = Schemas["RecordEntry"];
export type RecordItem = Schemas["Record"];
export type ArchiveEntry = Schemas["ArchiveEntry"];
export type ArchiveSection = Schemas["ArchiveSection"];
export type Archive = Schemas["Archive"];
export type SaveRecordEntryInput = Schemas["RecordEntryInput"];
export type CreateRecordInput = Schemas["CreateRecordRequest"];
export type UpdateRecordInput = Schemas["UpdateRecordRequest"];

export function createRecord(input: CreateRecordInput): Promise<RecordItem> {
  return apiRequest<RecordItem>("/records", { method: "POST", body: input });
}

export function getRecord(recordId: string): Promise<RecordItem> {
  return apiRequest<RecordItem>(`/records/${encodeURIComponent(recordId)}`);
}

export function updateRecord(recordId: string, input: UpdateRecordInput): Promise<RecordItem> {
  return apiRequest<RecordItem>(`/records/${encodeURIComponent(recordId)}`, {
    method: "PUT",
    body: input,
  });
}

export function getArchive(date: string): Promise<Archive> {
  return apiRequest<Archive>(`/archives/${encodeURIComponent(date)}`);
}
