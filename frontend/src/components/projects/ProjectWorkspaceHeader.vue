<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {ProjectItem} from "../../api/projects";
import {
  daysUntil,
  PROJECT_STATUS_LABELS,
  PROJECT_TYPE_LABELS,
} from "../../views/projects/project-rules";

const props = defineProps<{
  project: ProjectItem;
  loading: boolean;
}>();

const deadlineText = computed(() => {
  if (props.project.deadline_at === null) {
    return "无截止日期";
  }
  const days = daysUntil(props.project.deadline_at);
  if (days === null) {
    return "截止日期";
  }
  if (days < 0) {
    return `逾期 ${Math.abs(days)} 天`;
  }
  return days === 0 ? "今天截止" : `距截止 ${days} 天`;
});

const moduleText = computed(() => {
  const theory = props.project.theory_enabled ? "理论开启" : "理论关闭";
  const practice = props.project.practice_enabled ? "实践开启" : "实践关闭";
  return `${theory} · ${practice}`;
});
</script>

<template>
  <header class="project-workspace-header">
    <div class="breadcrumb">
      <RouterLink class="breadcrumb-link" to="/projects">我的项目</RouterLink>
      <span aria-hidden="true">/</span>
      <span class="breadcrumb-current">{{ project.name }}</span>
    </div>

    <div class="header-main">
      <div class="title-block">
        <h1>{{ project.name }}</h1>
        <p v-if="project.description" class="description">{{ project.description }}</p>
        <p class="meta">
          {{ PROJECT_TYPE_LABELS[project.project_type] }}
          <span aria-hidden="true">·</span>
          {{ PROJECT_STATUS_LABELS[project.status] }}
          <span aria-hidden="true">·</span>
          {{ deadlineText }}
          <span aria-hidden="true">·</span>
          {{ moduleText }}
        </p>
      </div>

      <RouterLink class="settings-link" :to="`/projects/${project.id}/settings`">
        项目设置
      </RouterLink>
    </div>
  </header>
</template>

<style scoped>
.project-workspace-header {
  display: grid;
  gap: 12px;
  margin-bottom: 16px;
}

.breadcrumb {
  display: flex;
  align-items: center;
  gap: 7px;
  color: var(--ink-4);
  font-size: 12px;
}

.breadcrumb-link {
  color: var(--ink-3);
  text-decoration: none;
}

.breadcrumb-link:hover {
  color: var(--brand);
}

.breadcrumb-current {
  color: var(--ink-2);
}

.header-main {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.title-block {
  min-width: 0;
}

.title-block h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 27px;
  font-weight: 740;
  letter-spacing: -0.6px;
  overflow-wrap: anywhere;
}

.description {
  margin: 7px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.6;
}

.meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 5px;
  margin: 8px 0 0;
  color: var(--ink-4);
  font-size: 12px;
}

.settings-link {
  flex-shrink: 0;
  padding: 8px 14px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  background: var(--surface);
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 600;
  text-decoration: none;
}

.settings-link:hover {
  border-color: var(--brand);
  color: var(--brand-strong);
}

@media (max-width: 640px) {
  .header-main {
    flex-direction: column;
  }

  .title-block h1 {
    font-size: 22px;
  }
}
</style>
