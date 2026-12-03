<script setup lang="ts">
import {computed} from "vue";
import type {ReviewLoadData, ReviewLoadItem} from "../../api/analytics";
import {
  barPercent,
  formatShortDate,
} from "../../views/report/report-rules";

const props = defineProps<{
  data: ReviewLoadData | null;
  loading: boolean;
}>();

const maxDueCount = computed(() => {
  if (props.data === null) return 0;
  return props.data.daily_series.reduce(
    (current, point) => Math.max(current, point.due_count),
    0,
  );
});

function barHeight(count: number): number {
  if (props.data === null) return 0;
  return barPercent(count, maxDueCount.value);
}

function dueText(item: ReviewLoadItem): string {
  if (item.days_until < 0) {
    return `逾期 ${Math.abs(item.days_until)} 天`;
  }
  if (item.days_until === 0) {
    return "今天";
  }
  return `${item.days_until} 天后`;
}

function formatDueAt(value: string): string {
  return new Date(value).toLocaleString("zh-CN", {hour12: false});
}
</script>

<template>
  <section class="review-panel">
    <header class="panel-head">
      <div>
        <h2>复习负荷</h2>
        <p>今天起 7 天 · {{ data?.timezone ?? "Asia/Shanghai" }} · 只读队列，不写复习状态</p>
      </div>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <template v-else-if="data">
      <div class="summary-grid">
        <div class="summary-card summary-card--overdue">
          <span class="summary-label">逾期</span>
          <span class="summary-value">{{ data.summary.overdue }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">今日到期</span>
          <span class="summary-value">{{ data.summary.due_today }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">未来 7 天</span>
          <span class="summary-value">{{ data.summary.next_7_days }}</span>
        </div>
        <div class="summary-card">
          <span class="summary-label">待复习总数</span>
          <span class="summary-value">{{ data.summary.active_total }}</span>
        </div>
      </div>

      <div class="trend-block">
        <h3>每日到期</h3>
        <p v-if="maxDueCount === 0" class="muted">未来 7 天暂无到期复习，暂不绘制趋势图。</p>
        <div v-else class="bars">
          <div v-for="point in data.daily_series" :key="point.date" class="bar-column">
            <div class="bar-track">
              <div
                class="bar-fill"
                :style="{height: `${barHeight(point.due_count)}%`}"
                :title="`${point.date}：${point.due_count} 项到期`"
              />
            </div>
            <span class="bar-label">{{ formatShortDate(point.date) }}</span>
          </div>
        </div>
      </div>

      <div class="items-block">
        <h3>近期待复习（Top 20）</h3>
        <p v-if="data.items.length === 0" class="muted">暂无待复习项。</p>
        <ul v-else class="item-list">
          <li v-for="item in data.items" :key="item.review_item_id" class="item-row">
            <div class="item-main">
              <span class="item-title">{{ item.content_title }}</span>
              <span class="item-meta">
                {{ item.project_name ?? "个人内容" }} · {{ formatDueAt(item.next_review_at) }}
              </span>
            </div>
            <span class="item-due" :class="{'item-due--overdue': item.overdue}">
              {{ dueText(item) }}
            </span>
          </li>
        </ul>
      </div>
    </template>
  </section>
</template>

<style scoped>
.review-panel {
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

.summary-card--overdue {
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

.trend-block,
.items-block {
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
  gap: 6px;
  height: 110px;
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
  border-radius: 4px 4px 0 0;
  background: linear-gradient(180deg, #e58b8b 0%, #f0b45d 100%);
}

.bar-label {
  color: var(--ink-4);
  font-size: 10px;
  white-space: nowrap;
}

.muted {
  margin: 0;
  color: var(--ink-4);
  font-size: 12.5px;
}

.item-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.item-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 9px 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.item-main {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.item-title {
  overflow: hidden;
  color: var(--ink-1);
  font-size: 12.5px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.item-meta {
  color: var(--ink-4);
  font-size: 11px;
}

.item-due {
  flex-shrink: 0;
  color: var(--ink-3);
  font-size: 11.5px;
}

.item-due--overdue {
  color: var(--rose-ink);
  font-weight: 600;
}

@media (max-width: 800px) {
  .summary-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
