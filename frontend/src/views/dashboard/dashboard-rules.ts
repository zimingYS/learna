export interface DashboardLearningPoint {
  minutes: number;
}

/** 未设置目标与目标为零都不应显示 0/0 分钟。 */
export function hasDailyGoal(targetMinutes: number | null): boolean {
  return targetMinutes !== null && targetMinutes > 0;
}

/** 零值时间序列只是"尚无有效学习记录"，不绘制空折线。 */
export function hasLearningTrend(points: readonly DashboardLearningPoint[]): boolean {
  return points.some((point) => point.minutes > 0);
}

export function todayActivitySummary(
  activities: readonly {status: string}[],
): {planned: number; completed: number; pending: number} {
  const planned = activities.filter((item) => item.status !== "cancelled").length;
  const completed = activities.filter((item) => item.status === "completed").length;
  return {planned, completed, pending: planned - completed};
}
