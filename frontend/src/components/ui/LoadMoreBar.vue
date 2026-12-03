<script setup lang="ts">
withDefaults(
  defineProps<{
    loaded: number;
    total: number;
    loading?: boolean;
    label?: string;
  }>(),
  {loading: false, label: "加载更多"},
);

const emit = defineEmits<{load: []}>();
</script>

<template>
  <footer v-if="total > loaded" class="load-more-bar">
    <span>已显示 {{ loaded }} / {{ total }}</span>
    <button
      class="pf-btn pf-btn--ghost"
      type="button"
      :disabled="loading"
      @click="emit('load')"
    >
      {{ loading ? "加载中…" : label }}
    </button>
  </footer>
</template>

<style scoped>
.load-more-bar {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 12px;

  padding: 14px 0 2px;

  color: var(--ink-4);
  font-size: var(--text-caption);
}

.load-more-bar .pf-btn {
  min-height: var(--control-height-compact);
  padding: 0 14px;
  font-size: var(--text-caption);
}
</style>
