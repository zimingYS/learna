<script setup lang="ts">
withDefaults(
  defineProps<{
    variant?: "primary" | "secondary" | "ghost" | "danger";
    size?: "sm" | "md";
    type?: "button" | "submit" | "reset";
    disabled?: boolean;
    loading?: boolean;
    block?: boolean;
  }>(),
  {
    variant: "secondary",
    size: "md",
    type: "button",
    disabled: false,
    loading: false,
    block: false,
  },
);

const emit = defineEmits<{click: [event: MouseEvent]}>();

function handleClick(event: MouseEvent): void {
  emit("click", event);
}
</script>

<template>
  <button
    :type="type"
    :class="[
      'lr-btn',
      `lr-btn--${variant}`,
      `lr-btn--${size}`,
      {'lr-btn--block': block, 'lr-btn--loading': loading},
    ]"
    :disabled="disabled || loading"
    :aria-busy="loading ? 'true' : undefined"
    @click="handleClick"
  >
    <span v-if="loading" class="lr-btn__spinner" aria-hidden="true"/>
    <slot/>
  </button>
</template>

<style scoped>
.lr-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;

  border: 1px solid transparent;
  border-radius: var(--lr-radius-sm);

  font-size: var(--lr-text-base);
  font-weight: 500;
  line-height: 1;
  white-space: nowrap;

  cursor: pointer;
  transition: background-color var(--lr-transition), border-color var(--lr-transition), color var(--lr-transition), box-shadow var(--lr-transition);
}

.lr-btn--md {
  min-height: 40px;
  padding: 0 16px;
}

.lr-btn--sm {
  min-height: 32px;
  padding: 0 11px;
  font-size: var(--lr-text-sm);
}

.lr-btn--block {
  width: 100%;
}

.lr-btn--primary {
  border-color: var(--lr-brand-strong);
  background: var(--lr-brand-strong);
  color: var(--lr-on-accent);
}

.lr-btn--primary:hover:not(:disabled) {
  border-color: var(--lr-brand-deep);
  background: var(--lr-brand-deep);
}

.lr-btn--secondary {
  border-color: var(--lr-border);
  background: var(--lr-surface);
  color: var(--lr-ink);
}

.lr-btn--secondary:hover:not(:disabled) {
  border-color: var(--lr-brand);
  color: var(--lr-brand-strong);
  background: var(--lr-brand-soft);
}

.lr-btn--ghost {
  border-color: transparent;
  background: transparent;
  color: var(--lr-ink-secondary);
}

.lr-btn--ghost:hover:not(:disabled) {
  background: var(--lr-surface-muted);
  color: var(--lr-ink);
}

.lr-btn--danger {
  border-color: var(--lr-danger);
  background: var(--lr-danger);
  color: var(--lr-on-accent);
}

.lr-btn--danger:hover:not(:disabled) {
  background: var(--lr-danger-strong);
}

.lr-btn:disabled {
  cursor: not-allowed;
  opacity: 0.55;
}

.lr-btn__spinner {
  width: 12px;
  height: 12px;
  border: 2px solid rgb(255 255 255 / 40%);
  border-top-color: currentColor;
  border-radius: 50%;
  animation: lr-spin 0.7s linear infinite;
}

@keyframes lr-spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
