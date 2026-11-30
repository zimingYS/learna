import {request} from "./http";

// ==================== 类型 ====================

export type LifeRecordType = "sleep" | "exercise" | "meal" | "body";
export type MealType = "breakfast" | "lunch" | "dinner" | "snack";
export type ConsentCategory = "all" | "sleep" | "exercise" | "meal" | "body";

export interface LifeRecord {
  id: string;
  record_type: LifeRecordType;
  record_date: string | null;
  measured_at: string | null;
  sleep_start_at: string | null;
  wake_at: string | null;
  duration_minutes: number | null;
  exercise_type: string | null;
  distance_meters: number | null;
  meal_type: MealType | null;
  content: string | null;
  weight_kg: number | null;
  note: string | null;
  created_at: string;
  updated_at: string | null;
}

export interface LifeRecordListData {
  items: LifeRecord[];
  total: number;
}

export interface LifeRecordQuery {
  type: LifeRecordType;
  from?: string;
  to?: string;
  page?: number;
  page_size?: number;
}

export interface LifeRecordInput {
  record_date?: string;
  sleep_start_at?: string;
  wake_at?: string;
  duration_minutes?: number;
  exercise_type?: string;
  distance_meters?: number;
  meal_type?: MealType;
  content?: string;
  measured_at?: string;
  weight_kg?: number;
  note?: string;
}

export interface LifeConsentItem {
  category: ConsentCategory;
  granted: boolean;
  purpose: string | null;
  granted_at: string | null;
  revoked_at: string | null;
}

export interface LifeConsentListData {
  items: LifeConsentItem[];
}

export interface LifeConsentInput {
  granted: boolean;
  purpose?: string;
}

export interface LifeImportResult {
  record_type: LifeRecordType;
  imported: number;
}

// ==================== API ====================

export function fetchLifeRecords(query: LifeRecordQuery): Promise<LifeRecordListData> {
  return request<LifeRecordListData>({url: "/life-records", method: "GET", params: query});
}

export function fetchLifeRecord(id: string, type: LifeRecordType): Promise<LifeRecord> {
  return request<LifeRecord>({
    url: `/life-records/${id}`,
    method: "GET",
    params: {type},
  });
}

export function createLifeRecord(
  type: LifeRecordType,
  input: LifeRecordInput,
): Promise<LifeRecord> {
  return request<LifeRecord>({
    url: "/life-records",
    method: "POST",
    params: {type},
    data: input,
  });
}

export function updateLifeRecord(
  id: string,
  type: LifeRecordType,
  input: LifeRecordInput,
): Promise<LifeRecord> {
  return request<LifeRecord>({
    url: `/life-records/${id}`,
    method: "PATCH",
    params: {type},
    data: input,
  });
}

export function deleteLifeRecord(id: string, type: LifeRecordType): Promise<null> {
  return request<null>({
    url: `/life-records/${id}`,
    method: "DELETE",
    params: {type},
  });
}

export function importLifeRecords(
  type: LifeRecordType,
  contentType: "application/json" | "text/csv",
  body: string,
): Promise<LifeImportResult> {
  return request<LifeImportResult>({
    url: "/life-records/import",
    method: "POST",
    params: {type},
    data: body,
    headers: {"Content-Type": contentType},
  });
}

export function fetchLifeConsents(): Promise<LifeConsentListData> {
  return request<LifeConsentListData>({url: "/life-consents", method: "GET"});
}

export function upsertLifeConsent(
  category: ConsentCategory,
  input: LifeConsentInput,
): Promise<LifeConsentItem> {
  return request<LifeConsentItem>({
    url: `/life-consents/${category}`,
    method: "PUT",
    data: input,
  });
}
