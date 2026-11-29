import type {MasteryAssessmentItem} from "../../api/mastery";
import {MASTERY_LEVEL_LABELS} from "../contents/contents-rules";

// 等级名称统一取 PRD §7.1 的五级口径（L0 尚未掌握 … L4 迁移应用）。
// 常量放在 contents-rules 里是因为「目标掌握等级」先在那里落地；掌握度页复用同一份，
// 避免同一个概念在两张页面上叫法不同。
export {MASTERY_LEVEL_LABELS};

export const MASTERY_LEVEL_OPTIONS: {value: number; label: string}[] = [0, 1, 2, 3, 4].map(
  (level) => ({value: level, label: MASTERY_LEVEL_LABELS[level]}),
);

/** 徽标里只留 "L3"，完整语义放 title，避免窄栏被拉长 */
export function levelBadge(level: number | null): string {
  return level === null ? "—" : `L${level}`;
}

export function levelLabel(level: number | null): string {
  return level === null ? "暂无" : (MASTERY_LEVEL_LABELS[level] ?? `L${level}`);
}

export function levelTone(level: number | null): string {
  if (level === null) {
    return "neutral";
  }

  return ["neutral", "warning", "primary", "success", "success"][level] ?? "neutral";
}

/** 评价来源：自评 / 确认 / 规则引擎 / AI 建议（`ai:<模型名>`，模型名可能截断到 80 字符） */
export function methodLabel(method: string): string {
  if (method === "self_report") {
    return "用户自评";
  }
  if (method === "user_confirm") {
    return "确认系统评价";
  }
  if (method.startsWith("rule:")) {
    return `系统评价 ${method.slice(5)}`;
  }
  if (method.startsWith("ai:")) {
    return `AI 建议 ${method.slice(3)}`;
  }

  return method;
}

/** 证据充分程度四级（ADR-011 D2）：不足/有限/较充分/充分 */
export const ADEQUACY_LABELS: Record<string, string> = {
  insufficient: "证据不足",
  limited: "证据有限",
  fairly_sufficient: "证据较充分",
  sufficient: "证据充分",
};

export function adequacyLabel(
  adequacy: MasteryAssessmentItem["evidence_adequacy"],
): string {
  return adequacy === null ? "—" : (ADEQUACY_LABELS[adequacy] ?? adequacy);
}

export function adequacyTone(
  adequacy: MasteryAssessmentItem["evidence_adequacy"],
): string {
  switch (adequacy) {
    case "sufficient":
      return "success";
    case "fairly_sufficient":
      return "primary";
    case "limited":
      return "warning";
    default:
      return "neutral";
  }
}

/** AI 建议的可信度（0–1）展示为百分比，保留一位小数 */
export function confidenceLabel(confidence: number | null): string {
  return confidence === null ? "—" : `${(confidence * 100).toFixed(1)}%`;
}

/**
 * 分歧状态：`null` 与 `none` 必须分开显示。
 * 前者是「没有系统评价，无从比较」，后者是「比较过，两边一致」——混起来就是伪造一致性。
 */
export function disagreementLabel(status: MasteryAssessmentItem["disagreement_status"]): string {
  switch (status) {
    case "none":
      return "与系统评价一致";
    case "mild":
      return "轻微分歧";
    case "significant":
      return "显著分歧";
    default:
      return "未比较（无系统评价）";
  }
}

/** 当前认定 = 最近一条已确认的行（M06 §4 方案 A），未确认的建议行不算 */
export function currentRecognition(
  items: MasteryAssessmentItem[],
): MasteryAssessmentItem | null {
  return items.find((item) => item.confirmed_at !== null) ?? null;
}

export function formatAssessedAt(iso: string): string {
  const date = new Date(iso);

  if (Number.isNaN(date.getTime())) {
    return iso;
  }

  const pad = (value: number): string => String(value).padStart(2, "0");

  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(
    date.getHours(),
  )}:${pad(date.getMinutes())}`;
}

/** 自评表单的本地校验：等级必须 0–4，理由不超 2000 字（与后端同一口径） */
export function validateSelfAssessment(level: number | null, reason: string): string {
  if (level === null) {
    return "请先选择这次自评的等级";
  }
  if (!Number.isInteger(level) || level < 0 || level > 4) {
    return "掌握等级必须在 L0–L4 之间";
  }
  if (reason.trim().length > 2000) {
    return "评价理由最多 2000 字";
  }

  return "";
}
