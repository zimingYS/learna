import {describe, expect, it} from "vitest";
import {
  COMMITMENT_METRIC_OPTIONS,
  COMMITMENT_PERIOD_OPTIONS,
  COMMITMENT_RISK_LABELS,
  describeConflict,
  formatProgressValue,
  formatRuleTarget,
  PRIORITY_MARKER_OPTIONS,
  PRIORITY_MARKER_LABELS,
  PRIORITY_STATUS_LABELS,
  progressPercent,
  PROJECT_EVENT_OPTIONS,
} from "../src/views/projects/project-scheduling-rules.ts";

describe("project scheduling 展示规则", () => {
  it("五类临时标记与状态文案齐全", () => {
    expect(PRIORITY_MARKER_OPTIONS).toHaveLength(5);
    expect(PRIORITY_MARKER_LABELS.paused_commitment).toBe("暂停投入");
    expect(PRIORITY_STATUS_LABELS.cancelled).toBe("已取消");
  });

  it("周期、指标、风险与事件类型选项齐全", () => {
    expect(COMMITMENT_PERIOD_OPTIONS.map((item) => item.value)).toEqual([
      "daily",
      "weekly",
      "monthly",
    ]);
    expect(COMMITMENT_METRIC_OPTIONS).toHaveLength(2);
    expect(COMMITMENT_RISK_LABELS.at_risk).toBe("有风险");
    expect(PROJECT_EVENT_OPTIONS.map((item) => item.value)).toContain("commitment_rule_changed");
  });

  it("进度百分比在 0–100 之间并防御除零", () => {
    expect(progressPercent(100, 45)).toBe(45);
    expect(progressPercent(100, 200)).toBe(100);
    expect(progressPercent(0, 10)).toBe(0);
  });

  it("规则目标与进度值的文案按指标区分", () => {
    expect(formatRuleTarget("weekly", "learning_minutes", 300)).toBe(
      "每周 · 学习时长（分钟） 300",
    );
    expect(formatProgressValue("learning_minutes", 120)).toBe("120 分钟");
    expect(formatProgressValue("learning_days", 3)).toBe("3 天");
  });

  it("冲突提示沿用后端 message", () => {
    expect(
      describeConflict({
        kind: "paused_vs_commitment_rule",
        message: "暂停投入与启用中的投入保障规则冲突，请确认或调整",
        related_type: "commitment_rule",
        related_id: "r-1",
      }),
    ).toBe("暂停投入与启用中的投入保障规则冲突，请确认或调整");
  });
});
