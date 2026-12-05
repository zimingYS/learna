import {ApiError, localizeErrorMessage, request, TOKEN_KEY} from "./http";

// ==================== 类型 ====================

export interface AiConversationItem {
  id: string;
  project_id: string | null;
  title: string;
  last_message_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface AiConversationListData {
  items: AiConversationItem[];
  total: number;
}

export interface AiMessageItem {
  id: string;
  conversation_id: string;
  role: "user" | "assistant";
  content: string;
  created_at: string;
}

export interface AiMessageListData {
  items: AiMessageItem[];
}

export interface SendMessageResult {
  user_message: AiMessageItem;
  assistant_message: AiMessageItem;
  conversation_title: string;
}

// ==================== API ====================

export function fetchConversations(page = 1, pageSize = 30): Promise<AiConversationListData> {
  return request<AiConversationListData>({
    url: "/ai/conversations",
    method: "GET",
    params: {page, page_size: pageSize},
  });
}

export function createConversation(input: {
  title?: string;
  project_id?: string;
}): Promise<AiConversationItem> {
  return request<AiConversationItem>({url: "/ai/conversations", method: "POST", data: input});
}

export function deleteConversation(id: string): Promise<null> {
  return request<null>({url: `/ai/conversations/${id}`, method: "DELETE"});
}

export function fetchMessages(id: string): Promise<AiMessageListData> {
  return request<AiMessageListData>({
    url: `/ai/conversations/${id}/messages`,
    method: "GET",
  });
}

// 对话要真实往返模型，放宽单请求超时
const CHAT_TIMEOUT_MS = 100_000;

export function sendMessage(id: string, content: string): Promise<SendMessageResult> {
  return request<SendMessageResult>({
    url: `/ai/conversations/${id}/messages`,
    method: "POST",
    data: {content},
    timeout: CHAT_TIMEOUT_MS,
  });
}
// ==================== SSE 流式 ====================

export interface ChatStreamDone {
  model: string | null;
  conversation_title: string;
}

export interface ChatStreamHandlers {
  onDelta: (delta: string) => void;
  onDone: (result: ChatStreamDone) => void;
  onError: (message: string) => void;
}

interface ChatStreamPayload {
  delta?: string;
  done?: boolean;
  model?: string | null;
  conversation_title?: string;
  error?: string;
}

/**
 * SSE 流式发送消息。EventSource 不支持 POST，这里用 fetch + ReadableStream 解析
 * `data: {...}\n\n` 事件；delta 增量回调，done 时给会话标题，error 时给脱敏原因。
 */
export async function streamMessage(
  id: string,
  content: string,
  handlers: ChatStreamHandlers,
  signal?: AbortSignal,
): Promise<void> {
  const token = localStorage.getItem(TOKEN_KEY);
  const response = await fetch(`/api/v1/ai/conversations/${id}/messages/stream`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      ...(token ? {Authorization: `Bearer ${token}`} : {}),
    },
    body: JSON.stringify({content}),
    signal,
  });

  if (!response.ok || !response.body) {
    let message = localizeErrorMessage(undefined, response.status);
    try {
      const body = (await response.json()) as {message?: string};
      message = localizeErrorMessage(body?.message, response.status);
    } catch {
      // 保留状态码中文文案
    }
    throw new ApiError(message, {status: response.status});
  }

  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";

  const dispatch = (raw: string): void => {
    const dataLine = raw.split("\n").find((line) => line.startsWith("data:"));
    if (!dataLine) return;

    let payload: ChatStreamPayload;
    try {
      payload = JSON.parse(dataLine.slice(5).trim()) as ChatStreamPayload;
    } catch {
      return;
    }

    if (payload.error) {
      handlers.onError(payload.error);
      return;
    }
    if (typeof payload.delta === "string" && payload.delta) {
      handlers.onDelta(payload.delta);
    }
    if (payload.done) {
      handlers.onDone({
        model: payload.model ?? null,
        conversation_title: payload.conversation_title ?? "",
      });
    }
  };

  while (true) {
    const {done, value} = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, {stream: true});
    let index = buffer.indexOf("\n\n");
    while (index >= 0) {
      dispatch(buffer.slice(0, index));
      buffer = buffer.slice(index + 2);
      index = buffer.indexOf("\n\n");
    }
  }
}
