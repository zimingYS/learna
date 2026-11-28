import {createPinia, setActivePinia} from "pinia";
import {beforeEach, describe, expect, it, vi} from "vitest";

import {ApiError} from "../src/api/http.ts";
import type {AiAnalysisResult, AiStatus} from "../src/api/ai.ts";
import {useAiStore} from "../src/stores/ai.ts";

const {createAnalysisMock, fetchAiStatusMock, fetchProjectsMock} = vi.hoisted(() => ({
  createAnalysisMock: vi.fn(),
  fetchAiStatusMock: vi.fn(),
  fetchProjectsMock: vi.fn(),
}));

vi.mock("../src/api/ai.ts", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../src/api/ai.ts")>();

  return {
    ...actual,
    createAnalysis: createAnalysisMock,
    fetchAiStatus: fetchAiStatusMock,
  };
});

vi.mock("../src/api/projects.ts", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../src/api/projects.ts")>();

  return {...actual, fetchProjects: fetchProjectsMock};
});

const READY_STATUS: AiStatus = {
  available: true,
  model: "deepseek-chat",
  reason: null,
};

const RESULT: AiAnalysisResult = {
  analysis_type: "session_summary",
  headline: "数学稳定推进，408 停滞",
  findings: [
    {title: "极限练习", detail: "45 分钟", evidence: ["11-24"]},
  ],
  problems: [
    {title: "408 停滞", detail: "一周无活动", severity: "high", evidence: []},
  ],
  suggestions: [
    {action: "做第二章练习", rationale: "已停滞", priority: "high", related: "408"},
  ],
  data_note: null,
  model: "deepseek-chat",
  generated_at: "2026-11-28T06:30:00.000Z",
  context: {
    period_days: 30,
    project_id: null,
    session_count: 1,
    total_minutes: 45,
    content_count: 2,
    evidence_count: 1,
    task_count: 3,
    truncated: false,
  },
};

beforeEach(() => {
  setActivePinia(createPinia());
  createAnalysisMock.mockReset();
  fetchAiStatusMock.mockReset();
  fetchProjectsMock.mockReset();
  fetchAiStatusMock.mockResolvedValue(READY_STATUS);
  fetchProjectsMock.mockResolvedValue({items: [], total: 0});
});

describe("AI store", () => {
  it("状态加载成功后暴露模型名", async () => {
    const store = useAiStore();

    await store.loadStatus();

    expect(store.status?.available).toBe(true);
    expect(store.status?.model).toBe("deepseek-chat");
  });

  it("状态查询失败时降级为「不可用 + 原因」，不抛错", async () => {
    fetchAiStatusMock.mockRejectedValue(new ApiError("网络请求失败"));
    const store = useAiStore();

    await store.loadStatus();

    expect(store.status?.available).toBe(false);
    expect(store.status?.reason).toBe("网络请求失败");
  });

  it("发起分析时把空项目与空关注点转成 null", async () => {
    createAnalysisMock.mockResolvedValue(RESULT);
    const store = useAiStore();
    store.projectId = "";
    store.focus = "   ";

    await store.run();

    expect(createAnalysisMock).toHaveBeenCalledWith({
      analysis_type: "session_summary",
      period_days: 30,
      project_id: null,
      focus: null,
    });
  });

  it("关注点两侧空白会被去掉，项目 ID 原样传递", async () => {
    createAnalysisMock.mockResolvedValue(RESULT);
    const store = useAiStore();
    store.projectId = "p-1";
    store.focus = "  只看 408  ";

    await store.run();

    expect(createAnalysisMock).toHaveBeenCalledWith(
      expect.objectContaining({project_id: "p-1", focus: "只看 408"}),
    );
  });

  it("分析成功后填充结果", async () => {
    createAnalysisMock.mockResolvedValue(RESULT);
    const store = useAiStore();

    const ok = await store.run();

    expect(ok).toBe(true);
    expect(store.result?.headline).toBe("数学稳定推进，408 停滞");
    expect(store.error).toBe("");
  });

  it("分析失败时清空旧结果并给出可展示文案", async () => {
    createAnalysisMock
      .mockResolvedValueOnce(RESULT)
      .mockRejectedValueOnce(new ApiError("AI 服务当前不可用，学习记录等功能不受影响"));
    const store = useAiStore();

    await store.run();
    const ok = await store.run();

    expect(ok).toBe(false);
    expect(store.result).toBeNull();
    expect(store.error).toContain("AI 服务当前不可用");
  });

  it("进行中再次点击不会重复发起请求", async () => {
    let release: (value: AiAnalysisResult) => void = () => {};
    createAnalysisMock.mockImplementation(
      () => new Promise<AiAnalysisResult>((resolve) => {
        release = resolve;
      }),
    );
    const store = useAiStore();

    const first = store.run();
    const second = await store.run();

    expect(second).toBe(false);
    expect(createAnalysisMock).toHaveBeenCalledTimes(1);

    release(RESULT);
    await first;
    expect(store.result).not.toBeNull();
  });

  it("项目下拉失败不影响分析能力", async () => {
    fetchProjectsMock.mockRejectedValue(new ApiError("boom"));
    const store = useAiStore();

    await store.loadProjects();

    expect(store.projects).toEqual([]);
  });

  it("reset 只清结果与错误，保留用户选好的条件", async () => {
    createAnalysisMock.mockRejectedValue(new ApiError("失败"));
    const store = useAiStore();
    store.setType("next_steps");
    store.setPeriod(90);
    await store.run();

    store.reset();

    expect(store.result).toBeNull();
    expect(store.error).toBe("");
    expect(store.analysisType).toBe("next_steps");
    expect(store.periodDays).toBe(90);
  });
});
