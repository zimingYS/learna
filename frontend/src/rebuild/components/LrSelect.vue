<script setup lang="ts">
withDefaults(
  defineProps<{
    id: string;
    label?: string;
    modelValue: string;
    options: {value: string; label: string}[];
    placeholder?: string;
    hint?: string;
    error?: string;
    disabled?: boolean;
  }>(),
  {label: "", placeholder: "请选择", hint: "", error: "", disabled: false},
);

const emit = defineEmits<{update: [value: string]; "update:modelValue": [value: string]}>();

function onChange(event: Event): void {
  const value = (event.target as HTMLSelectElement).value;
  emit("update", value);
  emit("update:modelValue", value);
}
</script>

<template>
  <label class="lr-field" :for="id">
    <span v-if="label" class="lr-field__label">{{ label }}</span>
    <select
      :id="id"
      :value="modelValue"
      :disabled="disabled"
      :aria-invalid="error ? 'true' : undefined"
      class="lr-field__select"
      @change="onChange"
    >
      <option value="" disabled>{{ placeholder }}</option>
      <option v-for="option in options" :key="option.value" :value="option.value">
        {{ option.label }}
      </option>
    </select>
    <span v-if="hint && !error" class="lr-field__hint">{{ hint }}</span>
    <span v-if="error" class="lr-field__error" role="alert">{{ error }}</span>
  </label>
</template>

<style scoped>
.lr-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.lr-field__label {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
}

.lr-field__select {
  width: 100%;
  min-height: 40px;
  padding: 0 30px 0 11px;

  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);

  background: var(--lr-surface);
  color: var(--lr-ink);

  font-size: var(--lr-text-base);
}

.lr-field__select:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.lr-field__select[aria-invalid="true"] {
  border-color: var(--lr-danger);
}

.lr-field__select:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}

.lr-field__hint {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.lr-field__error {
  color: var(--lr-danger);
  font-size: var(--lr-text-xs);
}
</style>
