// @vitest-environment happy-dom
import {flushPromises, mount} from "@vue/test-utils";
import {beforeEach, describe, expect, it, vi} from "vitest";
import type {ProjectItem} from "../src/api/projects.ts";
import {PROJECT_VIEW_STORAGE_KEY} from "../src/views/projects/project-list-rules.ts";

const store = vi.hoisted(() => ({
  items: [] as ProjectItem[],
  loading: false,
  total: 0,
  page: 1,
  totalPages: 1,
  status: "all" as const,
  includeArchived: false,
  error: "",
  load: vi.fn().mockResolvedValue(undefined),
  setStatus: vi.fn().mockResolvedValue(undefined),
  setIncludeArchived: vi.fn().mockResolvedValue(undefined),
  goToPage: vi.fn().mockResolvedValue(undefined),
}));

vi.mock("../src/stores/projects", () => ({
  useProjectsStore: () => store,
}));
vi.mock("../src/api/projects", () => ({
  fetchProjects: vi.fn().mockResolvedValue({items: [], total: 0}),
}));
vi.mock("../src/api/planning", () => ({
  fetchTaskSummaries: vi.fn().mockResolvedValue({
    items: [
      {
        project_id: "p-1",
        total: 2,
        done: 1,
        next_task: {
          id: "t-1",
          title: "下一步任务",
          status: "todo",
          priority: 5,
          due_at: null,
          estimated_minutes: 30,
        },
      },
    ],
  }),
}));
vi.mock("../src/api/http", () => ({
  describeError: (error: unknown) => String(error),
}));

import ProjectsView from "../src/views/ProjectsView.vue";

function project(): ProjectItem {
  return {
    id: "p-1",
    name: "Rust 全栈开发",
    description: "掌握 Rust 并完成 Web 后端项目",
    theory_enabled: true,
    practice_enabled: true,
    project_type: "skill_development",
    status: "active",
    importance_level: 4,
    importance_override_until: null,
    deadline_type: "none",
    deadline_at: null,
    archived_at: null,
    reopened_at: null,
    created_at: "2026-12-01T00:00:00Z",
    updated_at: "2026-12-01T00:00:00Z",
  };
}

const stubs = {
  ProjectCard: {template: "<div class=\"card-stub\" />"},
  ProjectListRow: {template: "<div class=\"list-stub\" />"},
  ProjectFormDialog: true,
  ProjectGridSkeleton: true,
  ProjectsEmptyState: true,
};

beforeEach(() => {
  localStorage.clear();
  store.items = [project()];
  store.loading = false;
  store.total = 1;
  store.page = 1;
  store.totalPages = 1;
});

describe("我的项目视图模式", () => {
  it("默认卡片视图，切换列表后记住选择", async () => {
    const wrapper = mount(ProjectsView, {global: {stubs}});
    await flushPromises();

    expect(wrapper.find(".card-stub").exists()).toBe(true);
    expect(wrapper.find(".list-stub").exists()).toBe(false);

    const listButton = wrapper
      .findAll("button")
      .find((button) => button.text() === "列表");
    expect(listButton).toBeDefined();
    await listButton?.trigger("click");
    await flushPromises();

    expect(wrapper.find(".list-stub").exists()).toBe(true);
    expect(wrapper.find(".card-stub").exists()).toBe(false);
    expect(localStorage.getItem(PROJECT_VIEW_STORAGE_KEY)).toBe("list");
  });
});
