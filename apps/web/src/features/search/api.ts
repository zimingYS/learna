import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type SearchResultItem = Schemas["SearchResultItem"];
export type SearchResponse = Schemas["SearchResponse"];
export type SearchEntityType = Schemas["EntityType"];

export interface SearchParams {
  q: string;
  types?: SearchEntityType[];
  projectId?: string;
  tagId?: string;
}

export async function search(params: SearchParams): Promise<SearchResponse> {
  const query = new URLSearchParams();
  if (params.q.trim()) query.set("q", params.q.trim());
  if (params.types && params.types.length > 0) query.set("types", params.types.join(","));
  if (params.projectId) query.set("projectId", params.projectId);
  if (params.tagId) query.set("tagId", params.tagId);
  return apiRequest<SearchResponse>(`/search?${query.toString()}`);
}
