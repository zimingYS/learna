<script setup lang="ts">
import type {PlanAnalysisData} from "../../api/analytics";
import {barPercent, formatMinutes, formatShortDate} from "../../views/report/report-rules";

const props = defineProps<{
  data: PlanAnalysisData | null;
  loading: boolean;
}>();

function maxDailyMinutes(): number {
  if (props.data === null) return 0;
  return props.data.daily_series.reduce(
    (max, point) => Math.max(max, point.planned_minutes, point.actual_minutes),
    0,
  );
}

function rateText(rate: number): string {
  return `${Math.round(rate * 100)}%`;
}
</script>

<template>
  <section class="plan-panel">
    <header class="panel-head">
      <div>
        <h2>计划分析</h2>
        <p v-if="data">统计区间 {{ data.range.from }} 至 {{ data.range.to }} · {{ data.range.timezone }}</p>
        <p v-else>计划 vs 实际、完成率与任务完成趋势</p>
      </div>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <template v-else-if="data">
      <div class="summary-grid">
        <div class="summary-card">
          <span class="summary-label">计划时长</span>
          <span class="summary-value">{{ formatMinutes(data.summary.planned_minutes) }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">实际时长</span>
          <span class="summary-value">{{ formatMinutes(data.summary.actual_minutes) }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">偏差</span>
          <span
            class="summary-value"
            :class="{
              'summary-value--up': data.summary.variance_minutes > 0,
              'summary-value--down': data.summary.variance_minutes < 0,
            }"
          >
            {{ data.summary.variance_minutes > 0 ? "+" : "" }}{{ formatMinutes(data.summary.variance_minutes) }}
          </span>
        </div>
        <div class="summary-card">
          <span class="summary-label">完成率</span>
          <span class="summary-value">{{ rateText(data.summary.completion_rate) }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">完成任务</span>
          <span class="summary-value">{{ data.summary.task_completed_count }}</span>
        </div>
      </div>

      <div class="status-row">
        <span>已完成 {{ data.summary.completed_count }}</span>
        <span>已跳过 {{ data.summary.skipped_count }}</span>
        <span>已取消 {{ data.summary.cancelled_count }}</span>
        <span>待执行 {{ data.summary.scheduled_count }}</span>
        <span>计划总数 {{ data.summary.planned_count }}</span>
      </div>

      <div class="trend-block">
        <h3>每日计划 vs 实际</h3>
        <p v-if="maxDailyMinutes() === 0" class="muted">区间内暂无计划或实际学习记录。</p>
        <div v-else class="bars">
          <div v-for="point in data.daily_series" :key="point.date" class="bar-column">
            <div class="bar-track">
              <div
                class="bar-fill bar-fill--planned"
                :style="{height: `${barPercent(point.planned_minutes, maxDailyMinutes())}%`}"
                :title="`计划 ${formatMinutes(point.planned_minutes)}`"
              />
              <div
                class="bar-fill bar-fill--actual"
                :style="{height: `${barPercent(point.actual_minutes, maxDailyMinutes())}%`}"
                :title="`实际 ${formatMinutes(point.actual_minutes)}`"
              />
            </div>
            <span class="bar-label">{{ formatShortDate(point.date) }}</span>
          </div>
        </div>
        <div class="legend">
          <span><i class="legend-dot legend-dot--planned"/>计划</span>
          <span><i class="legend-dot legend-dot--actual"/>实际</span>
          <span>任务完成 {{ data.summary.task_completed_count }} 个</span>
        </div>
      </div>
    </template>
  </section>
</template>

<style scoped>
.plan-panel {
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

.summary-grid {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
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

.summary-value--up {
  color: var(--success-ink);
}

.summary-value--down {
  color: var(--rose-ink);
}

.status-row {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  margin-top: 12px;
  color: var(--ink-4);
  font-size: 11.5px;
}

.trend-block {
  margin-top: 18px;
}

h3 {
  margin: 0 0 9px;
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 650;
}

.bars {
  display: flex;
  align-items: flex-end;
  gap: 8px;
  height: 140px;
  padding-top: 4px;
  border-bottom: 1px solid var(--line);
}

.bar-column {
  display: flex;
  flex: 1;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  height: 100%;
}

.bar-track {
  display: flex;
  align-items: flex-end;
  justify-content: center;
  gap: 2px;
  width: 100%;
  height: 100%;
}

.bar-fill {
  width: 42%;
  min-height: 2px;
  border-radius: 3px 3px 0 0;
  transition: height 0.25s var(--ease);
}

.bar-fill--planned {
  background: #9dc3f1;
}

.bar-fill--actual {
  background: #7dbb9b;
}

.bar-label {
  color: var(--ink-4);
  font-size: 9.5px;
  white-space: nowrap;
}

.legend {
  display: flex;
  gap: 14px;
  margin-top: 8px;
  color: var(--ink-4);
  font-size: 11px;
}

.legend span {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.legend-dot {
  width: 8px;
  height: 8px;
  border-radius: 2px;
}

.legend-dot--planned {
  background: #9dc3f1;
}

.legend-dot--actual {
  background: #7dbb9b;
}

.muted {
  margin: 0;
  color: var(--ink-4);
  font-size: 12.5px;
}

@media (max-width: 900px) {
  .summary-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
