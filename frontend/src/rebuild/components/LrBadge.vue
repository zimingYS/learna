<script setup lang="ts">
withDefaults(
  defineProps<{
    tone?: "neutral" | "success" | "info" | "warning" | "danger";
    dot?: boolean;
  }>(),
  {tone: "neutral", dot: false},
);
</script>

<template>
  <span :class="['lr-badge', `lr-badge--${tone}`]">
    <span v-if="dot" class="lr-badge__dot" aria-hidden="true"/>
    <slot/>
  </span>
</template>

<style scoped>
.lr-badge {
  display: inline-flex;
  align-items: center;
  gap: 5px;

  padding: 2px 8px;
  border-radius: var(--lr-radius-pill);

  font-size: var(--lr-text-xs);
  font-weight: 500;
  line-height: 1.6;
}

.lr-badge--neutral {
  background: var(--lr-surface-muted);
  color: var(--lr-ink-secondary);
}

.lr-badge--success {
  background: var(--lr-success-soft);
  color: var(--lr-success);
}

.lr-badge--info {
  background: var(--lr-info-soft);
  color: var(--lr-info);
}

.lr-badge--warning {
  background: var(--lr-warning-soft);
  color: var(--lr-warning);
}

.lr-badge--danger {
  background: var(--lr-danger-soft);
  color: var(--lr-danger);
}

.lr-badge__dot {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: currentColor;
}
</style>
