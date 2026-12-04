<script setup lang="ts">
import {RouterLink} from "vue-router";
import type {ProjectItem} from "../../api/projects";
import {formatDateTime} from "../../lib/datetime";
import {PROJECT_STATUS_LABELS, PROJECT_TYPE_LABELS} from "../../views/projects/project-rules";
import LrPageHeader from "./LrPageHeader.vue";
import RebuildProjectTabs from "./RebuildProjectTabs.vue";

defineProps<{
  project: ProjectItem;
  section: string;
  description?: string;
  currentStage?: string;
  hideSettingsLink?: boolean;
}>();
</script>

<template>
  <div class="project-header">
    <LrPageHeader
      :eyebrow="`${section} · ${PROJECT_TYPE_LABELS[project.project_type]} / ${PROJECT_STATUS_LABELS[project.status]}`"
      :title="project.name"
      :description="description || project.description || '这个项目还没有最终成果描述。'"
    >
      <template #actions>
        <slot name="actions"/>
        <RouterLink class="project-header-action" :to="`/assistant?project_id=${project.id}`">AI 助手</RouterLink>
        <RouterLink v-if="!hideSettingsLink" class="project-header-action" :to="`/projects/${project.id}/settings`">项目设置</RouterLink>
      </template>
    </LrPageHeader>

    <div class="project-meta">
      <span>类型：{{ PROJECT_TYPE_LABELS[project.project_type] }}</span>
      <span>状态：{{ PROJECT_STATUS_LABELS[project.status] }}</span>
      <span>优先级：I{{ project.importance_level }}</span>
      <span v-if="currentStage">当前阶段：{{ currentStage }}</span>
      <span>目标日期：{{ project.deadline_at ? formatDateTime(project.deadline_at).slice(0, 10) : "未设置" }}</span>
    </div>

    <RebuildProjectTabs :project-id="project.id"/>
  </div>
</template>

<style scoped>
.project-header { display: flex; flex-direction: column; gap: 14px; }
.project-meta { display: flex; flex-wrap: wrap; gap: 8px; }
.project-meta span { padding: 4px 10px; border-radius: 999px; background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.project-header-action { display: inline-flex; min-height: 34px; align-items: center; padding: 0 12px; border: 1px solid var(--lr-border); border-radius: 999px; background: var(--lr-surface); color: var(--lr-ink); font-size: var(--lr-text-sm); text-decoration: none; }
.project-header-action:hover { border-color: var(--lr-brand); background: var(--lr-brand-soft); color: var(--lr-brand-strong); }
</style>
