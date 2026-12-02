import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  abandonPracticeSession,
  fetchPracticeResult,
  fetchPracticeSessions,
  gradePracticeAnswer,
  startPractice,
  submitPracticeAnswer,
  submitPracticeSession,
} from "../src/api/practice.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("练习端点契约", () => {
  it("开始练习走 POST，模式与筛选条件原样提交", async () => {
    await startPractice({
      mode: "knowledge_point",
      content_id: "c-1",
      project_id: "p-1",
      question_count: 20,
    });

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/practice-sessions",
      method: "POST",
      data: {
        mode: "knowledge_point",
        content_id: "c-1",
        project_id: "p-1",
        question_count: 20,
      },
    });
  });

  it("提交单题与交卷路径带会话 id", async () => {
    await submitPracticeAnswer("s-1", {
      question_id: "q-1",
      answer: {option_key: "B"},
      duration_seconds: 30,
    });
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/practice-sessions/s-1/answers",
      method: "POST",
      data: {question_id: "q-1", answer: {option_key: "B"}, duration_seconds: 30},
    });

    await submitPracticeSession("s-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/practice-sessions/s-1/submit",
      method: "POST",
    });
  });

  it("结果与历史都是 GET", async () => {
    await fetchPracticeResult("s-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/practice-sessions/s-1",
      method: "GET",
    });

    await fetchPracticeSessions({page: 1, page_size: 10, status: "completed"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/practice-sessions",
      method: "GET",
      params: {page: 1, page_size: 10, status: "completed"},
    });
  });

  it("限时测试提交题组与时限，主观题走自评端点", async () => {
    await startPractice({
      mode: "timed",
      question_set_id: "set-1",
      time_limit_seconds: 300,
    });
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/practice-sessions",
      method: "POST",
      data: {mode: "timed", question_set_id: "set-1", time_limit_seconds: 300},
    });

    await gradePracticeAnswer("s-2", "q-2", 0.7);
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/practice-sessions/s-2/answers/q-2/grade",
      method: "POST",
      data: {score: 0.7},
    });

    await abandonPracticeSession("s-2");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/practice-sessions/s-2/abandon",
      method: "POST",
    });
  });
});
