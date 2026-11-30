import {describe, expect, it} from "vitest";
import type {LifeRecord} from "../src/api/life.ts";
import {
  blankDraft,
  buildLifeRecordInput,
  csvTemplate,
  draftFromRecord,
  importFormatOf,
  recordSummary,
  validateLifeRecordDraft,
} from "../src/views/life/life-rules.ts";

function sampleRecord(patch: Partial<LifeRecord>): LifeRecord {
  return {
    id: "r-1",
    record_type: "body",
    record_date: null,
    measured_at: "2026-12-01T07:00:00Z",
    sleep_start_at: null,
    wake_at: null,
    duration_minutes: null,
    exercise_type: null,
    distance_meters: null,
    meal_type: null,
    content: null,
    weight_kg: 70.5,
    note: null,
    created_at: "2026-12-01T07:00:00Z",
    updated_at: null,
    ...patch,
  };
}

describe("生活记录前端规则", () => {
  it("CSV 表头与导入格式识别", () => {
    expect(csvTemplate("body").trim()).toBe("measured_at,weight_kg,note");
    expect(csvTemplate("meal").trim()).toBe("record_date,meal_type,content,note");
    expect(importFormatOf("diet.CSV")).toBe("text/csv");
    expect(importFormatOf("sleep.json")).toBe("application/json");
    expect(importFormatOf("data.txt")).toBeNull();
  });

  it("睡眠必填与时长边界", () => {
    const draft = blankDraft("sleep");
    expect(validateLifeRecordDraft("sleep", draft)).not.toBeNull();

    draft.sleep_start_at = "2026-12-01T23:00";
    draft.wake_at = "2026-12-02T07:00";
    draft.duration_minutes = "480";
    expect(validateLifeRecordDraft("sleep", draft)).toBeNull();

    draft.duration_minutes = "0";
    expect(validateLifeRecordDraft("sleep", draft)).not.toBeNull();
    draft.duration_minutes = "1441";
    expect(validateLifeRecordDraft("sleep", draft)).not.toBeNull();
  });

  it("体重必须在 0–500 之间", () => {
    const draft = blankDraft("body");
    draft.weight_kg = "0";
    expect(validateLifeRecordDraft("body", draft)).not.toBeNull();

    draft.weight_kg = "500";
    expect(validateLifeRecordDraft("body", draft)).not.toBeNull();

    draft.weight_kg = "70.5";
    expect(validateLifeRecordDraft("body", draft)).toBeNull();
  });

  it("运动距离可选且必须非负", () => {
    const draft = blankDraft("exercise");
    draft.exercise_type = " 跑步 ";
    draft.duration_minutes = "30";
    draft.distance_meters = "-1";
    expect(validateLifeRecordDraft("exercise", draft)).not.toBeNull();

    draft.distance_meters = "";
    const input = buildLifeRecordInput("exercise", draft);
    expect(input.exercise_type).toBe("跑步");
    expect(input.distance_meters).toBeUndefined();
    expect(input.note).toBeUndefined();
  });

  it("饮食输入保留内容并去掉空白备注", () => {
    const draft = blankDraft("meal");
    draft.content = " 米饭 ";
    draft.note = "   ";
    const input = buildLifeRecordInput("meal", draft);
    expect(input.content).toBe("米饭");
    expect(input.meal_type).toBe("lunch");
    expect(input.note).toBeUndefined();
  });

  it("从记录还原草稿并生成摘要", () => {
    const record = sampleRecord({note: "晨起"});
    const draft = draftFromRecord(record);
    expect(draft.weight_kg).toBe("70.5");
    expect(draft.measured_at).toMatch(/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/);
    expect(draft.note).toBe("晨起");

    expect(recordSummary(record)).toContain("70.5 kg");
  });

  it("运动摘要按米/公里切换", () => {
    const short = sampleRecord({record_type: "exercise", exercise_type: "跑步", duration_minutes: 30, distance_meters: 500});
    expect(recordSummary(short)).toContain("500 m");

    const long = sampleRecord({record_type: "exercise", exercise_type: "跑步", duration_minutes: 30, distance_meters: 5000});
    expect(recordSummary(long)).toContain("5.00 km");
  });
});
