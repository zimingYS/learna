<script setup lang="ts">
import {RouterLink} from "vue-router";

defineProps<{projectId: string}>();
</script>

<template>
  <nav class="project-tabs" aria-label="项目分区">
    <RouterLink :to="`/projects/${projectId}`">概览</RouterLink>
    <RouterLink :to="`/projects/${projectId}/goals`">目标与阶段</RouterLink>
    <RouterLink :to="`/projects/${projectId}/tasks`">任务</RouterLink>
    <RouterLink :to="`/projects/${projectId}/sessions`">学习记录</RouterLink>
    <RouterLink :to="`/projects/${projectId}/mastery`">掌握度</RouterLink>
    <RouterLink :to="`/projects/${projectId}/reviews`">复习</RouterLink>
    <RouterLink :to="`/projects/${projectId}/ai-drafts`">AI 建议</RouterLink>
  </nav>
</template>

<style scoped>
.project-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
  padding: 4px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
}

.project-tabs a {
  padding: 7px 11px;
  border-radius: 6px;
  color: var(--lr-ink-secondary);
  font-size: 12.5px;
  text-decoration: none;
}

.project-tabs a:hover {
  background: var(--lr-surface-muted);
}

.project-tabs a.router-link-active {
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-weight: 500;
}
</style>
