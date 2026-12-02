import {beforeEach, describe, expect, it, vi} from "vitest";
import {
  createScheduledActivity,
  deleteScheduledActivity,
  fetchActivitySessions,
  fetchDailyGoals,
  fetchScheduledActivities,
  linkActivitySession,
  unlinkActivitySession,
  updateScheduledActivity,
  upsertDailyGoal,
} from "../src/api/schedule.ts";

const {requestMock} = vi.hoisted(() => ({requestMock: vi.fn()}));

vi.mock("../src/api/http.ts", () => ({
  describeError: vi.fn(),
  request: requestMock,
}));

beforeEach(() => {
  requestMock.mockReset();
  requestMock.mockResolvedValue({});
});

describe("调度端点契约", () => {
  it("每日目标查询与按日期 upsert", async () => {
    await fetchDailyGoals({from: "2026-11-30", to: "2026-12-06"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/daily-goals",
      method: "GET",
      params: {from: "2026-11-30", to: "2026-12-06"},
    });

    await upsertDailyGoal("2026-11-30", {target_minutes: 120, note: "晚自习"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/daily-goals/2026-11-30",
      method: "PUT",
      data: {target_minutes: 120, note: "晚自习"},
    });
  });

  it("计划活动列表与创建", async () => {
    await fetchScheduledActivities({
      from: "2026-11-30",
      to: "2026-11-30",
      status: "scheduled",
    });
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/scheduled-activities",
      method: "GET",
      params: {from: "2026-11-30", to: "2026-11-30", status: "scheduled"},
    });

    await createScheduledActivity({
      scheduled_date: "2026-11-30",
      planned_minutes: 60,
      activity_type: "free_learning",
      allow_conflict: false,
    });
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/scheduled-activities",
      method: "POST",
      data: {
        scheduled_date: "2026-11-30",
        planned_minutes: 60,
        activity_type: "free_learning",
        allow_conflict: false,
      },
    });
  });

  it("更新与删除计划活动", async () => {
    await updateScheduledActivity("a-1", {status: "completed"});
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/scheduled-activities/a-1",
      method: "PATCH",
      data: {status: "completed"},
    });

    await deleteScheduledActivity("a-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/scheduled-activities/a-1",
      method: "DELETE",
    });
  });

  it("按项目过滤计划活动", async () => {
    await fetchScheduledActivities({
      from: "2026-12-02",
      to: "2026-12-08",
      project_id: "p-1",
    });
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/scheduled-activities",
      method: "GET",
      params: {from: "2026-12-02", to: "2026-12-08", project_id: "p-1"},
    });
  });

  it("计划-学习记录关联端点", async () => {
    await fetchActivitySessions("a-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/scheduled-activities/a-1/sessions",
      method: "GET",
    });

    await linkActivitySession("a-1", "s-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/scheduled-activities/a-1/sessions",
      method: "POST",
      data: {learning_session_id: "s-1"},
    });

    await unlinkActivitySession("a-1", "s-1");
    expect(requestMock).toHaveBeenLastCalledWith({
      url: "/scheduled-activities/a-1/sessions/s-1",
      method: "DELETE",
    });
  });
});
