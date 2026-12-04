<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {TaskItem, TaskStatus} from "../../api/planning";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import {PRIORITY_LABELS, TASK_STATUS_LABELS, dueLabel} from "../../views/planning/planning-rules";
import LrBadge from "./LrBadge.vue";

const props = withDefaults(
  defineProps<{
    task: TaskItem;
    stageName?: string;
    scheduledText?: string;
    variant?: "list" | "kanban";
  }>(),
  {stageName: "", variant: "list"},
);

const emit = defineEmits<{
  toggle: [task: TaskItem];
  edit: [task: TaskItem];
  delete: [task: TaskItem];
  schedule: [task: TaskItem];
  dragstart: [taskId: string];
  changeStatus: [task: TaskItem, status: TaskStatus];
}>();

const due = computed(() => dueLabel(props.task.due_at));
const tone = computed(() => {
  if (props.task.status === "completed") return "success";
  if (props.task.status === "in_progress") return "info";
  if (props.task.status === "blocked") return "warning";
  return "neutral";
});
</script>

<template>
  <article
    :class="['task-card', `task-card--${variant}`, {'task-card--done': task.status === 'completed'}]"
    :draggable="variant === 'kanban'"
    @dragstart="emit('dragstart', task.id)"
  >
    <button
      class="task-check"
      type="button"
      :aria-label="task.status === 'completed' ? '标记为待开始' : '标记为完成'"
      @click="emit('toggle', task)"
    >
      <svg v-if="task.status === 'completed'" aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" viewBox="0 0 24 24">
        <path d="m5 12 4 4L19 6"/>
      </svg>
    </button>

    <div class="task-main">
      <div class="task-title-row">
        <RouterLink class="task-title-link" :to="`/projects/${task.project_id}/tasks/${task.id}`">{{ task.title }}</RouterLink>
        <LrBadge v-if="task.status === 'completed'" tone="success">已完成</LrBadge>
        <LrBadge v-else :tone="tone">{{ TASK_STATUS_LABELS[task.status] }}</LrBadge>
      </div>
      <p class="task-meta">
        <span v-if="stageName">{{ stageName }}</span>
        <span v-if="stageName" aria-hidden="true">·</span>
        <span>{{ PRIORITY_LABELS[task.priority] ?? `P${task.priority}` }}</span>
        <span aria-hidden="true">·</span>
        <span>{{ task.estimated_minutes ? `预计 ${formatMinutes(task.estimated_minutes)}` : "未估时" }}</span>
        <template v-if="scheduledText"><span aria-hidden="true">·</span><span>{{ scheduledText }}</span></template>
        <template v-if="due && task.status !== 'completed'">
          <span aria-hidden="true">·</span>
          <span :class="{'task-overdue': due.overdue}">{{ due.text }}</span>
        </template>
      </p>
    </div>

    <div class="task-actions">
      <RouterLink class="lr-link" :to="`/projects/${task.project_id}/execute?task_id=${task.id}`">去学习</RouterLink>
      <details class="task-more">
        <summary aria-label="更多操作">⋯</summary>
        <div class="task-more__menu">
          <button type="button" @click="emit('schedule', task)">安排今日</button>
          <button type="button" @click="emit('changeStatus', task, 'in_progress')">进行中</button>
          <button type="button" @click="emit('changeStatus', task, 'blocked')">阻塞</button>
          <button type="button" @click="emit('changeStatus', task, 'todo')">待开始</button>
          <button type="button" @click="emit('changeStatus', task, 'cancelled')">取消</button>
          <button type="button" @click="emit('edit', task)">编辑</button>
          <button type="button" class="task-more__danger" @click="emit('delete', task)">删除</button>
        </div>
      </details>
    </div>
  </article>
</template>

<style scoped>
.task-card {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 12px 14px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
}

.task-card--kanban {
  display: block;
  padding: 12px;
  cursor: grab;
}

.task-card--kanban:active {
  cursor: grabbing;
}

.task-check {
  display: flex;
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  margin-top: 1px;
  border: 1.5px solid var(--lr-border);
  border-radius: 50%;
  background: var(--lr-surface);
  color: var(--lr-on-accent);
  cursor: pointer;
}

.task-check svg {
  width: 13px;
  height: 13px;
}

.task-card--done .task-check {
  border-color: var(--lr-success);
  background: var(--lr-success);
}

.task-card--done .task-title-link {
  color: var(--lr-ink-tertiary);
  text-decoration: line-through;
}

.task-main {
  min-width: 0;
  flex: 1;
}

.task-title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 7px;
}

.task-title-link {
  overflow: hidden;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 500;
  text-decoration: none;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.task-title-link:hover {
  color: var(--lr-brand-strong);
}

.task-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
  margin: 4px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.task-overdue {
  color: var(--lr-danger);
}

.task-actions {
  display: flex;
  flex-shrink: 0;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
}

.task-card--kanban .task-actions {
  justify-content: flex-start;
  margin-top: 9px;
}

.task-more {
  position: relative;
}

.task-more summary {
  display: flex;
  width: 26px;
  height: 26px;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--lr-border-soft);
  border-radius: 5px;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-base);
  line-height: 1;
  list-style: none;
  cursor: pointer;
}

.task-more summary::-webkit-details-marker {
  display: none;
}

.task-more[open] summary {
  border-color: var(--lr-brand);
  color: var(--lr-brand-strong);
}

.task-more__menu {
  position: absolute;
  z-index: 20;
  top: calc(100% + 4px);
  right: 0;
  display: flex;
  min-width: 104px;
  flex-direction: column;
  gap: 1px;
  padding: 4px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  box-shadow: var(--lr-shadow-md);
}

.task-more__menu button {
  padding: 6px 8px;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
  text-align: left;
  cursor: pointer;
}

.task-more__menu button:hover {
  background: var(--lr-surface-muted);
  color: var(--lr-ink);
}

.task-more__danger {
  color: var(--lr-danger) !important;
}

@media (max-width: 760px) {
  .task-card {
    flex-wrap: wrap;
  }

  .task-actions {
    width: 100%;
    justify-content: flex-start;
    padding-left: 30px;
  }
}
</style>
