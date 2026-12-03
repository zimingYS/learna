// @vitest-environment happy-dom
import {mount} from "@vue/test-utils";
import {describe, expect, it} from "vitest";
import type {ProjectItem} from "../src/api/projects.ts";
import ProjectListRow from "../src/components/projects/ProjectListRow.vue";

function project(): ProjectItem {
  return {
    id: "p-1",
    name: "考研 2028",
    description: "系统推进专业课与公共课学习",
    theory_enabled: true,
    practice_enabled: true,
    project_type: "study",
    status: "active",
    importance_level: 5,
    importance_override_until: null,
    deadline_type: "fixed",
    deadline_at: "2026-12-10T00:00:00Z",
    archived_at: null,
    reopened_at: null,
    created_at: "2026-12-01T00:00:00Z",
    updated_at: "2026-12-01T00:00:00Z",
  };
}

const global = {
  stubs: {
    RouterLink: {template: "<a><slot /></a>"},
  },
};

describe("项目列表行", () => {
  it("任务统计失败显示暂不可用而不是零任务", () => {
    const wrapper = mount(ProjectListRow, {
      props: {project: project(), contextState: "error"},
      global,
    });

    expect(wrapper.text()).toContain("统计暂不可用");
    expect(wrapper.text()).toContain("任务统计暂不可用");
    expect(wrapper.text()).not.toContain("尚未建立任务");
  });

  it("真实零任务与完成进度分别展示", async () => {
    const wrapper = mount(ProjectListRow, {
      props: {project: project(), contextState: "ready", taskTotal: 0, taskDone: 0},
      global,
    });
    expect(wrapper.text()).toContain("尚未建立任务");

    await wrapper.setProps({
      contextState: "ready",
      taskTotal: 36,
      taskDone: 8,
      nextTaskTitle: "复习计算机组成原理",
      nextTaskMinutes: 60,
    });

    expect(wrapper.text()).toContain("8 / 36");
    expect(wrapper.text()).toContain("复习计算机组成原理");
    expect(wrapper.text()).toContain("预计 60 分钟");
    expect(wrapper.text()).toContain("I5");
  });
});
