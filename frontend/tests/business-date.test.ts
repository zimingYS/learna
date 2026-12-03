import {describe, expect, it} from "vitest";
import {
  businessDate,
  businessDateOf,
  businessDayEnd,
  businessDayStart,
  businessToday,
} from "../src/lib/business-date.ts";

describe("业务日期（Asia/Shanghai）", () => {
  const now = new Date("2026-12-02T16:30:00Z");

  it("跨 UTC 日界时按上海日期计算今天", () => {
    expect(businessToday(now)).toBe("2026-12-03");
    expect(businessDate(1, now)).toBe("2026-12-02");
    expect(businessDate(29, now)).toBe("2026-11-04");
  });

  it("ISO 时间戳按上海时区归日", () => {
    expect(businessDateOf("2026-12-02T15:59:59Z")).toBe("2026-12-02");
    expect(businessDateOf("2026-12-02T16:00:00Z")).toBe("2026-12-03");
    expect(businessDateOf("not-a-date")).toBe("");
  });

  it("日界与 SQL 的 +08 边界一致", () => {
    expect(businessDayStart("2026-12-03").toISOString()).toBe("2026-12-02T16:00:00.000Z");
    expect(businessDayEnd("2026-12-03").toISOString()).toBe("2026-12-03T15:59:59.999Z");
  });
});
