import {request} from "./http";
import http from "./http";

// 与 openapi KnowledgeCollection 系列一致
export type CollectionSource = "manual" | "import" | "ai_confirmed";
export type CollectionStatus = "active" | "archived";
export type NodeKind = "folder" | "section";
export type ResourceType = "link" | "video" | "note" | "file";

export interface KnowledgeCollection {
  id: string;
  name: string;
  description: string | null;
  cover_color: string | null;
  source: CollectionSource;
  status: CollectionStatus;
  node_count: number;
  content_count: number;
  created_at: string;
  updated_at: string;
}

export interface CollectionListData {
  items: KnowledgeCollection[];
  total: number;
}

export interface CollectionListQuery {
  page?: number;
  page_size?: number;
  status?: CollectionStatus | "all";
  q?: string;
}

export interface CreateCollectionInput {
  name: string;
  description?: string | null;
  cover_color?: string | null;
}

export interface UpdateCollectionInput {
  name?: string;
  description?: string | null;
  cover_color?: string | null;
  status?: CollectionStatus;
}

export interface NodeContentRef {
  id: string;
  title: string;
  content_type: "knowledge_point" | "skill_point" | "language_item";
  status: "active" | "archived";
}

export interface KnowledgeNode {
  id: string;
  collection_id: string;
  parent_id: string | null;
  node_kind: NodeKind;
  title: string;
  sort_order: number;
  content: NodeContentRef | null;
  created_at: string;
  updated_at: string;
  children: KnowledgeNode[];
}

export interface NodeTreeData {
  items: KnowledgeNode[];
  total: number;
}

export interface CreateNodeInput {
  title: string;
  node_kind: NodeKind;
  parent_id?: string | null;
  sort_order?: number;
}

export interface UpdateNodeInput {
  title?: string;
  node_kind?: NodeKind;
  parent_id?: string | null;
  sort_order?: number;
}

export interface CreateNodeContentInput {
  title: string;
  content_type: "knowledge_point" | "skill_point" | "language_item";
  description?: string | null;
  body?: string | null;
  body_format?: "markdown" | "plain_text";
  source_url?: string | null;
}

export interface NodeContentCreateData {
  node: KnowledgeNode;
  content: {
    item: {
      id: string;
      title: string;
      description: string | null;
      content_type: string;
      parent_id: string | null;
      source_url: string | null;
      status: "active" | "archived";
      body_format: string;
      created_source: string;
      created_at: string;
      updated_at: string;
      body: string | null;
      depth: number;
    };
    similar_hints: {id: string; title: string; similarity: number}[];
  };
}

export interface KnowledgeResource {
  id: string;
  collection_id: string;
  node_id: string | null;
  title: string;
  resource_type: ResourceType;
  url: string | null;
  description: string | null;
  file_name: string | null;
  mime_type: string | null;
  size_bytes: number | null;
  created_at: string;
}

export interface ResourceListData {
  items: KnowledgeResource[];
  total: number;
}

export interface CreateResourceInput {
  title: string;
  resource_type: Exclude<ResourceType, "file">;
  url?: string | null;
  description?: string | null;
}

export interface ProjectLinkItem {
  project_id: string;
  project_name: string;
  linked_at: string;
}

export interface CollectionProjectListData {
  items: ProjectLinkItem[];
  total: number;
}

// ---------------------------------------------------------------------------
// 知识库
// ---------------------------------------------------------------------------

export function fetchCollections(query: CollectionListQuery = {}): Promise<CollectionListData> {
  return request<CollectionListData>({
    url: "/knowledge-collections",
    method: "GET",
    params: query,
  });
}

export function fetchCollection(id: string): Promise<KnowledgeCollection> {
  return request<KnowledgeCollection>({
    url: `/knowledge-collections/${id}`,
    method: "GET",
  });
}

export function createCollection(input: CreateCollectionInput): Promise<KnowledgeCollection> {
  return request<KnowledgeCollection>({
    url: "/knowledge-collections",
    method: "POST",
    data: input,
  });
}

export function updateCollection(
  id: string,
  input: UpdateCollectionInput,
): Promise<KnowledgeCollection> {
  return request<KnowledgeCollection>({
    url: `/knowledge-collections/${id}`,
    method: "PATCH",
    data: input,
  });
}

