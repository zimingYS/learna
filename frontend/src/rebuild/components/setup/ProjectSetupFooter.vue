<script setup lang="ts">
import LrButton from "../LrButton.vue";

withDefaults(
  defineProps<{
    primaryLabel?: string;
    canBack?: boolean;
    canSkip?: boolean;
    saving?: boolean;
    savedAt?: string | null;
    error?: string;
  }>(),
  {
    primaryLabel: "保存并继续 →",
    canBack: true,
    canSkip: true,
    saving: false,
    savedAt: null,
    error: "",
  },
);

const emit = defineEmits<{back: []; skip: []; next: []}>();
</script>

<template>
  <div class="setup-footer">
    <div class="setup-footer__status">
      <span v-if="error" class="setup-footer__error" role="alert">{{ error }}</span>
      <span v-else-if="saving">保存中…</span>
      <span v-else-if="savedAt">已自动保存 {{ savedAt }}</span>
      <span v-else>已确认的数据会立即保存</span>
    </div>
    <div class="setup-footer__actions">
      <LrButton v-if="canBack" variant="ghost" @click="emit('back')">上一步</LrButton>
      <LrButton v-if="canSkip" variant="ghost" :disabled="saving" @click="emit('skip')">跳过此步</LrButton>
      <LrButton variant="primary" :loading="saving" @click="emit('next')">{{ primaryLabel }}</LrButton>
    </div>
  </div>
</template>

<style scoped>
.setup-footer {
  position: sticky;
  bottom: 0;
  z-index: 5;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 14px 18px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
  box-shadow: var(--lr-shadow-md);
}

.setup-footer__status {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.setup-footer__error {
  color: var(--lr-danger);
}

.setup-footer__actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

@media (max-width: 640px) {
  .setup-footer {
    align-items: stretch;
    flex-direction: column;
  }

  .setup-footer__actions {
    justify-content: flex-end;
  }
}
</style>