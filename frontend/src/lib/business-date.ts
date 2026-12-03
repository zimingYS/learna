// 业务时区固定 Asia/Shanghai（中国无夏令时，固定 +8），与报表 SQL 口径一致。

const SHANGHAI_OFFSET_MS = 8 * 60 * 60 * 1000;
const DAY_MS = 24 * 60 * 60 * 1000;

function isoDate(date: Date): string {
  const shifted = new Date(date.getTime() + SHANGHAI_OFFSET_MS);
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${shifted.getUTCFullYear()}-${pad(shifted.getUTCMonth() + 1)}-${pad(shifted.getUTCDate())}`;
}

/** 业务时区下的今天（YYYY-MM-DD）。 */
export function businessToday(now = new Date()): string {
  return isoDate(now);
}

/** 业务时区下向前 offsetDays 天的日期。 */
export function businessDate(offsetDays: number, now = new Date()): string {
  return isoDate(new Date(now.getTime() - offsetDays * DAY_MS));
}

/** 业务日期当天的起点（UTC 时刻）。 */
export function businessDayStart(date: string): Date {
  return new Date(`${date}T00:00:00+08:00`);
}

/** 业务日期当天的终点（UTC 时刻），用于“今日到期”等比较。 */
export function businessDayEnd(date: string): Date {
  return new Date(`${date}T23:59:59.999+08:00`);
}

/** ISO 时间戳对应的业务日期；非法输入返回空串。 */
export function businessDateOf(iso: string): string {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? "" : isoDate(date);
}
/** ISO 时间戳转业务时区的 datetime-local 输入值（YYYY-MM-DDTHH:mm）。 */
export function businessDateTimeInput(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return "";
  const shifted = new Date(date.getTime() + SHANGHAI_OFFSET_MS);
  const pad = (part: number) => String(part).padStart(2, "0");
  return `${shifted.getUTCFullYear()}-${pad(shifted.getUTCMonth() + 1)}-${pad(shifted.getUTCDate())}T${pad(shifted.getUTCHours())}:${pad(shifted.getUTCMinutes())}`;
}

/** datetime-local 值按业务时区（+08:00）转 RFC3339。 */
export function businessDateTimeIso(local: string): string {
  if (local === "") return "";
  return local.length === 16 ? `${local}:00+08:00` : `${local}+08:00`;
}

/** ISO 时间戳按业务时区展示为 YYYY-MM-DD HH:mm。 */
export function businessDateTimeText(value: string): string {
  return businessDateTimeInput(value).replace("T", " ");
}
