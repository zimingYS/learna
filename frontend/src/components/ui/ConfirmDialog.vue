<script setup lang="ts">
import ModalDialog from "./ModalDialog.vue";

withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    message?: string;
    confirmLabel?: string;
    cancelLabel?: string;
    tone?: "primary" | "danger";
    busy?: boolean;
  }>(),
  {
    message: "",
    confirmLabel: "确认",
    cancelLabel: "取消",
    tone: "primary",
    busy: false,
  },
);

const emit = defineEmits<{
  confirm: [];
  cancel: [];
}>();
</script>

<template>
  <ModalDialog
    :open="open"
    :title="title"
    :description="message"
    :prevent-close="busy"
    @close="emit('cancel')"
  >
    <p v-if="$slots.default" class="confirm-message">
      <slot/>
    </p>

    <footer class="confirm-actions">
      <button
        class="pf-btn pf-btn--ghost"
        type="button"
        :disabled="busy"
        @click="emit('cancel')"
      >
        {{ cancelLabel }}
      </button>
      <button
        :class="['pf-btn', tone === 'danger' ? 'confirm-danger' : 'pf-btn--primary']"
        type="button"
        :disabled="busy"
        @click="emit('confirm')"
      >
        {{ busy ? "处理中…" : confirmLabel }}
      </button>
    </footer>
  </ModalDialog>
</template>

<style scoped>
.confirm-message {
  margin: 0;

  color: var(--ink-2);
  font-size: var(--text-body-sm);
  line-height: 1.7;
}

.confirm-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 10px;
  margin-top: 22px;
}

.confirm-danger {
  border-color: var(--rose);
  background: var(--rose);
  color: #fff;
}

.confirm-danger:hover:not(:disabled) {
  border-color: var(--rose-strong);
  background: var(--rose-strong);
}

@media (max-width: 600px) {
  .confirm-actions {
    display: grid;
  }
}
</style>
