<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {ProjectItem} from "../../api/projects";
import {
  isProjectOverdue,
  PROJECT_NEXT_STEP_HINTS,
  PROJECT_TYPE_LABELS,
  projectDeadlineText,
} from "../../views/projects/project-rules";
import ProjectStatusBadge from "./ProjectStatusBadge.vue";

const props = defineProps<{
  project: ProjectItem;
  contextState?: "loading" | "ready" | "error";
  taskTotal?: number;
  taskDone?: number;
  nextTaskTitle?: string;
  nextTaskMinutes?: number | null;
}>();

const typeLabel = computed(() => PROJECT_TYPE_LABELS[props.project.project_type]);
const nextStepHint = computed(() => PROJECT_NEXT_STEP_HINTS[props.project.project_type]);
const deadlineText = computed(() => projectDeadlineText(props.project));
const overdue = computed(() => isProjectOverdue(props.project));
</script>

<template>
  <article :class="{'project-row--archived': project.status === 'archived'}" class="project-row">
    <div class="row-identity">
      <div class="row-title">
        <h3>{{ project.name }}</h3>
        <ProjectStatusBadge :status="project.status"/>
      </div>
      <p class="row-type">{{ typeLabel }}</p>
      <p v-if="project.description" class="row-desc">{{ project.description }}</p>
    </div>

    <div class="row-progress">
      <span class="row-label">任务推进</span>
      <strong v-if="contextState === 'loading'">统计中…</strong>
      <strong v-else-if="contextState === 'error'">统计暂不可用</strong>
      <strong v-else-if="(taskTotal ?? 0) > 0">{{ taskDone ?? 0 }} / {{ taskTotal }}</strong>
      <strong v-else>尚未建立任务</strong>
    </div>

    <div class="row-next">
      <span class="row-label">下一步</span>
      <span v-if="contextState === 'loading'" class="row-next-title">正在加载…</span>
      <span v-else-if="contextState === 'error'" class="row-next-title">任务统计暂不可用</span>
      <span v-else class="row-next-title">{{ nextTaskTitle || nextStepHint }}</span>
      <span v-if="contextState === 'ready' && nextTaskMinutes" class="row-minutes">
        预计 {{ nextTaskMinutes }} 分钟
      </span>
    </div>

    <div class="row-meta">
      <span class="importance">I{{ project.importance_level }}</span>
      <span :class="{'is-overdue': overdue}">{{ deadlineText }}</span>
    </div>

    <RouterLink class="row-enter" :to="`/projects/${project.id}`">进入 →</RouterLink>
  </article>
</template>

<style scoped>
.project-row {
  display: grid;
  align-items: center;
  gap: 10px 12px;
  grid-template-columns: minmax(220px, 1.5fr) 110px minmax(180px, 1.3fr) 140px auto;

  padding: 10px 14px;

  border-bottom: 1px solid var(--line);

  background: var(--surface);
}

.project-row:last-child {
  border-bottom: 0;
}

.project-row:hover {
  background: var(--surface-muted);
}

.project-row--archived {
  background: var(--surface-muted);
}

.row-identity {
  min-width: 0;
}

.row-title {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.row-title h3 {
  margin: 0;
  overflow: hidden;
  color: var(--ink-1);
  font-size: 14px;
  font-weight: 650;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.row-type {
  margin: 3px 0 0;
  color: var(--ink-4);
  font-size: 11px;
}

.row-desc {
  overflow: hidden;
  margin: 2px 0 0;
  color: var(--ink-3);
  font-size: 11.5px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.row-progress,
.row-next {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 3px;
}

.row-label {
  color: var(--ink-4);
  font-size: 10.5px;
}

.row-progress strong {
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 650;
}

.row-next-title {
  overflow: hidden;
  color: var(--ink-2);
  font-size: 12px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.row-minutes {
  color: var(--ink-4);
  font-size: 10.5px;
}

.row-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 9px;
  color: var(--ink-3);
  font-size: 11px;
}

.importance {
  padding: 1px 6px;
  border-radius: 5px;
  background: var(--violet-soft);
  color: #6d4bd8;
  font-weight: 700;
}

.is-overdue {
  color: var(--rose-ink);
}

.row-enter {
  color: var(--brand-strong);
  font-size: 12px;
  font-weight: 650;
  text-decoration: none;
  white-space: nowrap;
}

.row-enter:hover {
  text-decoration: underline;
}

@media (max-width: 980px) {
  .project-row {
    grid-template-columns: minmax(200px, 1.4fr) 110px minmax(160px, 1.2fr) auto;
  }

  .row-meta {
    display: none;
  }
}

@media (max-width: 760px) {
  .project-row {
    grid-template-columns: 1fr auto;
    gap: 9px 12px;
  }

  .row-progress,
  .row-next {
    grid-column: 1 / -1;
    flex-direction: row;
    align-items: baseline;
    gap: 7px;
  }
}
</style>
