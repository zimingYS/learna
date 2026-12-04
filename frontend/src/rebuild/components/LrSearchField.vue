<script setup lang="ts">
withDefaults(
  defineProps<{
    modelValue: string;
    placeholder?: string;
    ariaLabel?: string;
  }>(),
  {placeholder: "搜索项目、任务、学习项或复习项", ariaLabel: "全局搜索"},
);

const emit = defineEmits<{
  update: [value: string];
  "update:modelValue": [value: string];
  submit: [value: string];
}>();

function onInput(event: Event): void {
  const value = (event.target as HTMLInputElement).value;
  emit("update", value);
  emit("update:modelValue", value);
}

function submit(event: Event): void {
  event.preventDefault();
  emit("submit", "");
}
</script>

<template>
  <form class="lr-search" role="search" @submit="submit">
    <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
         stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
      <circle cx="11" cy="11" r="7"/>
      <path d="m20 20-3.5-3.5"/>
    </svg>
    <input
      :aria-label="ariaLabel"
      :placeholder="placeholder"
      :value="modelValue"
      type="search"
      @input="onInput"
      @keydown.enter="emit('submit', ($event.target as HTMLInputElement).value)"
    >
    <kbd>Ctrl K</kbd>
  </form>
</template>

<style scoped>
.lr-search {
  display: flex;
  width: min(420px, 100%);
  min-height: 38px;
  align-items: center;
  gap: 8px;
  padding: 0 10px;

  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);

  background: var(--lr-surface);
}

.lr-search:focus-within {
  border-color: var(--lr-brand);
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.lr-search svg {
  width: 17px;
  height: 17px;
  flex-shrink: 0;
  color: var(--lr-ink-tertiary);
}

.lr-search input {
  min-width: 0;
  flex: 1;
  border: 0;
  outline: 0;
  background: transparent;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
}

.lr-search input::placeholder {
  color: var(--lr-ink-tertiary);
}

.lr-search kbd {
  flex-shrink: 0;
  padding: 1px 5px;
  border: 1px solid var(--lr-border-soft);
  border-radius: 4px;
  color: var(--lr-ink-tertiary);
  font-family: inherit;
  font-size: var(--lr-text-xs);
}
</style>
