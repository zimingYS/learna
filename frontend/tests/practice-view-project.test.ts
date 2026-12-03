// @vitest-environment happy-dom
import {flushPromises, mount} from "@vue/test-utils";
import {createMemoryHistory, createRouter} from "vue-router";
import {beforeEach, describe, expect, it, vi} from "vitest";

const api = vi.hoisted(() => ({
  fetchPracticeSessions: vi.fn(),
}));

vi.mock("../src/api/practice", () => ({
  fetchPracticeSessions: api.fetchPracticeSessions,
  fetchPracticeResult: vi.fn(),
  startPractice: vi.fn(),
}));
vi.mock("../src/api/http", () => ({
  describeError: (error: unknown) => String(error),
}));
vi.mock("../src/stores/refresh", () => ({
  useRefreshStore: () => ({invalidate: vi.fn()}),
}));

import PracticeView from "../src/views/PracticeView.vue";

function buildRouter(path: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {path: "/practice", component: PracticeView},
      {path: "/projects/:projectId/practice", component: PracticeView},
    ],
  });
  void router.push(path);
  return router;
}

const stubs = {
  PracticeSetup: true,
  PracticeRunner: true,
  PracticeResultPanel: true,
  WrongQuestionPanel: true,
  ProjectSectionTabs: true,
};

beforeEach(() => {
  api.fetchPracticeSessions.mockReset();
  api.fetchPracticeSessions.mockResolvedValue({items: [], total: 0});
});

describe("练习历史作用域", () => {
  it("项目练习页按当前项目过滤历史", async () => {
    const router = buildRouter("/projects/p-1/practice");
    await router.isReady();

    mount(PracticeView, {
      global: {plugins: [router], stubs},
    });
    await flushPromises();

    expect(api.fetchPracticeSessions).toHaveBeenCalledWith({
      page: 1,
      page_size: 10,
      project_id: "p-1",
    });
  });

  it("全局练习页不附带项目过滤", async () => {
    const router = buildRouter("/practice");
    await router.isReady();

    mount(PracticeView, {
      global: {plugins: [router], stubs},
    });
    await flushPromises();

    const query = api.fetchPracticeSessions.mock.calls[0]?.[0];
    expect(query).toMatchObject({page: 1, page_size: 10});
    expect(query).not.toHaveProperty("project_id");
  });
});
