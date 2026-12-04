import {request} from "./http";

export type SetupProgressStep =
  | "outcome"
  | "planning"
  | "stage-goals"
  | "tasks"
  | "first-schedule"
  | "completed";

export interface ProjectSetupProgressData {
  project_id: string;
  current_step: SetupProgressStep;
  completed_steps: Exclude<SetupProgressStep, "completed">[];
  skipped_steps: Exclude<SetupProgressStep, "completed">[];
  updated_at: string | null;
}

export interface SaveSetupProgressInput {
  current_step: SetupProgressStep;
  completed_steps: Exclude<SetupProgressStep, "completed">[];
  skipped_steps: Exclude<SetupProgressStep, "completed">[];
}

export function fetchProjectSetupProgress(
  projectId: string,
): Promise<ProjectSetupProgressData> {
  return request<ProjectSetupProgressData>({
    url: `/projects/${projectId}/setup-progress`,
    method: "GET",
  });
}

export function saveProjectSetupProgress(
  projectId: string,
  input: SaveSetupProgressInput,
): Promise<ProjectSetupProgressData> {
  return request<ProjectSetupProgressData>({
    url: `/projects/${projectId}/setup-progress`,
    method: "PUT",
    data: input,
  });
}