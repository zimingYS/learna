<script setup lang="ts">
import {computed} from "vue";
import {RouterLink, useRoute} from "vue-router";

const props = defineProps<{
  items: {label: string; to: string}[];
}>();

const route = useRoute();
const activePath = computed(() => route.path.replace(/\/+$/, ""));

function isActive(to: string): boolean {
  return activePath.value === to.replace(/\/+$/, "");
}
</script>

<template>
  <nav class="section-tabs" aria-label="项目功能分页">
    <RouterLink
      v-for="item in props.items"
      :key="item.to"
      class="section-tab"
      :class="{'section-tab--active': isActive(item.to)}"
      :to="item.to"
    >
      {{ item.label }}
    </RouterLink>
  </nav>
</template>

<style scoped>
.section-tabs {
  display: inline-flex;
  gap: 2px;

  padding: 3px;
  margin-bottom: 14px;

  border: 1px solid var(--line);
  border-radius: var(--radius-pill);

  background: var(--surface);
}

.section-tab {
  padding: 5px 14px;

  border-radius: var(--radius-pill);

  color: var(--ink-3);
  font-size: 12px;
  font-weight: 600;
  text-decoration: none;
}

.section-tab:hover {
  color: var(--brand-strong);
}

.section-tab--active {
  background: var(--brand-soft);
  color: var(--brand-strong);
}
</style>
