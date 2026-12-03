<script setup lang="ts">
import type {ContentAnalysisData} from "../../api/analytics";
import type {ProjectItem} from "../../api/projects";
import {
  CONTENT_TYPE_LABELS,
  PROJECT_STATUS_LABELS,
} from "../../views/contents/contents-rules";
import {LEVEL_LABELS} from "../../views/report/report-rules";

const props = defineProps<{
  data: ContentAnalysisData | null;
  loading: boolean;
  projects: ProjectItem[];
  selectedId: string;
  locked?: boolean;
}>();

const emit = defineEmits<{select: [id: string]}>();

const LEVEL_COLORS = ["#d9deea", "#f1c27d", "#9dc3f1", "#7dbb9b", "#8da2e8"];

function levelBarWidth(count: number): number {
  if (props.data === null) return 0;
  const max = Math.max(...props.data.level_distribution.map((item) => item.count), 1);
  return Math.max(2, Math.round((count / max) * 100));
}

function targetText(level: number | null): string {
  return level === null ? "未设目标" : `目标 L${level}`;
}
</script>

<template>
  <section class="content-panel">
    <header class="panel-head">
      <div>
        <h2>内容分析</h2>
        <p>最新评价的掌握分布与薄弱项</p>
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
    <p v-else-if="data === null" class="panel-state">选择项目查看内容分析。</p>

    <template v-else>
      <div class="summary-grid">
        <div class="summary-card">
          <span class="summary-label">内容总数</span>
          <span class="summary-value">{{ data.summary.content_count }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">已评价</span>
          <span class="summary-value">{{ data.summary.assessed_count }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">未评价</span>
          <span class="summary-value">{{ data.summary.unassessed_count }}</span>
        </div>
        <div class="summary-card summary-card--weak">
          <span class="summary-label">薄弱项</span>
          <span class="summary-value">{{ data.summary.weak_count }}</span>
        </div>
      </div>

      <div class="level-block">
        <h3>掌握等级分布</h3>
        <p v-if="data.summary.content_count === 0" class="muted">项目暂无关联内容，暂不绘制等级分布。</p>
        <div v-else class="level-list">
          <div v-for="item in data.level_distribution" :key="item.level" class="level-row">
            <span class="level-label">{{ LEVEL_LABELS[item.level] }}</span>
            <div class="level-track">
              <div
                class="level-fill"
                :style="{width: `${levelBarWidth(item.count)}%`, background: LEVEL_COLORS[item.level]}"
              />
            </div>
            <span class="level-count">{{ item.count }}</span>
          </div>
        </div>
      </div>

      <div class="weak-block">
        <h3>薄弱项（L0–L1）</h3>
        <p v-if="data.weak_items.length === 0" class="muted">暂无薄弱项。</p>
        <ul v-else class="weak-list">
          <li v-for="item in data.weak_items" :key="item.content_id" class="weak-item">
            <span class="weak-title">{{ item.title }}</span>
            <span class="weak-meta">
              {{ CONTENT_TYPE_LABELS[item.content_type] }} ·
              {{ item.recognized_level === null ? "未评价" : `L${item.recognized_level}` }}
              · {{ targetText(item.target_mastery_level) }}
            </span>
          </li>
        </ul>
      </div>

      <div class="items-block">
        <h3>全部内容</h3>
        <p v-if="data.items.length === 0" class="muted">项目暂无关联内容。</p>
        <ul v-else class="item-list">
          <li v-for="item in data.items" :key="item.content_id" class="item-row">
            <span class="item-title">{{ item.title }}</span>
            <span class="item-type">{{ CONTENT_TYPE_LABELS[item.content_type] }}</span>
            <span class="item-status">{{ PROJECT_STATUS_LABELS[item.current_status] }}</span>
            <span class="item-level">
              {{ item.recognized_level === null ? "未评价" : `L${item.recognized_level}` }}
            </span>
          </li>
        </ul>
      </div>
    </template>
  </section>
</template>

<style scoped>
.content-panel {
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

.summary-card--weak {
  background: #fff6f6;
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

.level-block,
.weak-block,
.items-block {
  margin-top: 18px;
}

h3 {
  margin: 0 0 9px;
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 650;
}

.level-list {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.level-row {
  display: grid;
  grid-template-columns: 100px 1fr 32px;
  align-items: center;
  gap: 8px;
}

.level-label {
  color: var(--ink-3);
  font-size: 11px;
}

.level-track {
  height: 8px;
  overflow: hidden;
  border-radius: 999px;
  background: var(--surface-muted);
}

.level-fill {
  height: 100%;
  border-radius: 999px;
  transition: width 0.25s var(--ease);
}

.level-count {
  color: var(--ink-2);
  font-size: 11.5px;
  text-align: right;
}

.muted {
  margin: 0;
  color: var(--ink-4);
  font-size: 12.5px;
}

.weak-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.weak-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 8px 12px;
  border: 1px solid var(--rose-line-soft);
  border-radius: var(--radius-md);
  background: #fffafa;
}

.weak-title {
  color: var(--ink-1);
  font-size: 12.5px;
  font-weight: 600;
}

.weak-meta {
  color: var(--ink-4);
  font-size: 11px;
  text-align: right;
}

.item-list {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.item-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 80px 70px 50px;
  gap: 8px;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  color: var(--ink-2);
  font-size: 11.5px;
}

.item-title {
  overflow: hidden;
  color: var(--ink-1);
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.item-type,
.item-status {
  color: var(--ink-3);
}

.item-level {
  text-align: right;
}

@media (max-width: 800px) {
  .summary-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .panel-head {
    flex-direction: column;
  }

  .project-select {
    width: 100%;
  }
}
</style>
