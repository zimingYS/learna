<script setup lang="ts">
defineProps<{
  title: string;
  description?: string;
  eyebrow?: string;
}>();
</script>

<template>
  <header class="lr-page-header">
    <div class="lr-page-header__copy">
      <p v-if="eyebrow" class="lr-page-header__eyebrow">{{ eyebrow }}</p>
      <h1>{{ title }}</h1>
      <p v-if="description" class="lr-page-header__description">{{ description }}</p>
    </div>
    <div v-if="$slots.actions" class="lr-page-header__actions">
      <slot name="actions"/>
    </div>
  </header>
</template>

<style scoped>
.lr-page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.lr-page-header__copy {
  min-width: 0;
}

.lr-page-header__eyebrow {
  margin-bottom: 4px;
  color: var(--lr-brand-strong);
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.03em;
}

.lr-page-header h1 {
  margin: 0;
  color: var(--lr-ink);
  font-size: 22px;
  font-weight: 500;
  line-height: 1.35;
}

.lr-page-header__description {
  max-width: 72ch;
  margin: 6px 0 0;
  color: var(--lr-ink-secondary);
  font-size: 13px;
  line-height: 1.65;
}

.lr-page-header__actions {
  display: flex;
  flex-shrink: 0;
  flex-wrap: wrap;
  gap: 8px;
}

@media (max-width: 720px) {
  .lr-page-header {
    flex-direction: column;
  }
}
</style>
