<script setup lang="ts">
import LrButton from "./LrButton.vue";

withDefaults(
  defineProps<{
    title?: string;
    message?: string;
    retryLabel?: string;
  }>(),
  {title: "加载失败", message: "请稍后重试。", retryLabel: "重试"},
);

const emit = defineEmits<{retry: []}>();
</script>

<template>
  <section class="lr-error" role="alert">
    <div class="lr-error__copy">
      <strong>{{ title }}</strong>
      <p>{{ message }}</p>
    </div>
    <slot name="actions">
      <LrButton size="sm" variant="secondary" @click="emit('retry')">{{ retryLabel }}</LrButton>
    </slot>
  </section>
</template>


<style scoped>
.lr-error {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 12px 14px;
  border: 1px solid var(--lr-danger-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-danger-soft);
}

.lr-error__copy strong {
  color: var(--lr-danger);
  font-size: var(--lr-text-base);
  font-weight: 500;
}

.lr-error__copy p {
  margin: 2px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}
</style>
