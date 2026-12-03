<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {DashboardData} from "../../api/analytics";
import {
  barPercent,
  formatMinutes,
  formatShortDate,
  maxSeriesMinutes,
} from "../../views/report/report-rules";

const props = defineProps<{
  data: DashboardData | null;
  loading: boolean;
  inProgressProjectCount?: number;
}>();

const hasTrend = computed(
  () => props.data !== null && maxSeriesMinutes(props.data.daily_series) > 0,
);

function barHeight(minutes: number): number {
  if (props.data === null) return 0;
  return barPercent(minutes, maxSeriesMinutes(props.data.daily_series));
}
</script>

<template>
  <section class="dashboard-panel">
    <header class="panel-head">
      <div>
        <h2>个人总览</h2>
        <p v-if="data">统计区间 {{ data.range.from }} 至 {{ data.range.to }} · {{ data.range.timezone }}</p>
      </div>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <template v-else-if="data">
      <div class="summary-grid">
        <div class="summary-card">
          <span class="summary-label">总学习时长</span>
          <span class="summary-value">{{ formatMinutes(data.summary.total_minutes) }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">学习活动</span>
          <span class="summary-value">{{ data.summary.session_count }} 次</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">活跃天数</span>
          <span class="summary-value">{{ data.summary.active_days }} 天</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">活跃项目</span>
          <span class="summary-value">{{ data.summary.active_project_count }} 个</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">进行中项目</span>
          <span class="summary-value">{{ inProgressProjectCount ?? 0 }} 个</span>
        </div>
      </div>

      <p class="def-note">
        学习活动＝区间内创建的学习记录条数（含 0 分钟记录）；活跃天数＝有学习记录的日期数；
        活跃项目＝区间内有学习记录的项目（未归属项目的记录不计入）；进行中项目＝当前状态为「进行中」的项目。
      </p>

      <div class="trend-block">
        <h3>学习趋势</h3>
        <p v-if="!hasTrend" class="muted">区间内暂无学习记录，暂不绘制趋势图。</p>
        <div v-else class="bars">
          <div v-for="point in data.daily_series" :key="point.date" class="bar-column">
            <div class="bar-track">
              <div
                class="bar-fill"
                :style="{height: `${barHeight(point.minutes)}%`}"
                :title="`${point.date}：${formatMinutes(point.minutes)}，${point.session_count} 次`"
              />
            </div>
            <span class="bar-label">{{ formatShortDate(point.date) }}</span>
          </div>
        </div>
      </div>

      <div class="projects-block">
        <h3>活跃项目</h3>
        <p v-if="data.active_projects.length === 0" class="muted">区间内暂无项目学习记录。</p>
        <ul v-else class="project-list">
          <li v-for="project in data.active_projects" :key="project.project_id">
            <RouterLink class="project-row" :to="`/projects/${project.project_id}`">
              <span class="project-name">{{ project.name }}</span>
              <span class="project-meta">{{ formatMinutes(project.minutes) }} · {{ project.session_count }} 次</span>
            </RouterLink>
          </li>
        </ul>
      </div>
    </template>
  </section>
</template>

<style scoped>
.dashboard-panel {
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

.def-note {
  margin: 10px 0 0;
  color: var(--ink-4);
  font-size: 11.5px;
  line-height: 1.6;
}

.summary-card {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 13px;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.summary-label {
  color: var(--ink-3);
  font-size: 11.5px;
}

.summary-value {
  color: var(--ink-1);
  font-size: 18px;
  font-weight: 700;
}

.trend-block,
.projects-block {
  margin-top: 18px;
}

h3 {
  margin: 0 0 10px;
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 650;
}

.bars {
  display: flex;
  align-items: flex-end;
  gap: 6px;
  height: 150px;
  padding: 8px 4px 0;
  border-bottom: 1px solid var(--line);
}

.bar-column {
  display: flex;
  flex: 1;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  height: 100%;
}

.bar-track {
  display: flex;
  align-items: flex-end;
  width: 100%;
  height: 100%;
}

.bar-fill {
  width: 100%;
  min-height: 2px;
  border-radius: 4px 4px 0 0;
  background: linear-gradient(180deg, var(--brand) 0%, #7aa8f8 100%);
  transition: height 0.25s var(--ease);
}

.bar-label {
  color: var(--ink-4);
  font-size: 10.5px;
  white-space: nowrap;
}

.muted {
  margin: 0;
  color: var(--ink-4);
  font-size: 12.5px;
}

.project-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.project-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 9px 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.project-name {
  color: var(--ink-1);
  font-size: 12.5px;
  font-weight: 600;
}

.project-meta {
  color: var(--ink-3);
  font-size: 11.5px;
}

@media (max-width: 800px) {
  .summary-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
