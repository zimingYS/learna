<script setup lang="ts">
import {nextTick, onBeforeUnmount, onMounted, ref, watch} from "vue";

const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    description?: string;
    preventClose?: boolean;
  }>(),
  {description: "", preventClose: false},
);

const emit = defineEmits<{ close: [] }>();

const panelRef = ref<HTMLElement | null>(null);
let lastFocused: HTMLElement | null = null;

const FOCUSABLE_SELECTOR = [
  "a[href]",
  "button:not([disabled])",
  "textarea:not([disabled])",
  "input:not([disabled])",
  "select:not([disabled])",
  "[tabindex]:not([tabindex='-1'])",
].join(",");

function focusableElements(): HTMLElement[] {
  return Array.from(panelRef.value?.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR) ?? []);
}

function requestClose(): void {
  if (!props.preventClose) {
    emit("close");
  }
}

// Esc 关闭 + Tab 焦点锁定 + 打开期间锁滚动, 避免背景跟着滚
function handleKeydown(event: KeyboardEvent): void {
  if (!props.open) return;

  if (event.key === "Escape") {
    if (!props.preventClose) {
      event.preventDefault();
      emit("close");
    }
    return;
  }

  if (event.key !== "Tab") return;

  const elements = focusableElements();
  if (elements.length === 0) {
    event.preventDefault();
    panelRef.value?.focus();
    return;
  }

  const first = elements[0];
  const last = elements[elements.length - 1];
  const active = document.activeElement;

  if (event.shiftKey && (active === first || !panelRef.value?.contains(active))) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && active === last) {
    event.preventDefault();
    first.focus();
  }
}

function syncScrollLock(open: boolean): void {
  document.body.style.overflow = open ? "hidden" : "";
}

watch(
  () => props.open,
  async (open) => {
    syncScrollLock(open);

    if (open) {
      lastFocused = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      await nextTick();
      const [first] = focusableElements();
      (first ?? panelRef.value)?.focus();
    } else if (lastFocused) {
      lastFocused.focus();
      lastFocused = null;
    }
  },
);

onMounted(() => window.addEventListener("keydown", handleKeydown));

onBeforeUnmount(() => {
  window.removeEventListener("keydown", handleKeydown);
  document.body.style.overflow = "";
});
</script>

<template>
  <Teleport to="body">
    <Transition name="modal">
      <div v-if="open" class="modal-backdrop" @click.self="requestClose">
        <section
          ref="panelRef"
          class="modal-panel"
          role="dialog"
          aria-modal="true"
          :aria-label="title"
          tabindex="-1"
        >
          <header class="modal-header">
            <div class="modal-heading">
              <h2>{{ title }}</h2>
              <p v-if="description">{{ description }}</p>
            </div>

            <button
              type="button"
              class="modal-close"
              aria-label="关闭"
              :disabled="preventClose"
              @click="requestClose"
            >
              ×
            </button>
          </header>

          <div class="modal-body">
            <slot/>
          </div>
        </section>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.modal-backdrop {
  position: fixed;
  z-index: var(--z-modal);
  display: flex;
  overflow-y: auto;
  align-items: flex-start;
  justify-content: center;

  inset: 0;
  padding: 64px 20px 40px;

  background: rgb(20 28 52 / 38%);
}

.modal-panel {
  width: 100%;
  max-width: 560px;
  border: 1px solid var(--line);
  border-radius: var(--radius-modal);
  background: var(--surface);
  box-shadow: var(--shadow-pop);
}

.modal-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;

  padding: 24px 26px 18px;
  border-bottom: 1px solid var(--line);
}

.modal-heading h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: var(--text-section);
  font-weight: var(--weight-semibold);
}

.modal-heading p {
  margin: 6px 0 0;
  color: var(--ink-3);
  font-size: var(--text-caption);
  line-height: 1.6;
}

.modal-close {
  flex-shrink: 0;

  width: var(--control-height-default);
  height: var(--control-height-default);
  padding: 0;

  border: none;
  border-radius: var(--radius-pill);

  background: transparent;
  color: var(--ink-3);

  font-size: 20px;
  line-height: 1;
  cursor: pointer;

  transition: background-color 0.18s var(--ease), color 0.18s var(--ease);
}

.modal-close:hover:not(:disabled) {
  background: var(--surface-muted);
  color: var(--ink-2);
}

.modal-close:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.modal-panel:focus {
  outline: none;
}

.modal-body {
  padding: 22px 26px 26px;
}

.modal-enter-active,
.modal-leave-active {
  transition: opacity 0.18s var(--ease);
}

.modal-enter-from,
.modal-leave-to {
  opacity: 0;
}

@media (max-width: 760px) {
  .modal-close {
    width: var(--control-height-touch);
    height: var(--control-height-touch);
  }
}

@media (max-width: 600px) {
  .modal-backdrop {
    padding: 24px 12px;
  }

  .modal-header {
    padding: 20px 20px 16px;
  }

  .modal-body {
    padding: 18px 20px 22px;
  }
}
</style>
