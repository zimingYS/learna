import {beforeEach, describe, expect, it, vi} from "vitest";
import {generateAiQuestions} from "../src/api/ai.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({items: [], model: "stub", generated_at: "2026-12-02T00:00:00Z"});
});

describe("AI 生成题 API 请求契约", () => {
  it("携带题型、数量与上下文并放宽超时", async () => {
    await generateAiQuestions({
      question_type: "single_choice",
      count: 3,
      difficulty: 2,
      content_id: "c-1",
      topic: "所有权",
      reference_text: null,
    });

    expect(requestMock).toHaveBeenCalledWith({
      method: "POST",
      url: "/ai/questions/generate",
      data: {
        question_type: "single_choice",
        count: 3,
        difficulty: 2,
        content_id: "c-1",
        topic: "所有权",
        reference_text: null,
      },
      timeout: 100_000,
    });
  });

  it("允许仅凭知识点生成", async () => {
    await generateAiQuestions({question_type: "true_false", content_id: "c-2"});
    expect(requestMock).toHaveBeenCalledWith(
      expect.objectContaining({
        url: "/ai/questions/generate",
        data: {question_type: "true_false", content_id: "c-2"},
      }),
    );
  });
});
