import type {
  ConsentCategory,
  LifeRecord,
  LifeRecordInput,
  LifeRecordType,
  MealType,
} from "../../api/life";
import {
  businessDateTimeInput,
  businessDateTimeIso,
  businessDateTimeText,
} from "../../lib/business-date";

export const LIFE_TYPE_OPTIONS: {value: LifeRecordType; label: string}[] = [
  {value: "sleep", label: "睡眠"},
  {value: "exercise", label: "运动"},
  {value: "meal", label: "饮食"},
  {value: "body", label: "体重"},
];

export const LIFE_TYPE_LABELS: Record<LifeRecordType, string> = {
  sleep: "睡眠",
  exercise: "运动",
  meal: "饮食",
  body: "体重",
};

export const MEAL_TYPE_OPTIONS: {value: MealType; label: string}[] = [
  {value: "breakfast", label: "早餐"},
  {value: "lunch", label: "午餐"},
  {value: "dinner", label: "晚餐"},
  {value: "snack", label: "加餐"},
];

export const MEAL_TYPE_LABELS: Record<MealType, string> = {
  breakfast: "早餐",
  lunch: "午餐",
  dinner: "晚餐",
  snack: "加餐",
};

export const CONSENT_LABELS: Record<ConsentCategory, string> = {
  all: "总开关",
  sleep: "睡眠",
  exercise: "运动",
  meal: "饮食",
  body: "体重",
};

export const CONSENT_HINTS: Record<ConsentCategory, string> = {
  all: "总开关；仅当总开关与对应类别同时授权时，AI 才可使用该类数据。",
  sleep: "入睡 / 起床时间、睡眠时长。",
  exercise: "运动类型、时长与距离。",
  meal: "餐次与饮食内容。",
  body: "体重测量值。",
};

export const IMPORT_HEADERS: Record<LifeRecordType, string[]> = {
  sleep: ["record_date", "sleep_start_at", "wake_at", "duration_minutes", "note"],
  exercise: ["record_date", "exercise_type", "duration_minutes", "distance_meters", "note"],
  meal: ["record_date", "meal_type", "content", "note"],
  body: ["measured_at", "weight_kg", "note"],
};

export interface LifeRecordDraft {
  record_date: string;
  sleep_start_at: string;
  wake_at: string;
  duration_minutes: string;
  exercise_type: string;
  distance_meters: string;
  meal_type: MealType;
  content: string;
  measured_at: string;
  weight_kg: string;
  note: string;
}

export function blankDraft(recordType: LifeRecordType): LifeRecordDraft {
  const today = localDate(new Date());
  return {
    record_date: today,
    sleep_start_at: "",
    wake_at: "",
    duration_minutes: "",
    exercise_type: "",
    distance_meters: "",
    meal_type: "lunch",
    content: "",
    measured_at: recordType === "body" ? localDateTime(new Date()) : "",
    weight_kg: "",
    note: "",
  };
}

export function draftFromRecord(record: LifeRecord): LifeRecordDraft {
  const draft = blankDraft(record.record_type);
  draft.record_date = record.record_date ?? draft.record_date;
  draft.sleep_start_at = record.sleep_start_at ? toLocalInput(record.sleep_start_at) : "";
  draft.wake_at = record.wake_at ? toLocalInput(record.wake_at) : "";
  draft.duration_minutes = record.duration_minutes === null ? "" : String(record.duration_minutes);
  draft.exercise_type = record.exercise_type ?? "";
  draft.distance_meters = record.distance_meters === null ? "" : String(record.distance_meters);
  draft.meal_type = record.meal_type ?? "lunch";
  draft.content = record.content ?? "";
  draft.measured_at = record.measured_at ? toLocalInput(record.measured_at) : draft.measured_at;
  draft.weight_kg = record.weight_kg === null ? "" : String(record.weight_kg);
  draft.note = record.note ?? "";
  return draft;
}

