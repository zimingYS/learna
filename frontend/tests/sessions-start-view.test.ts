// @vitest-environment happy-dom
import {flushPromises, mount} from "@vue/test-utils";
import {createMemoryHistory, createRouter} from "vue-router";
import {defineComponent} from "vue";
import {beforeEach, describe, expect, it, vi} from "vitest";

const store = vi.hoisted(() => ({
  timerStarted: false,
  error: "",
  selected: null,
  setProject: vi.fn().mockResolvedValue(undefined),
  load: vi.fn().mockResolvedValue(undefined),
  loadOptions: vi.fn().mockResolvedValue(undefined),
  loadEvidence: vi.fn().mockResolvedValue(undefined),
  resetTimer: vi.fn(),
  timerSnapshot: vi.fn(),
}));

vi.mock("../src/stores/sessions", () => ({
  useSessionsStore: () => store,
}));
vi.mock("../src/stores/refresh", () => ({
  useRefreshStore: () => ({invalidate: vi.fn()}),
}));
vi.mock("../src/api/schedule", () => ({
  linkActivitySession: vi.fn().mockResolvedValue({}),
}));
vi.mock("../src/api/http", () => ({
  describeError: (error: unknown) => String(error),
}));

import SessionsView from "../src/views/SessionsView.vue";

const SessionFormDialogStub = defineComponent({
  name: "SessionFormDialog",
  props: {
    open: Boolean,
    preset: Object,
    projectId: String,
    session: Object,
  },
  template: "<div class=\"form-dialog-stub\" />",
});

function buildRouter(path: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{path: "/sessions", component: SessionsView}],
  });
  void router.push(path);
  return router;
}

const stubs = {
  SessionFormDialog: SessionFormDialogStub,
  SessionTimerPanel: true,
  SessionListPanel: true,
  SessionDetailPanel: true,
  SessionProjectEditor: true,
  SessionContentEditor: true,
  SessionTaskEditor: true,
  EvidencePanel: true,
};

beforeEach(() => {
  store.timerStarted = false;
  store.timerSnapshot.mockReset();
  store.resetTimer.mockReset();
  store.setProject.mockClear();
});

describe("开始学习与计时草稿", () => {
  it("消费 create=1 并打开带上下文的记录表单", async () => {
    const router = buildRouter(
      "/sessions?create=1&project_id=p-1&task_id=t-1&content_id=c-1" +
        "&scheduled_activity_id=sa-1&activity_type=mixed&title=所有权练习&planned_minutes=45",
    );
    await router.isReady();

    const wrapper = mount(SessionsView, {
      global: {plugins: [router], stubs},
    });
    await flushPromises();

    const dialog = wrapper.findComponent(SessionFormDialogStub);
    expect(dialog.props("open")).toBe(true);
    expect(dialog.props("projectId")).toBe("p-1");
    expect(dialog.props("preset")).toMatchObject({
      projectId: "p-1",
      taskId: "t-1",
      contentId: "c-1",
      scheduledActivityId: "sa-1",
      activityType: "mixed",
      title: "所有权练习",
      plannedMinutes: 45,
    });
    expect(store.setProject).toHaveBeenCalledWith("p-1");
  });

  it("恢复计时草稿时要求用户确认，丢弃会清理草稿", async () => {
    store.timerStarted = true;
    const router = buildRouter("/sessions");
    await router.isReady();

    const wrapper = mount(SessionsView, {
      global: {plugins: [router], stubs},
    });
    await flushPromises();

    expect(wrapper.text()).toContain("检测到未提交的计时草稿");

    const discard = wrapper
      .findAll("button")
      .find((button) => button.text() === "丢弃草稿");
    expect(discard).toBeDefined();
    await discard?.trigger("click");

    expect(store.resetTimer).toHaveBeenCalledTimes(1);
    expect(wrapper.text()).not.toContain("检测到未提交的计时草稿");
  });
});
