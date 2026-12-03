import {request} from "./http";

export type SearchKind = "project" | "task" | "content" | "review";

export interface SearchItem {
  kind: SearchKind;
  id: string;
  title: string;
  subtitle: string | null;
  project_id: string | null;
  project_name: string | null;
  route: string;
}

export interface SearchResultData {
  query: string;
  items: SearchItem[];
  total: number;
}

export function searchAll(query: string, limit = 8): Promise<SearchResultData> {
  return request<SearchResultData>({
    url: "/search",
    method: "GET",
    params: {q: query, limit},
  });
}
