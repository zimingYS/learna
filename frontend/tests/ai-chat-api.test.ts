import {beforeEach, describe, expect, it, vi} from "vitest";

import {
  createConversation,
  deleteConversation,
  fetchConversations,
  fetchMessages,
  sendMessage,
  streamMessage,
} from "../src/api/aiChat.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  ApiError: class ApiError extends Error {},
  TOKEN_KEY: "learna_token",
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("AI 对话端点契约", () => {
  it("会话列表走 GET /ai/conversations", async () => {
    await fetchConversations();

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/ai/conversations",
      method: "GET",
      params: {page: 1, page_size: 30},
    });
  });

  it("创建会话走 POST /ai/conversations 并可带项目上下文", async () => {
    await createConversation({project_id: "p-1"});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/ai/conversations",
      method: "POST",
      data: {project_id: "p-1"},
    });
  });

  it("消息列表走 GET /ai/conversations/:id/messages", async () => {
    await fetchMessages("c-1");

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/ai/conversations/c-1/messages",
      method: "GET",
    });
  });

  it("发送消息走 POST 并放宽超时", async () => {
    await sendMessage("c-1", "今天学什么");

    const call = requestMock.mock.calls.at(-1)?.[0] as {url: string; method: string; data: unknown; timeout?: number};

    expect(call.url).toBe("/ai/conversations/c-1/messages");
    expect(call.method).toBe("POST");
    expect(call.data).toEqual({content: "今天学什么"});
    expect(call.timeout).toBeGreaterThan(30_000);
  });

  it("删除会话走 DELETE /ai/conversations/:id", async () => {
    await deleteConversation("c-1");

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/ai/conversations/c-1",
      method: "DELETE",
    });
  });

  it("流式消息解析 delta 与 done 事件", async () => {
    const encoder = new TextEncoder();
    const body = new ReadableStream({
      start(controller) {
        controller.enqueue(
          encoder.encode('data: {"delta": "你"}\n\ndata: {"delta": "好"}\n\n'),
        );
        controller.enqueue(
          encoder.encode(
            'data: {"done": true, "model": "deepseek-chat", "conversation_title": "你好"}\n\n',
          ),
        );
        controller.close();
      },
    });
    const fetchMock = vi.fn().mockResolvedValue(new Response(body, {status: 200}));
    vi.stubGlobal("fetch", fetchMock);
    vi.stubGlobal("localStorage", {getItem: vi.fn().mockReturnValue("test-token")});

    const deltas: string[] = [];
    let title = "";
    await streamMessage("c-1", "打招呼", {
      onDelta: (delta) => deltas.push(delta),
      onDone: (result) => {
        title = result.conversation_title;
      },
      onError: () => undefined,
    });

    expect(deltas.join("")).toBe("你好");
    expect(title).toBe("你好");
    expect(fetchMock).toHaveBeenCalledWith(
      "/api/v1/ai/conversations/c-1/messages/stream",
      expect.objectContaining({method: "POST"}),
    );
    vi.unstubAllGlobals();
  });
});
