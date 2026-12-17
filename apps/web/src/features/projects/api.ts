import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";
import type { ProjectStatus } from "../../shared/ui/StatusBadge";

type Schemas = components["schemas"];

export type Project = Schemas["Project"];
export type ProjectType = Schemas["ProjectType"];
export type ProjectStatusType = ProjectStatus;
export type GoalProgress = Schemas["GoalProgress"];
export type CriterionType = Schemas["CriterionType"];
export type Goal = Schemas["Goal"];
export type GoalChecklistItem = Schemas["GoalChecklistItem"];
export type GoalExamAttempt = Schemas["GoalExamAttempt"];
export type GoalCheckpoint = Schemas["GoalCheckpoint"];
export type GoalCompletionResult = Schemas["GoalCompletionResult"];
export type Stage = Schemas["Stage"];
export type Task = Schemas["Task"];
export type ProjectDetail = Schemas["ProjectDetail"];
export type ProjectRef = Schemas["ProjectRef"];
export type CreateProjectInput = Schemas["CreateProjectInput"];
export type UpdateProjectInput = Schemas["UpdateProjectInput"];
export type CreateStageInput = Schemas["CreateStageInput"];
export type UpdateStageInput = Schemas["UpdateStageInput"];
export type CreateGoalInput = Schemas["CreateGoalInput"];
export type UpdateGoalInput = Schemas["UpdateGoalInput"];
export type CreateTaskInput = Schemas["CreateTaskInput"];
export type UpdateTaskInput = Schemas["UpdateTaskInput"];
export type SplitTaskInput = Schemas["SplitTaskInput"];
export type SplitTaskPart = Schemas["SplitTaskPart"];
export type SplitTaskResponse = Schemas["SplitTaskResponse"];
export type CreateChecklistItemInput = Schemas["CreateChecklistItemInput"];
export type UpdateChecklistItemInput = Schemas["UpdateChecklistItemInput"];
export type CreateExamAttemptInput = Schemas["CreateExamAttemptInput"];
export type CreateCheckpointInput = Schemas["CreateCheckpointInput"];
export type UpdateCheckpointInput = Schemas["UpdateCheckpointInput"];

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

export function createStage(projectId: string, input: CreateStageInput): Promise<Stage> {
  return apiRequest<Stage>(`/projects/${encodeURIComponent(projectId)}/stages`, {
    method: "POST",
    body: input,
  });
}

export function updateStage(stageId: string, input: UpdateStageInput): Promise<Stage> {
  return apiRequest<Stage>(`/stages/${encodeURIComponent(stageId)}`, {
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

export function completeGoal(goalId: string): Promise<GoalCompletionResult> {
  return apiRequest<GoalCompletionResult>(
    `/goals/${encodeURIComponent(goalId)}/complete`,
    { method: "POST" },
  );
}

export function reopenGoal(goalId: string): Promise<GoalCompletionResult> {
  return apiRequest<GoalCompletionResult>(
    `/goals/${encodeURIComponent(goalId)}/reopen`,
    { method: "POST" },
  );
}

export function createChecklistItem(
  goalId: string,
  input: CreateChecklistItemInput,
): Promise<Goal> {
  return apiRequest<Goal>(
    `/goals/${encodeURIComponent(goalId)}/checklist-items`,
    { method: "POST", body: input },
  );
}

export function updateChecklistItem(
  itemId: string,
  input: UpdateChecklistItemInput,
): Promise<Goal> {
  return apiRequest<Goal>(`/checklist-items/${encodeURIComponent(itemId)}`, {
    method: "PATCH",
    body: input,
  });
}

export function deleteChecklistItem(itemId: string): Promise<Goal> {
  return apiRequest<Goal>(`/checklist-items/${encodeURIComponent(itemId)}`, {
    method: "DELETE",
  });
}

export function createExamAttempt(
  goalId: string,
  input: CreateExamAttemptInput,
): Promise<Goal> {
  return apiRequest<Goal>(
    `/goals/${encodeURIComponent(goalId)}/exam-attempts`,
    { method: "POST", body: input },
  );
}

export function deleteExamAttempt(attemptId: string): Promise<Goal> {
  return apiRequest<Goal>(`/exam-attempts/${encodeURIComponent(attemptId)}`, {
    method: "DELETE",
  });
}

export function createCheckpoint(
  goalId: string,
  input: CreateCheckpointInput,
): Promise<Goal> {
  return apiRequest<Goal>(
    `/goals/${encodeURIComponent(goalId)}/checkpoints`,
    { method: "POST", body: input },
  );
}

export function updateCheckpoint(
  checkpointId: string,
  input: UpdateCheckpointInput,
): Promise<Goal> {
  return apiRequest<Goal>(
    `/checkpoints/${encodeURIComponent(checkpointId)}`,
    { method: "PATCH", body: input },
  );
}

export function deleteCheckpoint(checkpointId: string): Promise<Goal> {
  return apiRequest<Goal>(
    `/checkpoints/${encodeURIComponent(checkpointId)}`,
    { method: "DELETE" },
  );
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

export function splitTask(
  taskId: string,
  input: SplitTaskInput,
): Promise<SplitTaskResponse> {
  return apiRequest<SplitTaskResponse>(
    `/tasks/${encodeURIComponent(taskId)}/split`,
    { method: "POST", body: input },
  );
}
