<script setup lang="ts">
withDefaults(
  defineProps<{
    title: string;
    description?: string;
    compact?: boolean;
  }>(),
  {description: "", compact: false},
);
</script>

<template>
  <section :class="['lr-empty', {'lr-empty--compact': compact}]">
    <span class="lr-empty__icon" aria-hidden="true">
      <slot name="icon">
        <svg fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"
             stroke-width="1.5" viewBox="0 0 24 24">
          <path d="M4 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2Z"/>
        </svg>
      </slot>
    </span>
    <h2>{{ title }}</h2>
    <p v-if="description">{{ description }}</p>
    <div v-if="$slots.actions" class="lr-empty__actions">
      <slot name="actions"/>
    </div>
  </section>
</template>

<style scoped>
.lr-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 44px 20px;
  border: 1px dashed var(--lr-border);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
  text-align: center;
}

.lr-empty--compact {
  padding: 26px 16px;
}

.lr-empty__icon {
  display: flex;
  width: 42px;
  height: 42px;
  align-items: center;
  justify-content: center;
  margin-bottom: 4px;
  border-radius: var(--lr-radius-sm);
  background: var(--lr-brand-soft);
  color: var(--lr-brand);
}

.lr-empty__icon svg {
  width: 22px;
  height: 22px;
}

.lr-empty h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.lr-empty p {
  max-width: 44ch;
  margin: 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  line-height: 1.65;
}

.lr-empty__actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
  margin-top: 6px;
}
</style>
