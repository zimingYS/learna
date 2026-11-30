<script setup lang="ts">
import type {LifeAnalysisData} from "../../api/analytics";
import {formatMinutes} from "../../views/report/report-rules";

const props = defineProps<{
  data: LifeAnalysisData | null;
  loading: boolean;
}>();

function weightText(value: number | null): string {
  return value === null ? "—" : `${value.toFixed(1)} kg`;
}

function changeText(value: number | null): string {
  if (value === null) return "—";
  const prefix = value > 0 ? "+" : "";
  return `${prefix}${value.toFixed(1)} kg`;
}

function distanceText(meters: number): string {
  if (meters === 0) return "0 m";
  if (meters >= 1000) return `${(meters / 1000).toFixed(2)} km`;
  return `${meters} m`;
}

function bodyAvailable(): boolean {
  return props.data !== null && props.data.body.latest_weight_kg !== null;
}
</script>

<template>
  <section class="life-panel">
    <header class="panel-head">
      <div>
        <h2>生活统计</h2>
        <p v-if="data">统计区间 {{ data.range.from }} 至 {{ data.range.to }} · {{ data.range.timezone }}</p>
        <p v-else>睡眠 / 运动 / 饮食 / 体重的基础汇总（可选模块）</p>
      </div>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <template v-else-if="data">
      <p v-if="!data.available" class="panel-empty">
        区间内没有生活记录。生活记录是可选模块，不影响学习统计。
      </p>

      <div class="summary-grid">
        <div class="summary-card">
          <span class="summary-label">睡眠天数</span>
          <span class="summary-value">{{ data.sleep.nights }} 天</span>
          <span class="summary-sub">日均 {{ formatMinutes(data.sleep.avg_duration_minutes) }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">运动次数</span>
          <span class="summary-value">{{ data.exercise.sessions }} 次</span>
          <span class="summary-sub">{{ formatMinutes(data.exercise.total_minutes) }} · {{ distanceText(data.exercise.total_distance_meters) }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">饮食记录</span>
          <span class="summary-value">{{ data.meal.total_count }} 餐</span>
          <span class="summary-sub">
            早 {{ data.meal.breakfast }} · 午 {{ data.meal.lunch }} · 晚 {{ data.meal.dinner }} · 加餐 {{ data.meal.snack }}
          </span>
        </div>
        <div class="summary-card">
          <span class="summary-label">最新体重</span>
          <span class="summary-value">{{ weightText(data.body.latest_weight_kg) }}</span>
          <span class="summary-sub">
            {{ bodyAvailable() ? `区间变化 ${changeText(data.body.weight_change_kg)}` : "暂无测量" }}
          </span>
        </div>
      </div>
    </template>
  </section>
</template>

<style scoped>
.life-panel {
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 17px;
  font-weight: 650;
}

.panel-head p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.panel-state {
  margin: 0;
  padding: 28px 0 8px;
  color: var(--ink-3);
  font-size: 12.5px;
  text-align: center;
}

.panel-empty {
  margin: 14px 0 0;
  padding: 10px 12px;
  border-radius: var(--radius-sm);
  background: var(--surface-muted);
  color: var(--ink-3);
  font-size: 12.5px;
}

.summary-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
  margin-top: 16px;
}

.summary-card {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.summary-label {
  color: var(--ink-3);
  font-size: 11.5px;
}

.summary-value {
  color: var(--ink-1);
  font-size: 17px;
  font-weight: 700;
}

.summary-sub {
  color: var(--ink-4);
  font-size: 11px;
  line-height: 1.5;
}

@media (max-width: 900px) {
  .summary-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
