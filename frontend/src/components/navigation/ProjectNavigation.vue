<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {ProjectItem} from "../../api/projects";

const props = defineProps<{project: ProjectItem}>();

interface NavItem {
  label: string;
  segment: string;
  enabled: boolean;
}

const items = computed<NavItem[]>(() => [
  {label: "概览", segment: "", enabled: true},
  {label: "规划推进", segment: "planning", enabled: true},
  {label: "学习内容", segment: "contents", enabled: props.project.theory_enabled},
  {label: "学习执行", segment: "execution", enabled: true},
  {label: "掌握与复习", segment: "mastery", enabled: props.project.theory_enabled},
  {label: "练习与成果", segment: "practice", enabled: props.project.practice_enabled},
  {label: "项目分析", segment: "analytics", enabled: true},
  {label: "项目设置", segment: "settings", enabled: true},
]);

function path(segment: string): string {
  const base = `/projects/${props.project.id}`;
  return segment === "" ? base : `${base}/${segment}`;
}
</script>

<template>
  <nav class="project-nav" aria-label="项目内部导航">
    <RouterLink
      v-for="item in items"
      v-show="item.enabled"
      :key="item.segment"
      :to="path(item.segment)"
      class="project-nav-item"
      :class="{'project-nav-item--active': $route.path === path(item.segment)}"
    >
      {{ item.label }}
    </RouterLink>
  </nav>
</template>

<style scoped>
.project-nav {
  display: flex;
  overflow-x: auto;
  gap: 4px;

  padding: 5px;
  margin-bottom: 18px;

  border: 1px solid var(--line);
  border-radius: var(--radius-md);

  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.project-nav-item {
  flex-shrink: 0;

  padding: 8px 13px;

  border-radius: 9px;

  color: var(--ink-3);
  font-size: 12.5px;
  font-weight: 550;
  text-decoration: none;
  white-space: nowrap;
}

.project-nav-item:hover {
  background: var(--surface-muted);
  color: var(--ink-1);
}

.project-nav-item--active {
  background: var(--brand-soft);
  color: var(--brand-strong);
  font-weight: 650;
}
</style>
