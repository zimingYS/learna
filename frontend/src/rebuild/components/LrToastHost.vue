<script setup lang="ts">
import {lrToasts} from "./lrToast";
</script>

<template>
  <div class="lr-toast-host" aria-live="polite" aria-atomic="false">
    <div v-for="toast in lrToasts" :key="toast.id" :class="['lr-toast', `lr-toast--${toast.tone}`]" role="status">
      {{ toast.message }}
    </div>
  </div>
</template>

<style scoped>
.lr-toast-host {
  position: fixed;
  z-index: 300;
  right: 20px;
  bottom: 20px;

  display: flex;
  width: min(360px, calc(100vw - 40px));
  flex-direction: column;
  gap: 8px;
}

.lr-toast {
  padding: 10px 13px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  box-shadow: var(--lr-shadow-md);
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
}

.lr-toast--success {
  border-color: var(--lr-success-soft);
  background: var(--lr-success-soft);
}

.lr-toast--error {
  border-color: var(--lr-danger-soft);
  background: var(--lr-danger-soft);
  color: var(--lr-danger);
}

.lr-toast--info {
  border-color: var(--lr-info-soft);
  background: var(--lr-info-soft);
}
</style>
