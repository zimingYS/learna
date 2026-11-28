import {beforeEach, describe, expect, it, vi} from "vitest";

import {
  confirmAssessment,
  createAssessment,
  fetchAssessment,
  fetchAssessments,
} from "../src/api/mastery.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("掌握度评价端点契约", () => {
  it("历史查询走 GET /mastery-assessments，过滤条件原样带上", async () => {
    await fetchAssessments({project_content_id: "pc-1", page: 1, page_size: 100});

    expect(requestMock).toHaveBeenLastCalledWith({
      method: "GET",
      url: "/mastery-assessments",
      params: {project_content_id: "pc-1", page: 1, page_size: 100},
    });
  });

  it("详情走 GET /mastery-assessments/{id}", async () => {
    await fetchAssessment("a-1");

    expect(requestMock).toHaveBeenLastCalledWith({
      method: "GET",
      url: "/mastery-assessments/a-1",
    });
  });

  it("自评走 POST /mastery-assessments，只提交自评与理由", async () => {
    await createAssessment({
      project_content_id: "pc-1",
      self_level: 3,
      assessment_reason: "能独立做题",
      evidence_ids: ["e-1"],
      declare_achieved: false,
    });

    expect(requestMock).toHaveBeenLastCalledWith({
      method: "POST",
      url: "/mastery-assessments",
      data: {
        project_content_id: "pc-1",
        self_level: 3,
        assessment_reason: "能独立做题",
        evidence_ids: ["e-1"],
        declare_achieved: false,
      },
    });
  });

  it("确认走 POST /mastery-assessments/{id}/confirm，不提交任何等级", async () => {
    await confirmAssessment("a-1");

    // 确认的含义是接受系统结论，请求体里不能出现等级字段
    expect(requestMock).toHaveBeenLastCalledWith({
      method: "POST",
      url: "/mastery-assessments/a-1/confirm",
    });
  });
});
