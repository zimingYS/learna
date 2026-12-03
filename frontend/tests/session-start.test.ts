import {describe, expect, it} from "vitest";
import type {ScheduledActivity} from "../src/api/schedule.ts";
import {
  activityStartContext,
  parseSessionStartQuery,
  sessionStartPath,
  sessionStartQuery,
} from "../src/views/sessions/session-start.ts";

function activity(overrides: Partial<ScheduledActivity> = {}): ScheduledActivity {
  return {
    id: "sa-1",
    scheduled_date: "2026-12-03",
    starts_at: null,
    ends_at: null,
    planned_minutes: 45,
    activity_type: "task",
    task_id: "task-1",
    review_item_id: null,
    content_id: "content-1",
    project_id: "project-1",
    title: "  完成所有权练习  ",
    status: "scheduled",
    source: "user",
    ...overrides,
  };
}

describe("开始学习上下文", () => {
  it("计划活动映射为项目/任务/内容/计划引用", () => {
    const context = activityStartContext(activity());

    expect(context).toEqual({
      projectId: "project-1",
      taskId: "task-1",
      contentId: "content-1",
      scheduledActivityId: "sa-1",
      activityType: "mixed",
      title: "完成所有权练习",
      plannedMinutes: 45,
    });
  });

  it("复习类计划映射为 review，且不带零分钟预计", () => {
    const context = activityStartContext(
      activity({activity_type: "review", title: null, planned_minutes: 0, task_id: null}),
    );

    expect(context.activityType).toBe("review");
    expect(context.title).toBeUndefined();
    expect(context.plannedMinutes).toBeUndefined();
  });

  it("生成可解析的 /sessions 深链", () => {
    const path = sessionStartPath({
      projectId: "project-1",
      taskId: "task-1",
      activityType: "mixed",
      title: "完成所有权练习",
      plannedMinutes: 45,
    });

    expect(path.startsWith("/sessions?create=1")).toBe(true);

    const query = Object.fromEntries(new URLSearchParams(path.split("?")[1] ?? ""));
    expect(parseSessionStartQuery(query)).toEqual({
      projectId: "project-1",
      taskId: "task-1",
      contentId: undefined,
      scheduledActivityId: undefined,
      activityType: "mixed",
      title: "完成所有权练习",
      plannedMinutes: 45,
    });
  });

  it("忽略非法活动类型与非正整数分钟", () => {
    const context = parseSessionStartQuery({
      activity_type: "unknown",
      planned_minutes: "0",
      project_id: "  ",
    });

    expect(context.activityType).toBeUndefined();
    expect(context.plannedMinutes).toBeUndefined();
    expect(context.projectId).toBeUndefined();
  });

  it("支持一次带入多个学习内容", () => {
    const path = sessionStartPath({
      projectId: "project-1",
      contentIds: ["content-1", "content-2", "content-1"],
    });
    const query = Object.fromEntries(new URLSearchParams(path.split("?")[1] ?? ""));

    expect(query.content_ids).toBe("content-1,content-2");
    expect(parseSessionStartQuery(query).contentIds).toEqual(["content-1", "content-2"]);
  });

  it("查询参数只保留已填写的字段", () => {
    expect(sessionStartQuery({projectId: "p-1"})).toEqual({
      create: "1",
      project_id: "p-1",
    });
  });
});
