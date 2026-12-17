import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type FocusSession = Schemas["FocusSession"];
export type FocusMode = Schemas["FocusMode"];
export type StartFocusInput = Schemas["StartFocusInput"];
export type CompleteFocusInput = Schemas["CompleteFocusInput"];
export type CompleteFocusResponse = Schemas["CompleteFocusResponse"];

export async function getCurrentFocus(): Promise<FocusSession | null> {
  const response = await apiRequest<{ session: FocusSession | null }>(
    "/focus-sessions/current",
  );
  return response.session;
}

export function startFocus(taskId: string, mode: FocusMode): Promise<FocusSession> {
  return apiRequest<FocusSession>("/focus-sessions", {
    method: "POST",
    body: { taskId, mode } satisfies StartFocusInput,
  });
}

export function completeFocus(
  sessionId: string,
  input: CompleteFocusInput = {},
): Promise<CompleteFocusResponse> {
  return apiRequest<CompleteFocusResponse>(
    `/focus-sessions/${encodeURIComponent(sessionId)}/complete`,
    { method: "POST", body: input },
  );
}

export function cancelFocus(sessionId: string): Promise<void> {
  return apiRequest<void>(`/focus-sessions/${encodeURIComponent(sessionId)}`, {
    method: "DELETE",
  });
}
