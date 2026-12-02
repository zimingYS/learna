import {describe, expect, it} from "vitest";
import {
  hasDailyGoal,
  hasLearningTrend,
  todayActivitySummary,
} from "../src/views/dashboard/dashboard-rules.ts";

describe("首页行动中心规则", () => {
  it("未设置目标不显示 0/0 分钟", () => {
    expect(hasDailyGoal(null)).toBe(false);
    expect(hasDailyGoal(0)).toBe(false);
    expect(hasDailyGoal(90)).toBe(true);
  });

  it("零值序列不绘制趋势，任意有效时长才绘制", () => {
    expect(hasLearningTrend([])).toBe(false);
    expect(hasLearningTrend([{minutes: 0}, {minutes: 0}])).toBe(false);
    expect(hasLearningTrend([{minutes: 0}, {minutes: 1}])).toBe(true);
  });

  it("计划完成数与待执行数按状态拆分", () => {
    expect(todayActivitySummary([
      {status: "scheduled"},
      {status: "completed"},
      {status: "cancelled"},
    ])).toEqual({planned: 2, completed: 1, pending: 1});
  });
});
