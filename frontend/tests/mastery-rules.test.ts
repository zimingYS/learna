import {describe, expect, it} from "vitest";

import type {MasteryAssessmentItem} from "../src/api/mastery.ts";
import {
  adequacyLabel,
  confidenceLabel,
  currentRecognition,
  disagreementLabel,
  levelBadge,
  levelLabel,
  methodLabel,
  validateSelfAssessment,
} from "../src/views/mastery/mastery-rules.ts";

function item(overrides: Partial<MasteryAssessmentItem> = {}): MasteryAssessmentItem {
  return {
    id: "a-1",
    project_content_id: "pc-1",
    self_level: 3,
    system_level: null,
    recognized_level: 3,
    confidence: null,
    disagreement_status: null,
    assessment_reason: null,
    assessment_method: "self_report",
    evidence_adequacy: null,
    evidence_summary: null,
    assessed_at: "2026-11-28T14:00:00Z",
    confirmed_at: "2026-11-28T14:00:00Z",
    rejected_at: null,
    reject_reason: null,
    evidence: [],
    ...overrides,
  };
}

describe("掌握度展示规则", () => {
  it("等级名称取 PRD 的统一五级口径", () => {
    expect(levelLabel(0)).toBe("L0 尚未掌握");
    expect(levelLabel(4)).toBe("L4 迁移应用");
    expect(levelBadge(3)).toBe("L3");
    // 系统评价缺失时必须显示为「暂无」，不能落到 L0 上
    expect(levelLabel(null)).toBe("暂无");
    expect(levelBadge(null)).toBe("—");
  });

  it("未比较与一致分开显示", () => {
    // null＝没有系统评价，无从比较；none＝比较过且一致。两者混用就是伪造一致性
    expect(disagreementLabel(null)).toBe("未比较（无系统评价）");
    expect(disagreementLabel("none")).toBe("与系统评价一致");
    expect(disagreementLabel("significant")).toBe("显著分歧");
  });

  it("评价来源可读，且 rule:<版本> 不带死文本", () => {
    expect(methodLabel("self_report")).toBe("用户自评");
    expect(methodLabel("user_confirm")).toBe("确认系统评价");
    expect(methodLabel("rule:v1")).toBe("系统评价 v1");
  });

  it("ai: 前缀方法识别为 AI 建议", () => {
    expect(methodLabel("ai:qwen-max")).toBe("AI 建议 qwen-max");
  });

  it("证据充分程度四级标签", () => {
    expect(adequacyLabel("insufficient")).toBe("证据不足");
    expect(adequacyLabel("limited")).toBe("证据有限");
    expect(adequacyLabel("fairly_sufficient")).toBe("证据较充分");
    expect(adequacyLabel("sufficient")).toBe("证据充分");
    expect(adequacyLabel(null)).toBe("—");
  });

  it("AI 可信度格式化为百分比", () => {
    expect(confidenceLabel(0.85)).toBe("85.0%");
    expect(confidenceLabel(0.5)).toBe("50.0%");
    expect(confidenceLabel(null)).toBe("—");
  });

  it("当前认定取最近一条已确认的行，未确认建议不参与", () => {
    const pending = item({id: "a-2", system_level: 2, confirmed_at: null});
    const confirmed = item({id: "a-1", recognized_level: 3});

    expect(currentRecognition([pending, confirmed])?.id).toBe("a-1");
    expect(currentRecognition([pending])).toBeNull();
    expect(currentRecognition([])).toBeNull();
  });

  it("自评表单校验与后端同口径", () => {
    expect(validateSelfAssessment(null, "")).toContain("请先选择");
    expect(validateSelfAssessment(5, "")).toContain("L0–L4");
    expect(validateSelfAssessment(3, "理".repeat(2001))).toContain("2000");
    expect(validateSelfAssessment(3, "理".repeat(2000))).toBe("");
    expect(validateSelfAssessment(0, "")).toBe("");
  });
});
