import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  cancelPriorityOverride,
  createCommitmentRule,
  createPriorityOverride,
  deleteCommitmentRule,
  fetchCommitmentRules,
  fetchCommitmentStatus,
  fetchPriorityOverrides,
  fetchProjectEvents,
  updateCommitmentRule,
  updatePriorityOverride,
} from "../src/api/projectScheduling.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({items: [], total: 0, conflicts: []});
});

describe("project scheduling API 请求契约", () => {
  it("临时标记列表与创建使用项目嵌套路径", async () => {
    await fetchPriorityOverrides("p-1", {status: "active", page: 2, page_size: 20});
    expect(requestMock).toHaveBeenCalledWith({
      url: "/projects/p-1/priority-overrides",
      method: "GET",
      params: {status: "active", page: 2, page_size: 20},
    });

    const input = {
      marker_type: "this_week_focus" as const,
      effective_from: "2026-12-01T00:00:00.000Z",
      effective_until: null,
      note: "本周重点",
    };
    await createPriorityOverride("p-1", input);
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-1/priority-overrides",
      method: "POST",
      data: input,
    });
  });

  it("临时标记修改与取消都带 override_id", async () => {
    await updatePriorityOverride("p-1", "o-1", {note: "改备注"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-1/priority-overrides/o-1",
      method: "PATCH",
      data: {note: "改备注"},
    });

    await cancelPriorityOverride("p-1", "o-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-1/priority-overrides/o-1/cancel",
      method: "POST",
    });
  });

  it("投入保障规则 CRUD 与进度接口", async () => {
    await fetchCommitmentRules("p-2", {enabled: true});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-2/commitment-rules",
      method: "GET",
      params: {enabled: true},
    });

    const input = {
      period_type: "weekly" as const,
      metric_type: "learning_minutes" as const,
      target_value: 300,
      effective_from: "2026-12-01",
    };
    await createCommitmentRule("p-2", input);
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-2/commitment-rules",
      method: "POST",
      data: input,
    });

    await updateCommitmentRule("p-2", "r-1", {enabled: false});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-2/commitment-rules/r-1",
      method: "PATCH",
      data: {enabled: false},
    });

    await deleteCommitmentRule("p-2", "r-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-2/commitment-rules/r-1",
      method: "DELETE",
    });

    await fetchCommitmentStatus("p-2");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-2/commitment-status",
      method: "GET",
    });
  });

  it("项目事件查询映射筛选参数", async () => {
    await fetchProjectEvents("p-3", {
      event_type: "status_changed",
      from: "2026-12-01T00:00:00.000Z",
      page: 1,
      page_size: 10,
    });
    expect(requestMock).toHaveBeenCalledWith({
      url: "/projects/p-3/events",
      method: "GET",
      params: {
        event_type: "status_changed",
        from: "2026-12-01T00:00:00.000Z",
        page: 1,
        page_size: 10,
      },
    });
  });
});
