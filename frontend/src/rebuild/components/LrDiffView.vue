<script setup lang="ts">
withDefaults(
  defineProps<{
    currentValue: string;
    suggestedValue: string;
    reason?: string;
    targetLabel?: string;
  }>(),
  {reason: "", targetLabel: "目标对象"},
);
</script>

<template>
  <div class="lr-diff">
    <p v-if="targetLabel" class="lr-diff__target">{{ targetLabel }}</p>
    <div class="lr-diff__columns">
      <div class="lr-diff__column">
        <span class="lr-diff__label">当前值</span>
        <strong>{{ currentValue }}</strong>
      </div>
      <span class="lr-diff__arrow" aria-hidden="true">→</span>
      <div class="lr-diff__column lr-diff__column--suggested">
        <span class="lr-diff__label">建议值</span>
        <strong>{{ suggestedValue }}</strong>
      </div>
    </div>
    <p v-if="reason" class="lr-diff__reason">理由：{{ reason }}</p>
  </div>
</template>

<style scoped>
.lr-diff {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.lr-diff__target {
  margin: 0;
  color: var(--lr-ink-tertiary);
  font-size: 11.5px;
}

.lr-diff__columns {
  display: flex;
  align-items: center;
  gap: 10px;
}

.lr-diff__column {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 4px;
  padding: 10px 12px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface-muted);
}

.lr-diff__column--suggested {
  border-color: var(--lr-success-soft);
  background: var(--lr-success-soft);
}

.lr-diff__label {
  color: var(--lr-ink-tertiary);
  font-size: 10.5px;
}

.lr-diff__column strong {
  overflow-wrap: anywhere;
  color: var(--lr-ink);
  font-size: 13px;
  font-weight: 500;
}

.lr-diff__arrow {
  color: var(--lr-ink-tertiary);
}

.lr-diff__reason {
  margin: 0;
  color: var(--lr-ink-secondary);
  font-size: 12px;
  line-height: 1.55;
}
</style>
