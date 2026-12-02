<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {ProjectItem} from "../../api/projects";
import PageHeader from "../ui/PageHeader.vue";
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
  <PageHeader :title="project.name" :description="project.description ?? undefined">
    <template #breadcrumb>
      <div class="breadcrumb">
        <RouterLink class="breadcrumb-link" to="/projects">我的项目</RouterLink>
        <span aria-hidden="true">/</span>
        <span class="breadcrumb-current">{{ project.name }}</span>
      </div>
    </template>

    <p class="meta">
      {{ PROJECT_TYPE_LABELS[project.project_type] }}
      <span aria-hidden="true">·</span>
      {{ PROJECT_STATUS_LABELS[project.status] }}
      <span aria-hidden="true">·</span>
      {{ deadlineText }}
      <span aria-hidden="true">·</span>
      {{ moduleText }}
    </p>

    <template #actions>
      <RouterLink
        class="pf-btn pf-btn--ghost settings-link"
        :to="`/projects/${project.id}/settings`"
      >
        项目设置
      </RouterLink>
    </template>
  </PageHeader>
</template>

<style scoped>
.breadcrumb {
  display: flex;
  align-items: center;
  gap: 7px;
  color: var(--ink-3);
  font-size: var(--text-micro);
}

.breadcrumb-link {
  color: var(--ink-3);
  text-decoration: none;
}

.breadcrumb-link:hover {
  color: var(--brand-strong);
}

.breadcrumb-current {
  color: var(--ink-2);
  overflow-wrap: anywhere;
}

.meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 5px;
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: var(--text-micro);
}

.settings-link {
  text-decoration: none;
}
</style>
