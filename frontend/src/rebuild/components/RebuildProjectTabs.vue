<script setup lang="ts">
import {RouterLink, useRoute} from "vue-router";

defineProps<{projectId: string}>();

const route = useRoute();

function isActive(path: string): boolean {
  if (path.endsWith(route.params.projectId as string)) return route.path === path;
  return route.path.startsWith(path);
}

const tabs = [
  {suffix: "", label: "概览"},
  {suffix: "/goals", label: "规划"},
  {suffix: "/content", label: "学习内容"},
  {suffix: "/execute", label: "学习执行"},
  {suffix: "/mastery", label: "掌握与复习"},
  {suffix: "/practice", label: "练习与成果"},
  {suffix: "/analysis", label: "项目分析"},
  {suffix: "/settings", label: "项目设置"},
];
</script>

<template>
  <nav class="project-tabs" aria-label="项目分区">
    <RouterLink
      v-for="tab in tabs"
      :key="tab.suffix"
      :to="`/projects/${projectId}${tab.suffix}`"
      :class="{'is-active': isActive(`/projects/${projectId}${tab.suffix}`)}"
    >
      {{ tab.label }}
    </RouterLink>
  </nav>
</template>

<style scoped>
.project-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 3px;
  padding: 5px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
}
.project-tabs a {
  padding: 8px 12px;
  border-radius: 999px;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  text-decoration: none;
  transition: background-color var(--lr-transition), color var(--lr-transition);
}
.project-tabs a:hover { background: var(--lr-surface-muted); color: var(--lr-ink); }
.project-tabs a.is-active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 700; }
</style>
