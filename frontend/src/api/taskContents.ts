import {request} from "./http";
import type {ProjectContentStatus} from "./contents";

// 与后端 TaskContentRelationType 一致（ADR-033 D-182）
export type TaskContentRelationType = "required" | "supporting" | "practice";

// 任务关联的项目内容摘要，标题与状态均来自 ProjectContent 上下文（ADR-033 D-183）
export interface TaskContentItem {
  project_content_id: string;
  content_id: string;
  title: string;
  target_mastery_level: number | null;
  current_status: ProjectContentStatus;
  relation_type: TaskContentRelationType;
  sequence_no: number;
  created_at: string;
}

export interface TaskContentListData {
  items: TaskContentItem[];
  total: number;
}

export interface AddTaskContentInput {
  project_content_id: string;
  relation_type?: TaskContentRelationType;
  sequence_no?: number;
}

const base = (projectId: string, taskId: string) =>
  `/projects/${projectId}/tasks/${taskId}/contents`;

export function fetchTaskContents(
  projectId: string,
  taskId: string,
): Promise<TaskContentListData> {
  return request<TaskContentListData>({
    url: base(projectId, taskId),
    method: "GET",
  });
}

export function addTaskContent(
  projectId: string,
  taskId: string,
  input: AddTaskContentInput,
): Promise<TaskContentItem> {
  return request<TaskContentItem>({
    url: base(projectId, taskId),
    method: "POST",
    data: input,
  });
}

export async function removeTaskContent(
  projectId: string,
  taskId: string,
  projectContentId: string,
): Promise<void> {
  await request<void>({
    url: `${base(projectId, taskId)}/${projectContentId}`,
    method: "DELETE",
  });
}
