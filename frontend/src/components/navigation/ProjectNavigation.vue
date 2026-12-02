<script setup lang="ts">
import {computed, nextTick, ref, watch} from "vue";
import {RouterLink, useRoute} from "vue-router";
import type {ProjectItem} from "../../api/projects";

const props = defineProps<{project: ProjectItem}>();
const route = useRoute();
const navRef = ref<HTMLElement | null>(null);

interface NavItem {
  label: string;
  segment: string;
  aliases?: string[];
  enabled: boolean;
}

const items = computed<NavItem[]>(() => [
  {label: "概览", segment: "", enabled: true},
  {label: "规划推进", segment: "planning", enabled: true},
  {label: "学习内容", segment: "contents", enabled: props.project.theory_enabled},
  {label: "学习执行", segment: "execution", enabled: true},
  {
    label: "掌握与复习",
    segment: "mastery",
    aliases: ["reviews"],
    enabled: props.project.theory_enabled,
  },
  {
    label: "练习与成果",
    segment: "practice",
    aliases: ["artifacts"],
    enabled: props.project.practice_enabled,
  },
  {label: "项目分析", segment: "analytics", enabled: true},
  {label: "项目设置", segment: "settings", enabled: true},
]);

function path(segment: string): string {
  const base = `/projects/${props.project.id}`;
  return segment === "" ? base : `${base}/${segment}`;
}

function isActive(item: NavItem): boolean {
  const currentPath = route.path.replace(/\/+$/, "") || "/";
  return [item.segment, ...(item.aliases ?? [])].some((segment) => currentPath === path(segment));
}

watch(
  () => route.fullPath,
  async () => {
    await nextTick();
    navRef.value
      ?.querySelector<HTMLElement>(".project-nav-item--active")
      ?.scrollIntoView({block: "nearest", inline: "center"});
  },
  {immediate: true, flush: "post"},
);
</script>

<template>
  <nav ref="navRef" class="project-nav" aria-label="项目内部导航">
    <RouterLink
      v-for="item in items"
      v-show="item.enabled"
      :key="item.segment"
      :to="path(item.segment)"
      class="project-nav-item"
      :class="{'project-nav-item--active': isActive(item)}"
      :aria-current="isActive(item) ? 'page' : undefined"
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
  margin-bottom: var(--space-6);
  scroll-padding-inline: 5px;

  border: 1px solid var(--line);
  border-radius: var(--radius-card);

  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.project-nav-item {
  display: inline-flex;
  flex-shrink: 0;
  align-items: center;

  padding: 8px 13px;

  border-radius: var(--radius-control);

  color: var(--ink-3);
  font-size: var(--text-caption);
  font-weight: var(--weight-medium);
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
  font-weight: var(--weight-semibold);
}

@media (max-width: 760px) {
  .project-nav-item {
    min-height: var(--control-height-touch);
  }
}
</style>
