<script setup lang="ts">
withDefaults(
  defineProps<{
    padding?: "none" | "sm" | "md" | "lg";
    variant?: "surface" | "muted" | "flat";
  }>(),
  {padding: "md", variant: "surface"},
);
</script>

<template>
  <section :class="['lr-card', `lr-card--${padding}`, `lr-card--${variant}`]">
    <slot/>
  </section>
</template>

<style scoped>
.lr-card {
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
  box-shadow: var(--lr-shadow-sm);
}

.lr-card--lg {
  padding: 24px;
}

.lr-card--none {
  padding: 0;
}

.lr-card--sm {
  padding: 12px 14px;
}

.lr-card--md {
  padding: 16px 18px;
}

.lr-card--lg {
  padding: 22px 24px;
}

.lr-card--muted {
  background: var(--lr-surface-muted);
}

.lr-card--flat {
  box-shadow: var(--lr-shadow-sm);
}
</style>
