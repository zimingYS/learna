// @vitest-environment happy-dom
import {mount} from "@vue/test-utils";
import {describe, expect, it} from "vitest";
import type {ProjectItem} from "../src/api/projects.ts";
import ProjectCard from "../src/components/projects/ProjectCard.vue";

function project(): ProjectItem {
  return {
    id: "p-1",
    name: "Rust 全栈",
    description: "完成一个可部署的全栈项目",
    theory_enabled: true,
    practice_enabled: true,
    project_type: "skill_development",
    status: "active",
    importance_level: 4,
    importance_override_until: null,
    deadline_type: "soft",
    deadline_at: null,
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

describe("项目卡任务统计状态", () => {
  it("请求失败时不伪装成暂无任务", () => {
    const wrapper = mount(ProjectCard, {
      props: {project: project(), contextState: "error"},
      global,
    });

    expect(wrapper.text()).toContain("统计暂不可用");
    expect(wrapper.text()).toContain("任务统计暂不可用");
    expect(wrapper.text()).not.toContain("尚未建立任务");
  });

  it("加载中与真实的零任务分开", async () => {
    const wrapper = mount(ProjectCard, {
      props: {project: project(), contextState: "loading"},
      global,
    });
    expect(wrapper.text()).toContain("统计中…");

    await wrapper.setProps({contextState: "ready", taskTotal: 0, taskDone: 0});
    expect(wrapper.text()).toContain("尚未建立任务");
    expect(wrapper.text()).toContain("安排一次技能练习任务");
  });

  it("展示任务完成数与下一步任务", () => {
    const wrapper = mount(ProjectCard, {
      props: {
        project: project(),
        contextState: "ready",
        taskTotal: 3,
        taskDone: 1,
        nextTaskTitle: "完成所有权练习",
        nextTaskMinutes: 40,
      },
      global,
    });

    expect(wrapper.text()).toContain("1 / 3 个任务");
    expect(wrapper.text()).toContain("完成所有权练习");
    expect(wrapper.text()).toContain("预计 40 分钟");
  });
});
