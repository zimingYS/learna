import {beforeEach, describe, expect, it, vi} from "vitest";

import {deleteAiConfig, fetchAiConfig, saveAiConfig, testAiConfig} from "../src/api/aiConfig.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("AI 配置端点契约", () => {
  it("读取配置走 GET /ai/config", async () => {
    await fetchAiConfig();

    expect(requestMock).toHaveBeenLastCalledWith({url: "/ai/config", method: "GET"});
  });

  it("保存配置走 PUT /ai/config，并把字段原样带给后端", async () => {
    await saveAiConfig({
      provider: "deepseek",
      base_url: "https://api.deepseek.com",
      model: "deepseek-chat",
      api_key: "sk-test",
    });

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/ai/config",
      method: "PUT",
      data: {
        provider: "deepseek",
        base_url: "https://api.deepseek.com",
        model: "deepseek-chat",
        api_key: "sk-test",
      },
    });
  });

  it("清除配置走 DELETE /ai/config", async () => {
    await deleteAiConfig();

    expect(requestMock).toHaveBeenLastCalledWith({url: "/ai/config", method: "DELETE"});
  });

  it("连接测试走 POST /ai/config/test 并放宽超时", async () => {
    await testAiConfig({
      base_url: "https://api.deepseek.com",
      model: "deepseek-chat",
      api_key: "sk-test",
    });

    const call = requestMock.mock.calls.at(-1)?.[0] as {url: string; method: string; timeout?: number};

    expect(call.url).toBe("/ai/config/test");
    expect(call.method).toBe("POST");
    // 真实往返一次模型，不能沿用全局 12s
    expect(call.timeout).toBeGreaterThan(30_000);
  });
});
