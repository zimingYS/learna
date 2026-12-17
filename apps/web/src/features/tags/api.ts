import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type TagCategory = Schemas["TagCategory"];
export type Tag = Schemas["Tag"];
export type TagScope = Schemas["TagScope"];
export type EntityType = Schemas["EntityType"];
export type CreateTagCategoryInput = Schemas["CreateTagCategoryInput"];
export type UpdateTagCategoryInput = Schemas["UpdateTagCategoryInput"];
export type CreateTagInput = Schemas["CreateTagInput"];
export type UpdateTagInput = Schemas["UpdateTagInput"];
export type EntityTagsResponse = Schemas["EntityTagsResponse"];
export type AttachTagInput = Schemas["AttachTagInput"];

export async function listTagCategories(): Promise<TagCategory[]> {
  const response = await apiRequest<{ items: TagCategory[] }>("/tag-categories");
  return response.items;
}

export function createTagCategory(input: CreateTagCategoryInput): Promise<TagCategory> {
  return apiRequest<TagCategory>("/tag-categories", { method: "POST", body: input });
}

export function updateTagCategory(
  categoryId: string,
  input: UpdateTagCategoryInput,
): Promise<TagCategory> {
  return apiRequest<TagCategory>(
    `/tag-categories/${encodeURIComponent(categoryId)}`,
    { method: "PATCH", body: input },
  );
}

export function deleteTagCategory(categoryId: string): Promise<void> {
  return apiRequest<void>(`/tag-categories/${encodeURIComponent(categoryId)}`, {
    method: "DELETE",
  });
}

export interface TagListFilters {
  scope?: TagScope;
  projectId?: string;
  categoryId?: string;
  q?: string;
}

export async function listTags(filters: TagListFilters = {}): Promise<Tag[]> {
  const params = new URLSearchParams();
  if (filters.scope) params.set("scope", filters.scope);
  if (filters.projectId) params.set("projectId", filters.projectId);
  if (filters.categoryId) params.set("categoryId", filters.categoryId);
  if (filters.q) params.set("q", filters.q);
  const query = params.toString();
  const response = await apiRequest<{ items: Tag[] }>(`/tags${query ? `?${query}` : ""}`);
  return response.items;
}

export function createTag(input: CreateTagInput): Promise<Tag> {
  return apiRequest<Tag>("/tags", { method: "POST", body: input });
}

export function updateTag(tagId: string, input: UpdateTagInput): Promise<Tag> {
  return apiRequest<Tag>(`/tags/${encodeURIComponent(tagId)}`, {
    method: "PATCH",
    body: input,
  });
}

export function deleteTag(tagId: string): Promise<void> {
  return apiRequest<void>(`/tags/${encodeURIComponent(tagId)}`, {
    method: "DELETE",
  });
}

export async function listEntityTags(
  entityType: EntityType,
  entityId: string,
): Promise<Tag[]> {
  const response = await apiRequest<EntityTagsResponse>(
    `/entities/${entityType}/${encodeURIComponent(entityId)}/tags`,
  );
  return response.items;
}

export function attachTag(
  entityType: EntityType,
  entityId: string,
  input: AttachTagInput,
): Promise<Tag[]> {
  return apiRequest<{ items: Tag[] }>(
    `/entities/${entityType}/${encodeURIComponent(entityId)}/tags`,
    { method: "POST", body: input },
  ).then((response) => response.items);
}

export function detachTag(
  entityType: EntityType,
  entityId: string,
  tagId: string,
): Promise<void> {
  return apiRequest<void>(
    `/entities/${entityType}/${encodeURIComponent(entityId)}/tags/${encodeURIComponent(tagId)}`,
    { method: "DELETE" },
  );
}
