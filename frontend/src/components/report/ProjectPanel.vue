<script setup lang="ts">
import type {ProjectAnalysisData} from "../../api/analytics";
import type {ProjectItem} from "../../api/projects";
import {RouterLink} from "vue-router";
import {
  barPercent,
  formatMinutes,
  formatShortDate,
  maxSeriesMinutes,
} from "../../views/report/report-rules";

const props = defineProps<{
  data: ProjectAnalysisData | null;
  loading: boolean;
  projects: ProjectItem[];
  selectedId: string;
  locked?: boolean;
}>();

const emit = defineEmits<{select: [id: string]}>();

const STATUS_LABELS: Record<string, string> = {
  draft: "草稿",
  active: "进行中",
  paused: "暂停",
  completed: "已完成",
  archived: "已归档",
};

function barHeight(minutes: number): number {
  if (props.data === null) return 0;
  return barPercent(minutes, maxSeriesMinutes(props.data.daily_series));
}
</script>

<template>
  <section class="project-panel">
    <header class="panel-head">
      <div>
        <h2>项目分析</h2>
        <p>时间投入、任务完成与当前路线阶段</p>
      </div>
      <select
        v-if="!locked"
        class="pf-input project-select"
        :value="selectedId"
        @change="emit('select', ($event.target as HTMLSelectElement).value)"
      >
        <option value="">选择项目</option>
        <option v-for="project in projects" :key="project.id" :value="project.id">
          {{ project.name }}
        </option>
      </select>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <p v-else-if="data === null" class="panel-state">选择项目查看分析。</p>

    <template v-else>
      <div class="project-meta">
        <RouterLink class="project-name project-link" :to="`/projects/${data.project.id}`">
          {{ data.project.name }}
        </RouterLink>
        <span class="status-chip">{{ STATUS_LABELS[data.project.status] ?? data.project.status }}</span>
        <span class="muted">{{ data.range.from }} 至 {{ data.range.to }}</span>
        <RouterLink class="project-link" :to="`/projects/${data.project.id}`">进入工作台 →</RouterLink>
      </div>

      <div class="summary-grid">
        <div class="summary-card">
          <span class="summary-label">时间投入</span>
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
      </div>

      <div class="trend-block">
        <h3>时间投入趋势</h3>
        <p v-if="maxSeriesMinutes(data.daily_series) === 0" class="muted">区间内暂无项目学习记录，暂不绘制趋势图。</p>
        <div v-else class="bars">
          <div v-for="point in data.daily_series" :key="point.date" class="bar-column">
            <div class="bar-track">
              <div
                class="bar-fill"
                :style="{height: `${barHeight(point.minutes)}%`}"
                :title="`${point.date}：${formatMinutes(point.minutes)}`"
              />
            </div>
            <span class="bar-label">{{ formatShortDate(point.date) }}</span>
          </div>
        </div>
      </div>

      <div class="stats-row">
        <div class="stats-block">
          <h3>任务完成</h3>
          <div class="stat-grid">
            <div class="stat-cell"><span>总数</span><strong>{{ data.task_stats.total }}</strong></div>
            <div class="stat-cell"><span>待办</span><strong>{{ data.task_stats.todo }}</strong></div>
            <div class="stat-cell"><span>进行中</span><strong>{{ data.task_stats.in_progress }}</strong></div>
            <div class="stat-cell"><span>阻塞</span><strong>{{ data.task_stats.blocked }}</strong></div>
            <div class="stat-cell"><span>已完成</span><strong>{{ data.task_stats.completed }}</strong></div>
            <div class="stat-cell"><span>已取消</span><strong>{{ data.task_stats.cancelled }}</strong></div>
          </div>
        </div>

        <div class="stats-block">
          <h3>阶段进度</h3>
          <div class="stat-grid">
            <div class="stat-cell"><span>总数</span><strong>{{ data.stage_stats.total }}</strong></div>
            <div class="stat-cell"><span>待开始</span><strong>{{ data.stage_stats.pending }}</strong></div>
            <div class="stat-cell"><span>进行中</span><strong>{{ data.stage_stats.active }}</strong></div>
            <div class="stat-cell"><span>已完成</span><strong>{{ data.stage_stats.completed }}</strong></div>
            <div class="stat-cell"><span>已跳过</span><strong>{{ data.stage_stats.skipped }}</strong></div>
          </div>
        </div>
      </div>
    </template>
  </section>
</template>

<style scoped>
.project-panel {
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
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

.project-select {
  width: 180px;
  flex-shrink: 0;
}

.panel-state {
  margin: 0;
  padding: 28px 0 8px;
  color: var(--ink-3);
  font-size: 12.5px;
  text-align: center;
}

.project-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  margin: 12px 0;
}

.project-link {
  color: var(--brand-strong);
  font-size: 12px;
  font-weight: 600;
  text-decoration: none;
}

.project-link:hover {
  text-decoration: underline;
}

.project-name {
  color: var(--ink-1);
  font-size: 14px;
  font-weight: 650;
}

.status-chip {
  padding: 2px 8px;
  border-radius: 999px;
  background: var(--brand-soft);
  color: var(--brand);
  font-size: 11.5px;
}

.muted {
  color: var(--ink-4);
  font-size: 11.5px;
}

.summary-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
  margin-top: 14px;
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
  gap: 4px;
  height: 90px;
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
  width: 100%;
  height: 100%;
}

.bar-fill {
  width: 100%;
  min-height: 2px;
  border-radius: 3px 3px 0 0;
  background: #7aa8f8;
}

.bar-label {
  color: var(--ink-4);
  font-size: 9.5px;
  white-space: nowrap;
}

.stats-row {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
  margin-top: 18px;
}

.stat-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 6px;
}

.stat-cell {
  display: flex;
  justify-content: space-between;
  gap: 6px;
  padding: 7px 9px;
  border: 1px solid var(--line);
  border-radius: var(--radius-sm);
  color: var(--ink-3);
  font-size: 11.5px;
}

.stat-cell strong {
  color: var(--ink-1);
  font-weight: 700;
}

@media (max-width: 800px) {
  .stats-row {
    grid-template-columns: 1fr;
  }

  .panel-head {
    flex-direction: column;
  }

  .project-select {
    width: 100%;
  }
}
</style>
