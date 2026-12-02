import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  acceptProposal,
  fetchProposal,
  fetchProposals,
  proposePlanAdjustment,
  rejectProposal,
} from "../src/api/proposals.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("AI 提案端点契约", () => {
  it("列表把状态、项目与分页原样提交", async () => {
    await fetchProposals({status: "pending", project_id: "p-1", page: 1, page_size: 20});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/proposals",
      method: "GET",
      params: {status: "pending", project_id: "p-1", page: 1, page_size: 20},
    });
  });

  it("详情、接受、拒绝走预期方法与路径", async () => {
    await fetchProposal("p-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/proposals/p-1",
      method: "GET",
    });

    await acceptProposal("p-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/proposals/p-1/accept",
      method: "POST",
    });

    await rejectProposal("p-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/proposals/p-1/reject",
      method: "POST",
    });
  });

  it("生成请求提交周期", async () => {
    await proposePlanAdjustment({period_days: 14});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/ai/plans/propose",
      method: "POST",
      data: {period_days: 14},
      timeout: 100_000,
    });
  });
});
