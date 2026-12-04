<script setup lang="ts">
import LrBadge from "./LrBadge.vue";

export interface LrTabItem {
  value: string;
  label: string;
  badge?: string;
}

defineProps<{
  tabs: LrTabItem[];
  modelValue: string;
  ariaLabel?: string;
}>();

const emit = defineEmits<{update: [value: string]; "update:modelValue": [value: string]}>();

function select(value: string): void {
  emit("update", value);
  emit("update:modelValue", value);
}
</script>

<template>
  <nav class="lr-tabs" :aria-label="ariaLabel ?? '页面分区'">
    <button
      v-for="tab in tabs"
      :key="tab.value"
      :class="['lr-tab', {'lr-tab--active': tab.value === modelValue}]"
      type="button"
      :aria-current="tab.value === modelValue ? 'page' : undefined"
      @click="select(tab.value)"
    >
      <span>{{ tab.label }}</span>
      <LrBadge v-if="tab.badge" tone="neutral">{{ tab.badge }}</LrBadge>
    </button>
  </nav>
</template>


<style scoped>
.lr-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  padding: 4px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
}

.lr-tab {
  display: inline-flex;
  min-height: 34px;
  align-items: center;
  gap: 6px;
  padding: 0 12px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  font-weight: 400;
  cursor: pointer;
}

.lr-tab:hover {
  background: var(--lr-surface-muted);
  color: var(--lr-ink);
}

.lr-tab--active {
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-weight: 500;
}
</style>
