import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  createQuestionSet,
  deleteQuestionSet,
  fetchQuestionSet,
  fetchQuestionSets,
  replaceQuestionSetItems,
  updateQuestionSet,
} from "../src/api/question.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({items: [], total: 0});
});

describe("题组 API 请求契约", () => {
  it("列表与详情的路径和查询参数", async () => {
    await fetchQuestionSets({page: 2, page_size: 20, project_id: "p-1"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/question-sets",
      method: "GET",
      params: {page: 2, page_size: 20, project_id: "p-1"},
    });

    await fetchQuestionSet("set-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/question-sets/set-1",
      method: "GET",
    });
  });

  it("创建、修改、删除与整体替换成员", async () => {
    await createQuestionSet({title: "期末卷", question_ids: ["q-1", "q-2"]});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/question-sets",
      method: "POST",
      data: {title: "期末卷", question_ids: ["q-1", "q-2"]},
    });

    await updateQuestionSet("set-1", {title: "改名"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/question-sets/set-1",
      method: "PATCH",
      data: {title: "改名"},
    });

    await replaceQuestionSetItems("set-1", ["q-3"]);
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/question-sets/set-1/items",
      method: "PUT",
      data: {question_ids: ["q-3"]},
    });

    await deleteQuestionSet("set-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/question-sets/set-1",
      method: "DELETE",
    });
  });
});
