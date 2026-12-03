<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {DashboardData} from "../../../api/analytics";
import type {OverallMasteryItem} from "../../../api/mastery";
import {hasLearningTrend} from "../dashboard-rules";

const props = defineProps<{
  dailySeries: DashboardData["daily_series"];
  overall: OverallMasteryItem[];
  dueReviewCount: number;
  loading: boolean;
}>();

const CHART = {
  width: 640,
  height: 190,
  left: 44,
  right: 22,
  top: 16,
  bottom: 28,
};

const LEVEL_COLORS = ["#cbd5e1", "#8b5cf6", "#f59e0b", "#3b82f6", "#22a95a"];

const points = computed(() => props.dailySeries.slice(-14));
const hasTrend = computed(() => hasLearningTrend(props.dailySeries));
const maxValue = computed(() => Math.max(...points.value.map((point) => point.minutes), 60));
const chartPoints = computed(() => {
  const usableWidth = CHART.width - CHART.left - CHART.right;
  const usableHeight = CHART.height - CHART.top - CHART.bottom;
  const step = points.value.length > 1 ? usableWidth / (points.value.length - 1) : 0;
  return points.value.map((point, index) => ({
    date: point.date,
    x: CHART.left + step * index,
    y: CHART.top + usableHeight - (point.minutes / maxValue.value) * usableHeight,
  }));
});
const chartLine = computed(() =>
  chartPoints.value.map((point, index) => `${index === 0 ? "M" : "L"}${point.x},${point.y}`).join(" "),
);
const chartArea = computed(() => {
  if (chartPoints.value.length === 0) return "";
  const baseline = CHART.height - CHART.bottom;
  const first = chartPoints.value[0];
  const last = chartPoints.value[chartPoints.value.length - 1];
  return `${chartLine.value} L${last.x},${baseline} L${first.x},${baseline} Z`;
});
const chartGrid = computed(() =>
  [0, 0.5, 1].map((ratio) => ({
    label: `${Math.round(maxValue.value * ratio)}`,
    y: CHART.top + (CHART.height - CHART.top - CHART.bottom) * (1 - ratio),
  })),
);
const chartXLabels = computed(() => {
  const step = chartPoints.value.length > 1 ? Math.ceil(chartPoints.value.length / 5) : 1;
  return chartPoints.value
    .filter((_, index) => index % step === 0 || index === chartPoints.value.length - 1)
    .map((point) => {
      const [, month, day] = point.date.split("-");
      return {label: `${Number(month)}/${Number(day)}`, x: point.x};
    });
});
const targetY = computed(() => {
  const target = props.dailySeries.length > 0 ? 60 : 0;
  if (target <= 0) return null;
  const usableHeight = CHART.height - CHART.top - CHART.bottom;
  return CHART.top + usableHeight - (target / maxValue.value) * usableHeight;
});

const masteryCounts = computed(() =>
  [0, 1, 2, 3, 4].map(
    (level) => props.overall.filter((item) => item.current_level === level).length,
  ),
);
const masteryTotal = computed(() => props.overall.length);
const masteryPercent = computed(() => {
  if (masteryTotal.value === 0) return null;
  const average =
    props.overall.reduce((sum, item) => sum + item.current_level, 0) / masteryTotal.value;
  return Number(((average / 4) * 100).toFixed(1));
});
const donutStyle = computed(() => {
  if (masteryTotal.value === 0) return {background: "conic-gradient(#eef2f9 0 100%)"};
  let offset = 0;
  const segments = masteryCounts.value.map((count, level) => {
    const start = (offset / masteryTotal.value) * 360;
    offset += count;
    const end = (offset / masteryTotal.value) * 360;
    return `${LEVEL_COLORS[level]} ${start}deg ${end}deg`;
  });
  return {background: `conic-gradient(${segments.join(", ")})`};
});
const donutLegend = computed(() =>
  masteryCounts.value
    .map((count, level) => ({level, count, color: LEVEL_COLORS[level]}))
    .filter((item) => item.count > 0),
);
</script>

