import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";
import type { ProjectStatus } from "../../shared/ui/StatusBadge";

type Schemas = components["schemas"];

export type Project = Schemas["Project"];
export type GoalProgress = Schemas["GoalProgress"];
export type ProgressMode = Schemas["ProgressMode"];
export type Goal = Schemas["Goal"];
export type Task = Schemas["Task"];
export type ProjectDetail = Schemas["ProjectDetail"];
export type ProjectRef = Schemas["ProjectRef"];
export type CreateProjectInput = Schemas["CreateProjectInput"];
export type UpdateProjectInput = Schemas["UpdateProjectInput"];
export type CreateGoalInput = Schemas["CreateGoalInput"];
export type UpdateGoalInput = Schemas["UpdateGoalInput"];
export type CreateTaskInput = Schemas["CreateTaskInput"];
export type UpdateTaskInput = Schemas["UpdateTaskInput"];

export async function listProjects(status?: ProjectStatus): Promise<Project[]> {
  const query = status ? `?status=${encodeURIComponent(status)}` : "";
  const response = await apiRequest<{ items: Project[] }>(`/projects${query}`);
  return response.items;
}

export function createProject(input: CreateProjectInput): Promise<Project> {
  return apiRequest<Project>("/projects", { method: "POST", body: input });
}

export function getProject(projectId: string): Promise<ProjectDetail> {
  return apiRequest<ProjectDetail>(`/projects/${encodeURIComponent(projectId)}`);
}

export function updateProject(
  projectId: string,
  input: UpdateProjectInput,
): Promise<Project> {
  return apiRequest<Project>(`/projects/${encodeURIComponent(projectId)}`, {
    method: "PATCH",
    body: input,
  });
}

export function createGoal(projectId: string, input: CreateGoalInput): Promise<Goal> {
  return apiRequest<Goal>(`/projects/${encodeURIComponent(projectId)}/goals`, {
    method: "POST",
    body: input,
  });
}

export function updateGoal(goalId: string, input: UpdateGoalInput): Promise<Goal> {
  return apiRequest<Goal>(`/goals/${encodeURIComponent(goalId)}`, {
    method: "PATCH",
    body: input,
  });
}

export function createTask(projectId: string, input: CreateTaskInput): Promise<Task> {
  return apiRequest<Task>(`/projects/${encodeURIComponent(projectId)}/tasks`, {
    method: "POST",
    body: input,
  });
}

export function updateTask(taskId: string, input: UpdateTaskInput): Promise<Task> {
  return apiRequest<Task>(`/tasks/${encodeURIComponent(taskId)}`, {
    method: "PATCH",
    body: input,
  });
}
