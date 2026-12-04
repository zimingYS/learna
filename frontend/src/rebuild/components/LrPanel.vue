<script setup lang="ts">
withDefaults(
  defineProps<{
    title: string;
    description?: string;
    plain?: boolean;
  }>(),
  {description: "", plain: false},
);
</script>

<template>
  <section :class="['lr-panel', {'lr-panel--plain': plain}]">
    <header class="lr-panel__head">
      <div>
        <h2>{{ title }}</h2>
        <p v-if="description">{{ description }}</p>
      </div>
      <div v-if="$slots.actions" class="lr-panel__actions">
        <slot name="actions"/>
      </div>
    </header>
    <div class="lr-panel__body">
      <slot/>
    </div>
  </section>
</template>

<style scoped>
.lr-panel {
  padding: 16px 18px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
  box-shadow: var(--lr-shadow-sm);
}

.lr-panel--plain {
  padding: 0;
  border: 0;
  box-shadow: none;
}

.lr-panel__head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.lr-panel__head h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.lr-panel__head p {
  margin: 4px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.lr-panel__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.lr-panel__body {
  margin-top: 12px;
}
</style>
