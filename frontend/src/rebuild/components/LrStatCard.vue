<script setup lang="ts">
import SkeletonBlock from "./LrSkeleton.vue";

withDefaults(
  defineProps<{
    label: string;
    value: string | number;
    hint?: string;
    tone?: "neutral" | "info" | "warning" | "danger" | "success";
    loading?: boolean;
  }>(),
  {hint: "", tone: "neutral", loading: false},
);
</script>

<template>
  <article :class="['lr-stat-card', `lr-stat-card--${tone}`]">
    <span class="lr-stat-card__label">{{ label }}</span>
    <SkeletonBlock v-if="loading" :height="30" width="84px"/>
    <strong v-else class="lr-stat-card__value">{{ value }}</strong>
    <span v-if="hint" class="lr-stat-card__hint">{{ hint }}</span>
  </article>
</template>


<style scoped>
.lr-stat-card {
  display: flex;
  min-height: 104px;
  flex-direction: column;
  justify-content: space-between;

  padding: 16px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);

  background: var(--lr-surface);
  box-shadow: var(--lr-shadow-sm);
}

.lr-stat-card__label {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.lr-stat-card__value {
  color: var(--lr-ink);
  font-size: var(--lr-text-2xl);
  font-weight: 500;
  line-height: 1.1;
}

.lr-stat-card--info .lr-stat-card__value {
  color: var(--lr-info);
}

.lr-stat-card--warning .lr-stat-card__value {
  color: var(--lr-warning);
}

.lr-stat-card--danger .lr-stat-card__value {
  color: var(--lr-danger);
}

.lr-stat-card--success .lr-stat-card__value {
  color: var(--lr-success);
}

.lr-stat-card__hint {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}
</style>
