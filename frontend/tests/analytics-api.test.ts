import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  fetchContentAnalysis,
  fetchDashboard,
  fetchLifeAnalysis,
  fetchPlanAnalysis,
  fetchProjectAnalysis,
  fetchReviewLoad,
} from "../src/api/analytics.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("报表端点契约", () => {
  it("Dashboard 区间参数原样提交", async () => {
    await fetchDashboard({from: "2026-11-01", to: "2026-11-07"});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/analytics/dashboard",
      method: "GET",
      params: {from: "2026-11-01", to: "2026-11-07"},
    });
  });

  it("Dashboard 支持周 / 月粒度参数", async () => {
    await fetchDashboard({
      from: "2026-12-01",
      to: "2026-12-31",
      granularity: "week",
    });

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/analytics/dashboard",
      method: "GET",
      params: {from: "2026-12-01", to: "2026-12-31", granularity: "week"},
    });
  });

  it("项目分析路径带项目 id 与区间", async () => {
    await fetchProjectAnalysis("p-1", {from: "2026-11-01", to: "2026-11-30"});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/analytics/projects/p-1",
      method: "GET",
      params: {from: "2026-11-01", to: "2026-11-30"},
    });
  });

  it("内容分析以 project_id 查询", async () => {
    await fetchContentAnalysis("p-1");

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/analytics/contents",
      method: "GET",
      params: {project_id: "p-1"},
    });
  });

  it("复习负荷端点无查询参数", async () => {
    await fetchReviewLoad();

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/analytics/reviews",
      method: "GET",
    });
  });

  it("计划分析带日期区间", async () => {
    await fetchPlanAnalysis({from: "2026-12-01", to: "2026-12-02"});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/analytics/plans",
      method: "GET",
      params: {from: "2026-12-01", to: "2026-12-02"},
    });
  });

  it("生活统计带日期区间", async () => {
    await fetchLifeAnalysis({from: "2026-12-01", to: "2026-12-07"});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/analytics/life",
      method: "GET",
      params: {from: "2026-12-01", to: "2026-12-07"},
    });
  });
});
