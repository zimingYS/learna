import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  createQuestion,
  fetchQuestion,
  fetchQuestionVersions,
  fetchQuestions,
  fetchWrongQuestions,
  reviewQuestion,
  updateQuestion,
  updateWrongQuestion,
} from "../src/api/question.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("题库端点契约", () => {
  it("列表把筛选条件原样带给后端", async () => {
    await fetchQuestions({
      page: 2,
      page_size: 50,
      question_type: "single_choice",
      review_status: "approved",
      keyword: "质数",
      include_archived: true,
    });

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/questions",
      method: "GET",
      params: {
        page: 2,
        page_size: 50,
        question_type: "single_choice",
        review_status: "approved",
        keyword: "质数",
        include_archived: true,
      },
    });
  });

  it("创建走 POST、修订走 PATCH、详情与版本走 GET", async () => {
    await createQuestion({
      question_type: "single_choice",
      stem: "以下哪个是质数？",
      answer_payload: {option_key: "B"},
      review_status: "draft",
    });
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/questions",
      method: "POST",
      data: {
        question_type: "single_choice",
        stem: "以下哪个是质数？",
        answer_payload: {option_key: "B"},
        review_status: "draft",
      },
    });

    await updateQuestion("q-1", {stem: "新题干"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/questions/q-1",
      method: "PATCH",
      data: {stem: "新题干"},
    });

    await fetchQuestion("q-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/questions/q-1",
      method: "GET",
    });

    await fetchQuestionVersions("q-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/questions/q-1/versions",
      method: "GET",
    });
  });

  it("审核动作带 action 与可选理由", async () => {
    await reviewQuestion("q-1", "reject", "答案依据不足");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/questions/q-1/review",
      method: "POST",
      data: {action: "reject", reason: "答案依据不足"},
    });

    await reviewQuestion("q-1", "approve");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/questions/q-1/review",
      method: "POST",
      data: {action: "approve", reason: undefined},
    });
  });

  it("错题本列表与状态标记", async () => {
    await fetchWrongQuestions({status: "all", page: 1});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/wrong-questions",
      method: "GET",
      params: {status: "all", page: 1},
    });

    await updateWrongQuestion("w-1", "mastered");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/wrong-questions/w-1",
      method: "PATCH",
      data: {status: "mastered"},
    });
  });
});