<template>
  <section class="panel trend-panel">
    <header class="panel-head">
      <div class="panel-title">
        <span class="panel-icon panel-icon--brand">
          <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
               stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
            <path d="M4 19h16M6 15l4-4 3 3 5-6"/>
          </svg>
        </span>
        <div>
          <h2>学习进度概览</h2>
          <p>近 14 天学习时长与掌握度分布</p>
        </div>
      </div>
      <span class="panel-note">到期复习 {{ dueReviewCount }} 项</span>
    </header>

    <div class="trend-grid">
      <div v-if="loading" class="trend-empty">正在整理学习趋势…</div>
      <div v-else-if="!hasTrend" class="trend-empty">
        还没有有效学习记录。完成一次带时长的学习后，才会生成趋势。
      </div>
      <div v-else class="chart-wrap">
        <svg class="chart" role="img" aria-label="近 14 天学习时长趋势" viewBox="0 0 640 190">
          <defs>
            <linearGradient id="dashboard-area-fill" x1="0" x2="0" y1="0" y2="1">
              <stop offset="0%" stop-color="#3b82f6" stop-opacity="0.2"/>
              <stop offset="100%" stop-color="#3b82f6" stop-opacity="0"/>
            </linearGradient>
          </defs>

          <g v-for="line in chartGrid" :key="line.label">
            <line :x1="CHART.left" :x2="CHART.width - CHART.right" :y1="line.y" :y2="line.y" class="chart-grid-line"/>
            <text :x="CHART.left - 8" :y="line.y + 4" class="chart-axis-text" text-anchor="end">{{ line.label }}</text>
          </g>

          <line
            v-if="targetY !== null"
            :x1="CHART.left"
            :x2="CHART.width - CHART.right"
            :y1="targetY"
            :y2="targetY"
            class="chart-target-line"
          />

          <path :d="chartArea" fill="url(#dashboard-area-fill)"/>
          <path :d="chartLine" class="chart-line"/>
          <circle v-for="point in chartPoints" :key="point.date" :cx="point.x" :cy="point.y" class="chart-dot" r="3"/>
          <text
            v-for="label in chartXLabels"
            :key="label.label"
            :x="label.x"
            :y="CHART.height - 6"
            class="chart-axis-text"
            text-anchor="middle"
          >
            {{ label.label }}
          </text>
        </svg>

        <div class="chart-legend">
          <span class="legend-item"><span class="legend-dot legend-dot--brand"/>学习时长</span>
          <span class="legend-item"><span class="legend-dot legend-dot--target"/>目标线</span>
        </div>
      </div>

      <div class="mastery-card">
        <p class="mastery-title">掌握度分布（参考）</p>
        <div class="donut-wrap">
          <span class="donut" :style="donutStyle"/>
          <strong class="donut-center">{{ masteryPercent ?? "—" }}<small v-if="masteryPercent !== null">%</small></strong>
        </div>
        <ul class="donut-legend">
          <li v-for="item in donutLegend" :key="item.level">
            <span class="legend-dot" :style="{background: item.color}"/>
            <span>L{{ item.level }}</span>
            <strong>{{ item.count }}</strong>
          </li>
          <li v-if="donutLegend.length === 0" class="donut-empty">尚未形成掌握度数据</li>
        </ul>
        <RouterLink class="mastery-link" to="/overall-mastery">查看总体掌握 →</RouterLink>
      </div>
    </div>
  </section>
</template>

<style scoped>
.panel {
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.panel-head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
}

.panel-title {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}

.panel-title h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 680;
  line-height: 1.4;
}

.panel-title p {
  margin: 4px 0 0;
  color: var(--ink-4);
  font-size: 11.5px;
}

.panel-icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border-radius: 9px;
}

.panel-icon svg {
  width: 17px;
  height: 17px;
}

.panel-icon--brand {
  background: var(--brand-soft);
  color: var(--brand);
}

.panel-note {
  color: var(--ink-4);
  font-size: 11.5px;
}

.trend-grid {
  display: grid;
  align-items: stretch;
  gap: 18px;
  grid-template-columns: minmax(0, 1fr) 220px;
  margin-top: 16px;
}

.trend-empty {
  display: flex;
  min-height: 190px;
  align-items: center;
  justify-content: center;
  padding: 20px;
  border: 1px dashed var(--line-strong);
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  color: var(--ink-3);
  font-size: 12.5px;
  text-align: center;
}

.chart-wrap {
  min-width: 0;
}

.chart {
  display: block;
  width: 100%;
  height: auto;
}

.chart-grid-line {
  stroke: var(--line);
  stroke-dasharray: 3 5;
}

.chart-target-line {
  stroke: var(--amber);
  stroke-dasharray: 5 5;
  stroke-width: 1;
}

.chart-line {
  fill: none;
  stroke: var(--brand-strong);
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-width: 2.4;
}

.chart-dot {
  fill: var(--surface);
  stroke: var(--brand-strong);
  stroke-width: 1.8;
}

.chart-axis-text {
  fill: var(--ink-4);
  font-size: 10px;
}

.chart-legend {
  display: flex;
  gap: 16px;
  margin-top: 4px;
  color: var(--ink-4);
  font-size: 10.5px;
}

.legend-item {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.legend-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
}

.legend-dot--brand {
  background: var(--brand);
}

.legend-dot--target {
  background: var(--amber);
}

.mastery-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 14px;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.mastery-title {
  margin: 0;
  color: var(--ink-3);
  font-size: 11.5px;
}

.donut-wrap {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 120px;
  height: 120px;
  margin: 10px 0;
}

.donut {
  position: absolute;
  width: 100%;
  height: 100%;
  border-radius: 50%;
  mask: radial-gradient(circle, transparent 52%, #000 53%);
  -webkit-mask: radial-gradient(circle, transparent 52%, #000 53%);
}

.donut-center {
  position: relative;
  color: var(--ink-1);
  font-size: 23px;
  font-weight: 720;
}

.donut-center small {
  font-size: 11px;
  font-weight: 500;
}

.donut-legend {
  display: grid;
  gap: 3px;
  width: 100%;
  padding: 0;
  margin: 0;
  list-style: none;
}

.donut-legend li {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--ink-3);
  font-size: 10.5px;
}

.donut-legend strong {
  margin-left: auto;
  color: var(--ink-2);
}

.donut-empty {
  justify-content: center;
  color: var(--ink-4) !important;
}

.mastery-link {
  margin-top: 8px;
  color: var(--brand-strong);
  font-size: 10.5px;
  font-weight: 600;
  text-decoration: none;
}

@media (max-width: 1080px) {
  .trend-grid {
    grid-template-columns: minmax(0, 1fr);
  }

  .mastery-card {
    flex-direction: row;
    flex-wrap: wrap;
    justify-content: center;
    gap: 14px;
  }

  .donut-wrap {
    margin: 0;
  }

  .donut-legend {
    width: auto;
    min-width: 130px;
  }
}
</style>
