<script setup lang="ts">
withDefaults(
  defineProps<{
    id: string;
    label?: string;
    modelValue: string;
    type?: "text" | "email" | "password" | "number" | "search" | "date" | "time" | "datetime-local";
    placeholder?: string;
    hint?: string;
    error?: string;
    disabled?: boolean;
    required?: boolean;
  }>(),
  {label: "", type: "text", placeholder: "", hint: "", error: "", disabled: false, required: false},
);

const emit = defineEmits<{update: [value: string]; "update:modelValue": [value: string]}>();

function onInput(event: Event): void {
  const value = (event.target as HTMLInputElement).value;
  emit("update", value);
  emit("update:modelValue", value);
}
</script>

<template>
  <label class="lr-field" :for="id">
    <span v-if="label" class="lr-field__label">
      {{ label }}<em v-if="required" aria-hidden="true"> *</em>
    </span>
    <input
      :id="id"
      :value="modelValue"
      :type="type"
      :placeholder="placeholder"
      :disabled="disabled"
      :required="required"
      :aria-invalid="error ? 'true' : undefined"
      :aria-describedby="error ? `${id}-error` : hint ? `${id}-hint` : undefined"
      class="lr-field__input"
      @input="onInput"
    >
    <span v-if="hint && !error" :id="`${id}-hint`" class="lr-field__hint">{{ hint }}</span>
    <span v-if="error" :id="`${id}-error`" class="lr-field__error" role="alert">{{ error }}</span>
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

.lr-field__label em {
  color: var(--lr-danger);
  font-style: normal;
}

.lr-field__input {
  width: 100%;
  min-height: 40px;
  padding: 0 11px;

  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);

  background: var(--lr-surface);
  color: var(--lr-ink);

  font-size: var(--lr-text-base);
}

.lr-field__input::placeholder {
  color: var(--lr-ink-tertiary);
}

.lr-field__input:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.lr-field__input[aria-invalid="true"] {
  border-color: var(--lr-danger);
}

.lr-field__input:disabled {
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
