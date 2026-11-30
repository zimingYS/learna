import {describe, expect, it} from "vitest";
import {
  formatMinutes,
  formatTimeRange,
  statusActions,
  toRfc3339,
  todayShanghai,
  validateActivityDraft,
} from "../src/views/schedule/schedule-rules.ts";

describe("调度展示与校验规则", () => {
  it("上海日期与 RFC 3339 转换", () => {
    expect(todayShanghai()).toMatch(/^\d{4}-\d{2}-\d{2}$/);
    expect(toRfc3339("2026-11-30T19:00")).toBe("2026-11-30T19:00:00+08:00");
  });

  it("时间区间与分钟展示", () => {
    expect(formatTimeRange(null, null)).toBe("未定时间");
    expect(formatMinutes(0)).toBe("0 分钟");
    expect(formatMinutes(90)).toBe("1 小时 30 分钟");
  });

  it("只有已计划可进入终态", () => {
    expect(statusActions("scheduled")).toHaveLength(3);
    expect(statusActions("completed")).toHaveLength(0);
    expect(statusActions("cancelled")).toHaveLength(0);
  });

  it("类型与引用组合校验", () => {
    expect(
      validateActivityDraft("2026-11-30", "", "", 60, "task", "", ""),
    ).toBe("任务类型必须选择任务");
    expect(
      validateActivityDraft("2026-11-30", "", "", 60, "review", "", ""),
    ).toBe("复习类型必须选择复习项");
    expect(
      validateActivityDraft("2026-11-30", "2026-11-30T20:00", "2026-11-30T19:00", 60, "free_learning", "", ""),
    ).toBe("结束时间不能早于开始时间");
    expect(
      validateActivityDraft("2026-11-30", "", "", 1441, "free_learning", "", ""),
    ).toBe("计划分钟数必须在 0–1440 之间");
    expect(
      validateActivityDraft("2026-11-30", "", "", 60, "free_learning", "", ""),
    ).toBeNull();
  });
});
