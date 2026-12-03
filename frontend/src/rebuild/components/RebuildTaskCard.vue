<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {TaskItem, TaskStatus} from "../../api/planning";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import {PRIORITY_LABELS, TASK_STATUS_LABELS, dueLabel} from "../../views/planning/planning-rules";
import LrBadge from "./LrBadge.vue";
import LrButton from "./LrButton.vue";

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
        <strong>{{ task.title }}</strong>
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
      <select
        :value="task.status"
        class="task-status-select"
        aria-label="任务状态"
        @change="emit('changeStatus', task, ($event.target as HTMLSelectElement).value as TaskStatus)"
      >
        <option value="todo">待开始</option>
        <option value="in_progress">进行中</option>
        <option value="blocked">阻塞</option>
        <option value="completed">已完成</option>
        <option value="cancelled">已取消</option>
      </select>
      <RouterLink class="lr-link" :to="`/projects/${task.project_id}/execute?task_id=${task.id}`">去学习</RouterLink>
      <LrButton size="sm" variant="ghost" @click="emit('edit', task)">编辑</LrButton>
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
  color: #fff;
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

.task-card--done .task-title-row strong {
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

.task-title-row strong {
  overflow: hidden;
  color: var(--lr-ink);
  font-size: 13px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.task-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
  margin: 4px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: 10.5px;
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

.task-status-select {
  max-width: 92px;
  min-height: 28px;
  padding: 0 5px;
  border: 1px solid var(--lr-border-soft);
  border-radius: 5px;
  background: var(--lr-surface);
  color: var(--lr-ink-secondary);
  font: inherit;
  font-size: 10.5px;
}

.task-card--kanban .task-actions {
  justify-content: flex-start;
  margin-top: 9px;
}

.task-card--kanban .task-status-select {
  display: none;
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