/// 前端只做输入收敛与提示；字段合法性最终由后端裁决。
export function validateLifeRecordDraft(
  recordType: LifeRecordType,
  draft: LifeRecordDraft,
): string | null {
  if (recordType === "sleep") {
    if (draft.sleep_start_at === "") return "请填写入睡时间";
    if (draft.wake_at === "") return "请填写起床时间";
    const duration = Number(draft.duration_minutes);
    if (!Number.isInteger(duration) || duration <= 0 || duration > 1440) {
      return "睡眠时长必须是 1–1440 的整数分钟";
    }
  }
  if (recordType === "exercise") {
    if (draft.record_date === "") return "请选择日期";
    if (draft.exercise_type.trim() === "") return "请填写运动类型";
    const duration = Number(draft.duration_minutes);
    if (!Number.isInteger(duration) || duration <= 0 || duration > 1440) {
      return "运动时长必须是 1–1440 的整数分钟";
    }
    if (draft.distance_meters !== "") {
      const distance = Number(draft.distance_meters);
      if (!Number.isInteger(distance) || distance < 0) return "距离必须是非负整数米";
    }
  }
  if (recordType === "meal") {
    if (draft.record_date === "") return "请选择日期";
    if (draft.content.trim() === "") return "请填写饮食内容";
  }
  if (recordType === "body") {
    if (draft.measured_at === "") return "请填写测量时间";
    const weight = Number(draft.weight_kg);
    if (!Number.isFinite(weight) || weight <= 0 || weight >= 500) {
      return "体重必须在 0–500 kg 之间";
    }
  }
  if (draft.note.trim().length > 500) return "备注不能超过 500 字";
  return null;
}

export function buildLifeRecordInput(
  recordType: LifeRecordType,
  draft: LifeRecordDraft,
): LifeRecordInput {
  const note = draft.note.trim() || undefined;
  if (recordType === "sleep") {
    return {
      sleep_start_at: toRfc3339(draft.sleep_start_at),
      wake_at: toRfc3339(draft.wake_at),
      duration_minutes: Number(draft.duration_minutes),
      note,
    };
  }
  if (recordType === "exercise") {
    return {
      record_date: draft.record_date,
      exercise_type: draft.exercise_type.trim(),
      duration_minutes: Number(draft.duration_minutes),
      distance_meters: draft.distance_meters === "" ? undefined : Number(draft.distance_meters),
      note,
    };
  }
  if (recordType === "meal") {
    return {
      record_date: draft.record_date,
      meal_type: draft.meal_type,
      content: draft.content.trim(),
      note,
    };
  }
  return {
    measured_at: toRfc3339(draft.measured_at),
    weight_kg: Number(draft.weight_kg),
    note,
  };
}

export function recordTitle(record: LifeRecord): string {
  switch (record.record_type) {
    case "sleep":
      return "睡眠";
    case "exercise":
      return record.exercise_type ?? "运动";
    case "meal":
      return record.meal_type === null ? "饮食" : MEAL_TYPE_LABELS[record.meal_type];
    case "body":
      return "体重";
  }
}

export function recordSummary(record: LifeRecord): string {
  switch (record.record_type) {
    case "sleep":
      return `${formatDateTime(record.sleep_start_at)} → ${formatDateTime(record.wake_at)} · ${record.duration_minutes ?? 0} 分钟`;
    case "exercise":
      return `${record.duration_minutes ?? 0} 分钟${distanceText(record.distance_meters)}`;
    case "meal":
      return record.content ?? "";
    case "body":
      return `${formatWeight(record.weight_kg)} · ${formatDateTime(record.measured_at)}`;
  }
}

export function recordDateText(record: LifeRecord): string {
  if (record.record_date !== null) return record.record_date;
  return record.measured_at === null ? "—" : formatDateTime(record.measured_at);
}

export function distanceText(meters: number | null): string {
  if (meters === null) return "";
  if (meters >= 1000) return ` · ${(meters / 1000).toFixed(2)} km`;
  return ` · ${meters} m`;
}

export function formatWeight(value: number | null): string {
  return value === null ? "—" : `${value.toFixed(1)} kg`;
}

export function formatDateTime(value: string | null): string {
  if (value === null) return "—";
  return businessDateTimeText(value) || "—";
}

export function csvTemplate(recordType: LifeRecordType): string {
  return `${IMPORT_HEADERS[recordType].join(",")}\n`;
}

export function importFormatOf(fileName: string): "application/json" | "text/csv" | null {
  const lower = fileName.toLowerCase();
  if (lower.endsWith(".json")) return "application/json";
  if (lower.endsWith(".csv")) return "text/csv";
  return null;
}

export function toLocalInput(value: string): string {
  return businessDateTimeInput(value);
}

export function toRfc3339(localValue: string): string | undefined {
  if (localValue === "") return undefined;
  const iso = businessDateTimeIso(localValue);
  return Number.isNaN(new Date(iso).getTime()) ? undefined : iso;
}

function localDate(date: Date): string {
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${date.getFullYear()}-${month}-${day}`;
}

function localDateTime(date: Date): string {
  const hours = String(date.getHours()).padStart(2, "0");
  const minutes = String(date.getMinutes()).padStart(2, "0");
  return `${localDate(date)}T${hours}:${minutes}`;
}