/** 默认归档；purge=true 为彻底删除（仍关联项目时后端返回 409）。 */
export function deleteCollection(id: string, purge = false): Promise<null> {
  return request<null>({
    url: `/knowledge-collections/${id}`,
    method: "DELETE",
    params: purge ? {purge: true} : undefined,
  });
}

// ---------------------------------------------------------------------------
// 多级目录节点
// ---------------------------------------------------------------------------

export function fetchNodeTree(collectionId: string): Promise<NodeTreeData> {
  return request<NodeTreeData>({
    url: `/knowledge-collections/${collectionId}/tree`,
    method: "GET",
  });
}

export function createNode(collectionId: string, input: CreateNodeInput): Promise<KnowledgeNode> {
  return request<KnowledgeNode>({
    url: `/knowledge-collections/${collectionId}/nodes`,
    method: "POST",
    data: input,
  });
}

export function updateNode(nodeId: string, input: UpdateNodeInput): Promise<KnowledgeNode> {
  return request<KnowledgeNode>({
    url: `/knowledge-nodes/${nodeId}`,
    method: "PATCH",
    data: input,
  });
}

export function deleteNode(nodeId: string): Promise<null> {
  return request<null>({
    url: `/knowledge-nodes/${nodeId}`,
    method: "DELETE",
  });
}

export function createNodeContent(
  nodeId: string,
  input: CreateNodeContentInput,
): Promise<NodeContentCreateData> {
  return request<NodeContentCreateData>({
    url: `/knowledge-nodes/${nodeId}/content`,
    method: "POST",
    data: input,
  });
}

export function attachNodeContent(nodeId: string, contentId: string): Promise<KnowledgeNode> {
  return request<KnowledgeNode>({
    url: `/knowledge-nodes/${nodeId}/content`,
    method: "PUT",
    data: {content_id: contentId},
  });
}

export function detachNodeContent(nodeId: string): Promise<KnowledgeNode> {
  return request<KnowledgeNode>({
    url: `/knowledge-nodes/${nodeId}/content`,
    method: "DELETE",
  });
}

// ---------------------------------------------------------------------------
// 学习资料
// ---------------------------------------------------------------------------

export function fetchNodeResources(nodeId: string): Promise<ResourceListData> {
  return request<ResourceListData>({
    url: `/knowledge-nodes/${nodeId}/resources`,
    method: "GET",
  });
}

export function createResource(
  nodeId: string,
  input: CreateResourceInput,
): Promise<KnowledgeResource> {
  return request<KnowledgeResource>({
    url: `/knowledge-nodes/${nodeId}/resources`,
    method: "POST",
    data: input,
  });
}

export function uploadResource(
  nodeId: string,
  file: File,
  title?: string,
): Promise<KnowledgeResource> {
  const form = new FormData();
  form.append("file", file);
  if (title?.trim()) form.append("title", title.trim());
  return request<KnowledgeResource>({
    url: `/knowledge-nodes/${nodeId}/resources/upload`,
    method: "POST",
    data: form,
  });
}

export function deleteResource(id: string): Promise<null> {
  return request<null>({
    url: `/knowledge-resources/${id}`,
    method: "DELETE",
  });
}

/** 下载需要 Authorization，不能直接用 <a href>；用 blob 触发浏览器保存。 */
export async function downloadResource(resource: KnowledgeResource): Promise<void> {
  const response = await http.get(`/knowledge-resources/${resource.id}/download`, {
    responseType: "blob",
  });
  const url = URL.createObjectURL(response.data as Blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = resource.file_name ?? resource.title;
  anchor.click();
  URL.revokeObjectURL(url);
}

// ---------------------------------------------------------------------------
// 项目关联
// ---------------------------------------------------------------------------

export function fetchCollectionProjects(collectionId: string): Promise<CollectionProjectListData> {
  return request<CollectionProjectListData>({
    url: `/knowledge-collections/${collectionId}/projects`,
    method: "GET",
  });
}

export function linkCollectionProject(
  collectionId: string,
  projectId: string,
): Promise<ProjectLinkItem> {
  return request<ProjectLinkItem>({
    url: `/knowledge-collections/${collectionId}/projects`,
    method: "POST",
    data: {project_id: projectId},
  });
}

export function unlinkCollectionProject(
  collectionId: string,
  projectId: string,
): Promise<null> {
  return request<null>({
    url: `/knowledge-collections/${collectionId}/projects/${projectId}`,
    method: "DELETE",
  });
}