import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  addTaskContent,
  fetchTaskContents,
  removeTaskContent,
} from "../src/api/taskContents.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({items: [], total: 0});
});

describe("任务内容关联端点契约", () => {
  it("列表按项目与任务定位", async () => {
    await fetchTaskContents("p-1", "t-1");

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-1/tasks/t-1/contents",
      method: "GET",
    });
  });

  it("关联提交项目内容与可选的关系字段", async () => {
    await addTaskContent("p-1", "t-1", {
      project_content_id: "pc-1",
      relation_type: "supporting",
      sequence_no: 2,
    });

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-1/tasks/t-1/contents",
      method: "POST",
      data: {
        project_content_id: "pc-1",
        relation_type: "supporting",
        sequence_no: 2,
      },
    });
  });

  it("解除关联带项目内容主键", async () => {
    await removeTaskContent("p-1", "t-1", "pc-1");

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/projects/p-1/tasks/t-1/contents/pc-1",
      method: "DELETE",
    });
  });
});
