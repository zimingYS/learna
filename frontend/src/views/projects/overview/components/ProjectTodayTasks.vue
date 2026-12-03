<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {ScheduledActivity} from "../../../../api/schedule";
import {
  ACTIVITY_TYPE_LABELS,
  STATUS_LABELS,
  formatMinutes,
  formatTimeRange,
} from "../../../schedule/schedule-rules";

const props = defineProps<{
  projectId: string;
  activities: ScheduledActivity[];
  unscheduledCount: number;
  loading: boolean;
}>();

const items = computed(() =>
  props.activities
    .filter((item) => item.status !== "cancelled")
    .slice(0, 5),
);
</script>

<template>
  <section class="today-card" aria-labelledby="today-tasks-title">
    <div class="section-head">
      <h2 id="today-tasks-title">今日任务</h2>
      <div class="section-actions">
        <RouterLink :to="`/projects/${projectId}/execution?create=1`">添加到今日计划</RouterLink>
        <RouterLink :to="`/projects/${projectId}/planning`">
          查看未安排{{ unscheduledCount > 0 ? `（${unscheduledCount}）` : "" }}
        </RouterLink>
        <RouterLink :to="`/projects/${projectId}/execution`">查看执行 →</RouterLink>
      </div>
    </div>

    <p v-if="loading" class="state">正在读取今日计划…</p>

    <ul v-else-if="items.length > 0" class="task-list">
      <li v-for="item in items" :key="item.id">
        <div class="task-main">
          <span class="task-title">{{ item.title ?? ACTIVITY_TYPE_LABELS[item.activity_type] }}</span>
          <span class="task-meta">
            {{ formatTimeRange(item.starts_at, item.ends_at) }}
            <span aria-hidden="true">·</span>
            {{ formatMinutes(item.planned_minutes) }}
          </span>
        </div>
        <span class="task-status">{{ STATUS_LABELS[item.status] }}</span>
      </li>
    </ul>

    <div v-else class="empty">
      <p>今天还没有计划任务。</p>
      <RouterLink class="pf-btn pf-btn--ghost" :to="`/projects/${projectId}/execution`">
        去安排
      </RouterLink>
    </div>
  </section>
</template>

<style scoped>
.today-card {
  padding: 18px 20px;

  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
}

.section-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 680;
}

.section-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}

.section-head a {
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 600;
  text-decoration: none;
}

.section-head a:hover {
  text-decoration: underline;
}

.task-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 12px 0 0;
  padding: 0;
  list-style: none;
}

.task-list li {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  padding: 9px 0;
  border-bottom: 1px solid var(--line);
}

.task-list li:last-child {
  border-bottom: 0;
}

.task-main {
  min-width: 0;
}

.task-title {
  display: block;
  overflow: hidden;
  color: var(--ink-1);
  font-size: 13px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.task-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
  margin-top: 3px;
  color: var(--ink-4);
  font-size: 11px;
}

.task-status {
  flex-shrink: 0;
  padding: 2px 8px;
  border-radius: var(--radius-pill);
  background: var(--surface-sunken);
  color: var(--ink-2);
  font-size: 10.5px;
  font-weight: 600;
}

.state,
.empty p {
  margin: 10px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.empty {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 9px;
}

.empty .pf-btn {
  text-decoration: none;
}
</style>
