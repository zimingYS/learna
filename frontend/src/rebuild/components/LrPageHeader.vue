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
  display: inline-flex;
  align-items: center;
  gap: 7px;
  margin-bottom: 6px;
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  font-weight: 600;
  letter-spacing: 0.1em;
  text-transform: uppercase;
}

.lr-page-header__eyebrow::before {
  width: 18px;
  height: 2px;
  border-radius: 999px;
  background: var(--lr-brand-strong);
  content: "";
}

.lr-page-header h1 {
  margin: 0;
  color: var(--lr-ink);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-3xl);
  font-weight: 800;
  letter-spacing: -0.02em;
  line-height: 1.1;
}

.lr-page-header__description {
  max-width: 72ch;
  margin: 8px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-base);
  line-height: 1.7;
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
