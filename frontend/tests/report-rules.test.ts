import {describe, expect, it} from "vitest";
import type {AnalyticsDailyPoint} from "../src/api/analytics.ts";
import {
  barPercent,
  formatMinutes,
  formatShortDate,
  maxSeriesMinutes,
  sumSeriesMinutes,
} from "../src/views/report/report-rules.ts";

const series: AnalyticsDailyPoint[] = [
  {date: "2026-11-24", minutes: 0, session_count: 0},
  {date: "2026-11-25", minutes: 90, session_count: 2},
  {date: "2026-11-26", minutes: 30, session_count: 1},
];

describe("报表展示规则", () => {
  it("时长格式化", () => {
    expect(formatMinutes(0)).toBe("0 分钟");
    expect(formatMinutes(45)).toBe("45 分钟");
    expect(formatMinutes(60)).toBe("1 小时");
    expect(formatMinutes(150)).toBe("2 小时 30 分钟");
  });

  it("序列求和与最大值", () => {
    expect(sumSeriesMinutes(series)).toBe(120);
    expect(maxSeriesMinutes(series)).toBe(90);
    expect(sumSeriesMinutes([])).toBe(0);
    expect(maxSeriesMinutes([])).toBe(0);
  });

  it("柱高按最大值缩放并保留可见下限", () => {
    expect(barPercent(90, 90)).toBe(100);
    expect(barPercent(30, 90)).toBe(33);
    expect(barPercent(0, 90)).toBe(0);
    expect(barPercent(1, 1000)).toBe(4);
  });

  it("短日期格式", () => {
    expect(formatShortDate("2026-11-24")).toBe("11/24");
    expect(formatShortDate("bad-date")).toBe("bad-date");
  });
});
