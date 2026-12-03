<script setup lang="ts">
import {computed, ref} from "vue";
import {RouterLink, useRoute} from "vue-router";
import type {ProjectItem} from "../../api/projects";
import PageHeader from "../ui/PageHeader.vue";
import ProjectFormDialog from "./ProjectFormDialog.vue";
import {
  daysUntil,
  IMPORTANCE_LABELS,
  PROJECT_STATUS_LABELS,
  PROJECT_TYPE_LABELS,
} from "../../views/projects/project-rules";

const props = defineProps<{
  project: ProjectItem;
  loading: boolean;
}>();

const emit = defineEmits<{updated: [project: ProjectItem]}>();

const route = useRoute();
const showEdit = ref(false);

const showSettings = computed(() => route.name !== "project-settings");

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

function handleSaved(updated: ProjectItem): void {
  showEdit.value = false;
  emit("updated", updated);
}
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
      {{ IMPORTANCE_LABELS[project.importance_level] }}
      <span aria-hidden="true">·</span>
      {{ deadlineText }}
    </p>

    <template #actions>
      <div class="header-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="showEdit = true">
          编辑项目
        </button>
        <RouterLink
          v-if="showSettings"
          class="pf-btn pf-btn--ghost settings-link"
          :to="`/projects/${project.id}/settings`"
        >
          项目设置
        </RouterLink>
      </div>
    </template>
  </PageHeader>

  <ProjectFormDialog
    :open="showEdit"
    :project="project"
    @close="showEdit = false"
    @saved="handleSaved"
  />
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

.header-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.settings-link {
  text-decoration: none;
}
</style>
