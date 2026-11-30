import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  createLifeRecord,
  deleteLifeRecord,
  fetchLifeConsents,
  fetchLifeRecord,
  fetchLifeRecords,
  importLifeRecords,
  updateLifeRecord,
  upsertLifeConsent,
} from "../src/api/life.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("生活记录端点契约", () => {
  it("列表把类型、区间与分页原样提交", async () => {
    await fetchLifeRecords({
      type: "sleep",
      from: "2026-12-01",
      to: "2026-12-07",
      page: 2,
      page_size: 20,
    });

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/life-records",
      method: "GET",
      params: {
        type: "sleep",
        from: "2026-12-01",
        to: "2026-12-07",
        page: 2,
        page_size: 20,
      },
    });
  });

  it("CRUD 携带 type 查询参数", async () => {
    await fetchLifeRecord("r-1", "exercise");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/life-records/r-1",
      method: "GET",
      params: {type: "exercise"},
    });

    await createLifeRecord("meal", {record_date: "2026-12-01", meal_type: "lunch"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/life-records",
      method: "POST",
      params: {type: "meal"},
      data: {record_date: "2026-12-01", meal_type: "lunch"},
    });

    await updateLifeRecord("r-1", "body", {weight_kg: 70.5});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/life-records/r-1",
      method: "PATCH",
      params: {type: "body"},
      data: {weight_kg: 70.5},
    });

    await deleteLifeRecord("r-1", "body");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/life-records/r-1",
      method: "DELETE",
      params: {type: "body"},
    });
  });

  it("导入按内容类型发送原始 body", async () => {
    await importLifeRecords("meal", "text/csv", "record_date,meal_type,content,note\n");

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/life-records/import",
      method: "POST",
      params: {type: "meal"},
      data: "record_date,meal_type,content,note\n",
      headers: {"Content-Type": "text/csv"},
    });
  });

  it("授权列表与类别级 upsert", async () => {
    await fetchLifeConsents();
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/life-consents",
      method: "GET",
    });

    await upsertLifeConsent("sleep", {granted: true, purpose: "生成作息建议"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/life-consents/sleep",
      method: "PUT",
      data: {granted: true, purpose: "生成作息建议"},
    });

    await upsertLifeConsent("sleep", {granted: false});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/life-consents/sleep",
      method: "PUT",
      data: {granted: false},
    });
  });
});
