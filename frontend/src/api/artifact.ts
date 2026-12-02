import {request} from "./http";

// ==================== 类型 ====================

export type ArtifactType =
  | "code_project"
  | "running_result"
  | "design_work"
  | "writing"
  | "audio"
  | "certificate"
  | "other";

export type ArtifactLinkType = "git_repo" | "commit" | "pull_request" | "demo" | "other";
export type Contribution = "primary" | "supporting";

export interface ArtifactLink {
  link_type: ArtifactLinkType;
  url: string;
  title: string | null;
  created_at: string;
}

export interface ArtifactContent {
  content_id: string;
  title: string;
  contribution: Contribution;
}

export interface ArtifactSummary {
  id: string;
  project_id: string;
  title: string;
  artifact_type: ArtifactType;
  link_count: number;
  content_count: number;
  created_at: string;
  updated_at: string;
}

export interface ArtifactDetail {
  id: string;
  project_id: string;
  title: string;
  description: string | null;
  artifact_type: ArtifactType;
  links: ArtifactLink[];
  contents: ArtifactContent[];
  created_at: string;
  updated_at: string;
}

export interface ArtifactListData {
  items: ArtifactSummary[];
  total: number;
}

export interface ArtifactContentListData {
  items: ArtifactContent[];
  total: number;
}

export interface ArtifactQuery {
  page?: number;
  page_size?: number;
  project_id?: string;
  content_id?: string;
  artifact_type?: ArtifactType;
  keyword?: string;
}

export interface ArtifactLinkInput {
  link_type: ArtifactLinkType;
  url: string;
  title?: string;
}

export interface CreateArtifactInput {
  project_id: string;
  title: string;
  description?: string;
  artifact_type: ArtifactType;
  links: ArtifactLinkInput[];
}

export interface UpdateArtifactInput {
  title?: string;
  description?: string | null;
  artifact_type?: ArtifactType;
  links?: ArtifactLinkInput[];
}

export interface ArtifactContentInput {
  content_id: string;
  contribution: Contribution;
}

// ==================== API ====================

export function fetchArtifacts(query: ArtifactQuery = {}): Promise<ArtifactListData> {
  return request<ArtifactListData>({url: "/artifacts", method: "GET", params: query});
}

export function fetchArtifact(id: string): Promise<ArtifactDetail> {
  return request<ArtifactDetail>({url: `/artifacts/${id}`, method: "GET"});
}

export function createArtifact(input: CreateArtifactInput): Promise<ArtifactDetail> {
  return request<ArtifactDetail>({url: "/artifacts", method: "POST", data: input});
}

export function updateArtifact(id: string, input: UpdateArtifactInput): Promise<ArtifactDetail> {
  return request<ArtifactDetail>({url: `/artifacts/${id}`, method: "PATCH", data: input});
}

export function deleteArtifact(id: string): Promise<null> {
  return request<null>({url: `/artifacts/${id}`, method: "DELETE"});
}

export function fetchArtifactContents(id: string): Promise<ArtifactContentListData> {
  return request<ArtifactContentListData>({
    url: `/artifacts/${id}/contents`,
    method: "GET",
  });
}

export function replaceArtifactContents(
  id: string,
  items: ArtifactContentInput[],
): Promise<ArtifactContentListData> {
  return request<ArtifactContentListData>({
    url: `/artifacts/${id}/contents`,
    method: "PUT",
    data: {items},
  });
}
export type ArtifactAssetRole =
  | "screenshot"
  | "document"
  | "audio"
  | "video"
  | "archive"
  | "other";

export interface ArtifactAsset {
  id: string;
  artifact_id: string;
  asset_role: ArtifactAssetRole;
  file_name: string | null;
  mime_type: string | null;
  size_bytes: number;
  sequence_no: number;
  created_at: string;
}

export interface ArtifactAssetListData {
  items: ArtifactAsset[];
  total: number;
}

export function fetchArtifactAssets(id: string): Promise<ArtifactAssetListData> {
  return request<ArtifactAssetListData>({
    url: `/artifacts/${id}/attachments`,
    method: "GET",
  });
}

export function uploadArtifactAsset(
  id: string,
  file: File,
  assetRole?: ArtifactAssetRole,
): Promise<ArtifactAsset> {
  const data = new FormData();
  data.append("file", file);
  if (assetRole) {
    data.append("asset_role", assetRole);
  }
  return request<ArtifactAsset>({
    url: `/artifacts/${id}/attachments`,
    method: "POST",
    data,
  });
}

export function deleteArtifactAsset(id: string, assetId: string): Promise<null> {
  return request<null>({
    url: `/artifacts/${id}/attachments/${assetId}`,
    method: "DELETE",
  });
}

export async function downloadArtifactAsset(id: string, assetId: string): Promise<Blob> {
  const token = localStorage.getItem("learna_token");
  const response = await fetch(`/api/v1/artifacts/${id}/attachments/${assetId}/download`, {
    headers: token ? {Authorization: `Bearer ${token}`} : undefined,
  });
  if (!response.ok) {
    throw new Error(`下载失败（HTTP ${response.status}）`);
  }
  return response.blob();
}
