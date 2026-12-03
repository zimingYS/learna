import {beforeEach, describe, expect, it, vi} from "vitest";

import {searchAll} from "../src/api/search.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({items: [], total: 0, query: ""});
});

describe("全局搜索端点契约", () => {
  it("带关键词与每类数量走 GET /search", async () => {
    await searchAll("Rust 所有权");

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/search",
      method: "GET",
      params: {q: "Rust 所有权", limit: 8},
    });
  });

  it("可自定义每类结果上限", async () => {
    await searchAll("复习", 5);

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/search",
      method: "GET",
      params: {q: "复习", limit: 5},
    });
  });
});
