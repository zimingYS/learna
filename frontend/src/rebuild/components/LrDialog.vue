<script setup lang="ts">
import {nextTick, onBeforeUnmount, onMounted, ref, watch} from "vue";
import LrButton from "./LrButton.vue";

const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    description?: string;
    width?: string;
    preventClose?: boolean;
    confirmLabel?: string;
    cancelLabel?: string;
    danger?: boolean;
  }>(),
  {
    description: "",
    width: "520px",
    preventClose: false,
    confirmLabel: "确认",
    cancelLabel: "取消",
    danger: false,
  },
);

const emit = defineEmits<{close: []; confirm: []}>();
const panelRef = ref<HTMLElement | null>(null);
let lastFocused: HTMLElement | null = null;

const FOCUSABLE =
  "a[href], button:not([disabled]), textarea:not([disabled]), input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex='-1'])";

function requestClose(): void {
  if (!props.preventClose) emit("close");
}

function handleKeydown(event: KeyboardEvent): void {
  if (!props.open) return;
  if (event.key === "Escape") {
    event.preventDefault();
    requestClose();
    return;
  }
  if (event.key !== "Tab") return;
  const elements = Array.from(panelRef.value?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? []);
  if (elements.length === 0) {
    event.preventDefault();
    panelRef.value?.focus();
    return;
  }
  const first = elements[0];
  const last = elements[elements.length - 1];
  if (event.shiftKey && (document.activeElement === first || !panelRef.value?.contains(document.activeElement))) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    first.focus();
  }
}

watch(
  () => props.open,
  async (open) => {
    if (open) {
      lastFocused = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      await nextTick();
      const [first] = Array.from(panelRef.value?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? []);
      (first ?? panelRef.value)?.focus();
    } else {
      lastFocused?.focus();
      lastFocused = null;
    }
  },
);

onMounted(() => window.addEventListener("keydown", handleKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", handleKeydown));
</script>

<template>
  <div v-if="open" class="lr-dialog-backdrop" @click.self="requestClose">
    <section
      ref="panelRef"
      class="lr-dialog"
      role="dialog"
      aria-modal="true"
      :aria-label="title"
      :style="{width}"
      tabindex="-1"
    >
      <header class="lr-dialog__head">
        <div>
          <h2>{{ title }}</h2>
          <p v-if="description">{{ description }}</p>
        </div>
        <button class="lr-dialog__close" type="button" aria-label="关闭" :disabled="preventClose" @click="requestClose">
          ×
        </button>
      </header>

      <div class="lr-dialog__body">
        <slot/>
      </div>

      <footer v-if="!$slots.footer" class="lr-dialog__actions">
        <LrButton variant="ghost" @click="emit('close')">{{ cancelLabel }}</LrButton>
        <LrButton :variant="danger ? 'danger' : 'primary'" :disabled="preventClose" @click="emit('confirm')">
          {{ confirmLabel }}
        </LrButton>
      </footer>
      <footer v-else class="lr-dialog__actions">
        <slot name="footer"/>
      </footer>
    </section>
  </div>
</template>

<style scoped>
.lr-dialog-backdrop {
  position: fixed;
  z-index: 200;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 20px;
  background: rgb(44 44 42 / 38%);
}

.lr-dialog {
  display: flex;
  max-width: calc(100vw - 40px);
  max-height: calc(100vh - 40px);
  flex-direction: column;
  padding: 20px;

  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);

  background: var(--lr-surface);
  box-shadow: var(--lr-shadow-md);
  outline: none;
}

.lr-dialog__head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 14px;
}

.lr-dialog__head h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-lg);
  font-weight: 700;
}

.lr-dialog__head p {
  margin: 4px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  line-height: 1.6;
}

.lr-dialog__close {
  width: 30px;
  height: 30px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-lg);
  cursor: pointer;
}

.lr-dialog__close:hover:not(:disabled) {
  background: var(--lr-surface-muted);
}

.lr-dialog__body {
  overflow: auto;
  margin-top: 14px;
}

.lr-dialog__actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 18px;
}

@media (max-width: 600px) {
  .lr-dialog {
    width: 100% !important;
  }

  .lr-dialog__actions {
    display: grid;
  }
}
</style>
