import {beforeEach, describe, expect, it, vi} from "vitest";

import {createTodo, deleteTodo, fetchTodos, updateTodo} from "../src/api/todos.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("待办端点契约", () => {
  it("列表走 GET /todos，并带筛选与业务日期", async () => {
    await fetchTodos({view: "today", today: "2026-12-04", page: 1, page_size: 50});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/todos",
      method: "GET",
      params: {view: "today", today: "2026-12-04", page: 1, page_size: 50},
    });
  });

  it("创建走 POST /todos", async () => {
    await createTodo({title: "买教材", due_date: "2026-12-04"});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/todos",
      method: "POST",
      data: {title: "买教材", due_date: "2026-12-04"},
    });
  });

  it("勾选完成走 PATCH /todos/:id 且只传 status", async () => {
    await updateTodo("t-1", {status: "done"});

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/todos/t-1",
      method: "PATCH",
      data: {status: "done"},
    });
  });

  it("删除走 DELETE /todos/:id", async () => {
    await deleteTodo("t-1");

    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/todos/t-1",
      method: "DELETE",
    });
  });
});
