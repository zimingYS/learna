<script setup lang="ts">
import {levelBadge, levelLabel, levelTone} from "../../views/mastery/mastery-rules";

defineProps<{level: number | null}>();
</script>

<template>
  <span class="level-badge" :class="`level-badge--${levelTone(level)}`" :title="levelLabel(level)">
    {{ levelBadge(level) }}
  </span>
</template>

<style scoped>
.level-badge {
  display: inline-flex;
  align-items: center;
  justify-content: center;

  min-width: 34px;
  padding: 2px 8px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);

  background: var(--surface-muted);
  color: var(--ink-3);

  font-size: 12px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}

.level-badge--warning {
  border-color: #f0dcb4;
  background: var(--amber-soft);
  color: var(--amber-ink);
}

.level-badge--primary {
  border-color: #d9dcfb;
  background: var(--brand-soft);
  color: var(--brand-strong);
}

.level-badge--success {
  border-color: #cdeed9;
  background: var(--green-soft);
  color: var(--green-ink);
}
</style>
