import {request} from "./http";

// ==================== 类型 ====================

export type TodoStatus = "open" | "done";
export type TodoView = "all" | "today" | "overdue";

export interface TodoItem {
  id: string;
  project_id: string | null;
  title: string;
  note: string | null;
  status: TodoStatus;
  due_date: string | null;
  completed_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface TodoSummary {
  open: number;
  today: number;
  overdue: number;
  done_today: number;
}

export interface TodoListData {
  items: TodoItem[];
  total: number;
  summary: TodoSummary;
}

export interface TodoQueryInput {
  view?: TodoView;
  status?: TodoStatus;
  page?: number;
  page_size?: number;
  /** 业务时区的今天（YYYY-MM-DD），用于 today / overdue 筛选 */
  today?: string;
}

export interface CreateTodoInput {
  title: string;
  note?: string | null;
  due_date?: string | null;
  project_id?: string | null;
}

export interface UpdateTodoInput {
  title?: string;
  note?: string | null;
  due_date?: string | null;
  project_id?: string | null;
  status?: TodoStatus;
}

// ==================== API ====================

export function fetchTodos(query: TodoQueryInput = {}): Promise<TodoListData> {
  return request<TodoListData>({url: "/todos", method: "GET", params: query});
}

export function createTodo(input: CreateTodoInput): Promise<TodoItem> {
  return request<TodoItem>({url: "/todos", method: "POST", data: input});
}

/** 勾选完成传 `{status:"done"}`；后端会写 completed_at，取消完成清空。 */
export function updateTodo(id: string, input: UpdateTodoInput): Promise<TodoItem> {
  return request<TodoItem>({url: `/todos/${id}`, method: "PATCH", data: input});
}

export function deleteTodo(id: string): Promise<null> {
  return request<null>({url: `/todos/${id}`, method: "DELETE"});
}
