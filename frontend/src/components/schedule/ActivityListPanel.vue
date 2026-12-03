<script setup lang="ts">
import type {ScheduledActivity, ScheduleActivityStatus} from "../../api/schedule";
import StatusPill from "../ui/StatusPill.vue";
import {
  ACTIVITY_TYPE_LABELS,
  STATUS_LABELS,
  STATUS_TONES,
  formatMinutes,
  formatTimeRange,
  statusActions,
} from "../../views/schedule/schedule-rules";

const props = defineProps<{
  items: ScheduledActivity[];
  loading: boolean;
  showProject?: boolean;
  showStart?: boolean;
  projectNames?: Record<string, string>;
}>();

const emit = defineEmits<{
  create: [];
  start: [item: ScheduledActivity];
  edit: [item: ScheduledActivity];
  status: [id: string, status: ScheduleActivityStatus];
  delete: [id: string];
}>();

defineSlots<{
  "row-extra"?: (props: {item: ScheduledActivity}) => unknown;
}>();

function statusTone(status: ScheduleActivityStatus): "neutral" | "primary" | "success" | "warning" | "danger" {
  return STATUS_TONES[status];
}

function projectLabel(item: ScheduledActivity): string {
  if (item.project_id === null) {
    return "未归属项目";
  }
  return props.projectNames?.[item.project_id] ?? "未知项目";
}
</script>

<template>
  <section class="activity-panel">
    <header class="panel-head">
      <div>
        <h2>计划活动</h2>
        <p>计划与实际学习分开保存；完成计划不会自动生成学习记录。</p>
      </div>
      <button class="pf-btn pf-btn--primary" type="button" @click="emit('create')">添加计划</button>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <p v-else-if="items.length === 0" class="panel-state">当天还没有计划活动。</p>

    <ul v-else class="activity-list">
      <li v-for="item in items" :key="item.id" class="activity-row">
        <div class="activity-line">
          <div class="activity-main">
            <div class="activity-top">
              <span class="activity-title">{{ item.title ?? ACTIVITY_TYPE_LABELS[item.activity_type] }}</span>
              <StatusPill :label="STATUS_LABELS[item.status]" :tone="statusTone(item.status)"/>
            </div>
            <div class="activity-meta">
              <span>{{ ACTIVITY_TYPE_LABELS[item.activity_type] }}</span>
              <span v-if="showProject">{{ projectLabel(item) }}</span>
              <span>{{ formatTimeRange(item.starts_at, item.ends_at) }}</span>
              <span>{{ formatMinutes(item.planned_minutes) }}</span>
            </div>
          </div>

        <div class="activity-actions">
          <button
            v-if="props.showStart"
            class="pf-btn pf-btn--ghost"
            type="button"
            @click="emit('start', item)"
          >
            开始学习
          </button>
          <button
            v-if="item.status === 'scheduled' || item.status === 'proposed'"
              class="pf-btn pf-btn--ghost"
              type="button"
              @click="emit('edit', item)"
            >
              编辑
            </button>
            <button
              v-for="action in statusActions(item.status)"
              :key="action.value"
              class="pf-btn pf-btn--ghost"
              type="button"
              @click="emit('status', item.id, action.value)"
            >
              {{ action.label }}
            </button>
            <button
              v-if="item.status === 'scheduled' || item.status === 'proposed'"
              class="pf-btn pf-btn--danger"
              type="button"
              @click="emit('delete', item.id)"
            >
              删除
            </button>
          </div>
        </div>

        <slot name="row-extra" :item="item"/>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.activity-panel {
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

.panel-state {
  margin: 0;
  padding: 24px 0 4px;
  color: var(--ink-3);
  font-size: 12.5px;
  text-align: center;
}

.activity-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 16px 0 0;
  padding: 0;
  list-style: none;
}

.activity-row {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 11px 13px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.activity-line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px 16px;
}

.activity-main {
  min-width: 0;
  flex: 1 1 240px;
}

.activity-top {
  display: flex;
  align-items: center;
  gap: 10px;
}

.activity-title {
  overflow: hidden;
  color: var(--ink-1);
  font-size: 13px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.activity-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-top: 5px;
  color: var(--ink-4);
  font-size: 11.5px;
}

.activity-actions {
  display: flex;
  flex: 1 1 auto;
  flex-shrink: 0;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 6px;
}

@media (max-width: 800px) {
  .activity-line {
    flex-direction: column;
    align-items: flex-start;
  }

  .activity-main,
  .activity-actions {
    flex: 0 0 auto;
    width: 100%;
  }

  .activity-actions {
    justify-content: flex-start;
  }
}
</style>
