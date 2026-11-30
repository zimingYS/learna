import type {AnalyticsDailyPoint} from "../../api/analytics";

export const LEVEL_LABELS: Record<number, string> = {
  0: "L0 未接触",
  1: "L1 初步了解",
  2: "L2 基本理解",
  3: "L3 熟练应用",
  4: "L4 精通掌握",
};

export function formatMinutes(minutes: number): string {
  if (minutes <= 0) {
    return "0 分钟";
  }
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (hours === 0) {
    return `${rest} 分钟`;
  }
  if (rest === 0) {
    return `${hours} 小时`;
  }
  return `${hours} 小时 ${rest} 分钟`;
}

export function sumSeriesMinutes(series: AnalyticsDailyPoint[]): number {
  return series.reduce((sum, point) => sum + point.minutes, 0);
}

export function maxSeriesMinutes(series: AnalyticsDailyPoint[]): number {
  return series.reduce((max, point) => Math.max(max, point.minutes), 0);
}

export function barPercent(minutes: number, max: number): number {
  if (max <= 0 || minutes <= 0) {
    return 0;
  }
  return Math.max(4, Math.round((minutes / max) * 100));
}

export function formatShortDate(value: string): string {
  const parts = value.split("-");
  if (parts.length !== 3) {
    return value;
  }
  return `${Number(parts[1])}/${Number(parts[2])}`;
}
