import {request} from "./http";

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
