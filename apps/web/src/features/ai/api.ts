import { getCsrfToken, apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type CitationType = Schemas["CitationType"];
export type Citation = Schemas["Citation"];
export type ChatSession = Omit<Schemas["ChatSession"], "projectId"> & {
  projectId: string | null;
};
export type ChatMessage = Schemas["ChatMessage"];
export type ChatSessionDetail = Omit<Schemas["ChatSessionDetail"], "session"> & {
  session: ChatSession;
};
export type ChatSessionListResponse = Schemas["ChatSessionListResponse"];
export type ChatRequest = Schemas["ChatRequest"];
export type ParseEntry = Schemas["ParseEntry"];
export type ParseCandidate = Schemas["ParseCandidate"];
export type ParseRecordResponse = Schemas["ParseRecordResponse"];
export type ChatStreamMeta = Schemas["ChatStreamMeta"];

export function listChatSessions(projectId: string): Promise<ChatSession[]> {
  return apiRequest<ChatSessionListResponse>(
    `/projects/${encodeURIComponent(projectId)}/ai/chat/sessions`,
  ).then((response) => response.items);
}

export function listAccountChatSessions(): Promise<ChatSession[]> {
  return apiRequest<ChatSessionListResponse>("/ai/chat/sessions").then(
    (response) => response.items,
  );
}

export function getChatSession(sessionId: string): Promise<ChatSessionDetail> {
  return apiRequest<ChatSessionDetail>(`/ai/chat/sessions/${encodeURIComponent(sessionId)}`);
}

export function deleteChatSession(sessionId: string): Promise<void> {
  return apiRequest<void>(`/ai/chat/sessions/${encodeURIComponent(sessionId)}`, {
    method: "DELETE",
  });
}

export function parseRecordText(text: string): Promise<ParseRecordResponse> {
  return apiRequest<ParseRecordResponse>("/ai/parse-record", {
    method: "POST",
    body: { text },
  });
}

export interface ChatStreamCallbacks {
  onMeta: (meta: ChatStreamMeta) => void;
  onDelta: (text: string) => void;
  onDone: (message: ChatMessage) => void;
  onError: (message: string) => void;
}

interface SseFrame {
  event: string;
  data: unknown;
}

function parseFrame(frame: string): SseFrame | null {
  let event = "message";
  const dataLines: string[] = [];

  for (const line of frame.split("\n")) {
    if (line.startsWith("event:")) {
      event = line.slice(6).trim();
    } else if (line.startsWith("data:")) {
      dataLines.push(line.slice(5).trimStart());
    }
  }

  if (dataLines.length === 0) {
    return null;
  }

  try {
    return { event, data: JSON.parse(dataLines.join("\n")) as unknown };
  } catch {
    return null;
  }
}

export function streamChat(
  projectId: string,
  input: ChatRequest,
  callbacks: ChatStreamCallbacks,
  signal?: AbortSignal,
): Promise<void> {
  return streamChatAt(
    `/api/v1/projects/${encodeURIComponent(projectId)}/ai/chat`,
    input,
    callbacks,
    signal,
  );
}

export function streamAccountChat(
  input: ChatRequest,
  callbacks: ChatStreamCallbacks,
  signal?: AbortSignal,
): Promise<void> {
  return streamChatAt("/api/v1/ai/chat", input, callbacks, signal);
}

async function streamChatAt(
  url: string,
  input: ChatRequest,
  callbacks: ChatStreamCallbacks,
  signal?: AbortSignal,
): Promise<void> {
  const csrfToken = getCsrfToken();
  const response = await fetch(
    url,
    {
      method: "POST",
      credentials: "include",
      signal,
      headers: {
        Accept: "text/event-stream",
        "Content-Type": "application/json",
        ...(csrfToken ? { "X-CSRF-Token": csrfToken } : {}),
      },
      body: JSON.stringify(input),
    },
  );

  if (!response.ok) {
    const body = (await response.json().catch(() => null)) as
      | { error?: { code?: string; message?: string } }
      | null;
    const error = new Error(body?.error?.message ?? `请求失败（HTTP ${response.status}）`);
    throw Object.assign(error, {
      status: response.status,
      code: body?.error?.code ?? "http_error",
    });
  }

  if (!response.body) {
    throw new Error("服务端未返回对话流");
  }

  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";

  function consume(flush = false): void {
    const parts = buffer.replace(/\r\n/g, "\n").split("\n\n");
    buffer = flush ? "" : (parts.pop() ?? "");

    for (const frame of parts) {
      const parsed = parseFrame(frame);
      if (!parsed) {
        continue;
      }

      if (parsed.event === "meta") {
        callbacks.onMeta(parsed.data as ChatStreamMeta);
      } else if (parsed.event === "delta") {
        callbacks.onDelta((parsed.data as { text: string }).text);
      } else if (parsed.event === "done") {
        callbacks.onDone((parsed.data as { message: ChatMessage }).message);
      } else if (parsed.event === "error") {
        callbacks.onError((parsed.data as { error: { message: string } }).error.message);
      }
    }
  }

  while (true) {
    const { done, value } = await reader.read();
    if (done) {
      buffer += decoder.decode();
      consume(true);
      break;
    }

    buffer += decoder.decode(value, { stream: true });
    consume();
  }
}
