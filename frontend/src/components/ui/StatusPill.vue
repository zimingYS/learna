<script setup lang="ts">
// 状态徽标的公共外观：配色只在这里定义一次，各域只负责把状态映射成 tone
defineProps<{
  label: string;
  tone: "neutral" | "primary" | "success" | "warning" | "danger" | "violet";
}>();
</script>

<template>
  <span :class="['status-pill', `status-pill--${tone}`]">{{ label }}</span>
</template>

<style scoped>
.status-pill {
  display: inline-flex;
  flex-shrink: 0;
  align-items: center;

  padding: 4px 10px;

  border-radius: var(--radius-pill);

  font-size: var(--text-micro);
  font-weight: var(--weight-semibold);
  white-space: nowrap;
}

.status-pill--neutral {
  background: var(--slate-soft);
  color: var(--ink-3);
}

.status-pill--primary {
  background: var(--brand-soft);
  color: var(--brand-strong);
}

.status-pill--success {
  background: var(--green-soft);
  color: var(--green-ink);
}

.status-pill--warning {
  background: var(--amber-soft);
  color: var(--amber-ink);
}

.status-pill--danger {
  background: var(--rose-soft);
  color: var(--rose-ink);
}

.status-pill--violet {
  background: var(--violet-soft);
  color: var(--violet-ink);
}
</style>
