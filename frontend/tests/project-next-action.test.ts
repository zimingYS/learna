// @vitest-environment happy-dom
import {mount} from "@vue/test-utils";
import {describe, expect, it} from "vitest";
import type {TaskItem} from "../src/api/planning.ts";
import type {TaskContentItem} from "../src/api/taskContents.ts";
import ProjectNextAction from "../src/views/projects/overview/components/ProjectNextAction.vue";

const task: TaskItem = {
  id: "task-1",
  project_id: "p-1",
  milestone_id: null,
  stage_id: "stage-1",
  title: "完成所有权与借用综合练习",
  description: null,
  status: "todo",
  priority: 5,
  due_at: null,
  estimated_minutes: 40,
  completed_at: null,
  created_source: "user",
  created_at: "2026-12-01T00:00:00Z",
  updated_at: "2026-12-01T00:00:00Z",
};

function content(id: string, title: string): TaskContentItem {
  return {
    project_content_id: `pc-${id}`,
    content_id: id,
    title,
    target_mastery_level: null,
    current_status: "in_progress",
    relation_type: "required",
    sequence_no: 1,
    created_at: "2026-12-01T00:00:00Z",
  };
}

const global = {
  stubs: {
    RouterLink: {
      props: ["to"],
      template: "<a :href=\"to\"><slot /></a>",
    },
  },
};

describe("项目下一步行动", () => {
  it("任务关联多个内容时允许选择本次涉及内容", async () => {
    const wrapper = mount(ProjectNextAction, {
      props: {
        projectId: "p-1",
        task,
        contents: [content("c-1", "所有权"), content("c-2", "借用")],
        loading: false,
      },
      global,
    });

    const checkboxes = wrapper.findAll('input[type="checkbox"]');
    expect(checkboxes).toHaveLength(2);
    expect(wrapper.html()).toContain("所有权");
    expect(wrapper.html()).toContain("借用");

    await checkboxes[1].setValue(true);

    const start = wrapper
      .findAll("a")
      .find((link) => link.text() === "开始学习");
    const href = decodeURIComponent(start?.attributes("href") ?? "");
    expect(href).toContain("content_ids=c-1,c-2");
  });

  it("没有任务时引导去规划或添加内容", () => {
    const wrapper = mount(ProjectNextAction, {
      props: {projectId: "p-1", task: null, contents: [], loading: false},
      global,
    });

    expect(wrapper.text()).toContain("还没有可执行的下一步");
    expect(wrapper.text()).toContain("去规划");
    expect(wrapper.text()).toContain("去添加内容");
  });
});
