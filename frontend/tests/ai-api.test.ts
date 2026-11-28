import {beforeEach, describe, expect, it, vi} from "vitest";

import {createAnalysis, fetchAiStatus} from "../src/api/ai.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("AI 端点契约", () => {
  it("状态查询走 GET /ai/status", async () => {
    await fetchAiStatus();

    expect(requestMock).toHaveBeenLastCalledWith({
      method: "GET",
      url: "/ai/status",
    });
  });

  it("分析走 POST /ai/analysis，并把条件原样带给后端", async () => {
    await createAnalysis({
      analysis_type: "problem_analysis",
      period_days: 90,
      project_id: "p-1",
      focus: "只看 408",
    });

    expect(requestMock).toHaveBeenLastCalledWith({
      method: "POST",
      url: "/ai/analysis",
      data: {
        analysis_type: "problem_analysis",
        period_days: 90,
        project_id: "p-1",
        focus: "只看 408",
      },
      timeout: 100_000,
    });
  });

  it("分析请求使用放宽后的超时，不沿用全局 12s", async () => {
    await createAnalysis({analysis_type: "session_summary"});

    const config = requestMock.mock.calls.at(-1)?.[0] as {timeout?: number};

    // 模型往返通常 10~30s，全局 12s 会必然超时
    expect(config.timeout).toBeGreaterThan(30_000);
  });

  it("未选项目与关注点时不伪造空字符串", async () => {
    await createAnalysis({
      analysis_type: "next_steps",
      project_id: null,
      focus: null,
    });

    expect(requestMock).toHaveBeenLastCalledWith(
      expect.objectContaining({
        data: {
          analysis_type: "next_steps",
          project_id: null,
          focus: null,
        },
      }),
    );
  });
});
