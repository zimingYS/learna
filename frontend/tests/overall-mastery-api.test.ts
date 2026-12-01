import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  evaluateOverallMastery,
  fetchOverallMastery,
  fetchOverallMasteryDetail,
} from "../src/api/mastery.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({items: [], total: 0, current: null, history: []});
});

describe("overall mastery API 请求契约", () => {
  it("列表映射分页参数", async () => {
    await fetchOverallMastery({page: 2, page_size: 50});

    expect(requestMock).toHaveBeenCalledWith({
      url: "/overall-mastery",
      method: "GET",
      params: {page: 2, page_size: 50},
    });
  });

  it("详情与重算都带 content_id", async () => {
    await fetchOverallMasteryDetail("c-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/overall-mastery/c-1",
      method: "GET",
    });

    await evaluateOverallMastery("c-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/overall-mastery/c-1/evaluate",
      method: "POST",
    });
  });
});
