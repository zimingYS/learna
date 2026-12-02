<script setup lang="ts">
import {onBeforeUnmount, onMounted, watch} from "vue";

const props = defineProps<{
  open: boolean;
  title: string;
  description?: string;
}>();

const emit = defineEmits<{ close: [] }>();

// Esc 关闭 + 打开期间锁滚动, 避免背景跟着滚
function handleKeydown(event: KeyboardEvent): void {
  if (event.key === "Escape" && props.open) {
    emit("close");
  }
}

function syncScrollLock(open: boolean): void {
  document.body.style.overflow = open ? "hidden" : "";
}

watch(() => props.open, syncScrollLock);

onMounted(() => window.addEventListener("keydown", handleKeydown));

onBeforeUnmount(() => {
  window.removeEventListener("keydown", handleKeydown);
  document.body.style.overflow = "";
});
</script>

<template>
  <Teleport to="body">
    <Transition name="modal">
      <div v-if="open" class="modal-backdrop" @click.self="emit('close')">
        <section class="modal-panel" role="dialog" aria-modal="true" :aria-label="title">
          <header class="modal-header">
            <div class="modal-heading">
              <h2>{{ title }}</h2>
              <p v-if="description">{{ description }}</p>
            </div>

            <button type="button" class="modal-close" aria-label="关闭" @click="emit('close')">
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

.modal-close:hover {
  background: var(--surface-muted);
  color: var(--ink-2);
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
