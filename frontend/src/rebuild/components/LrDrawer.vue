<script setup lang="ts">
import {nextTick, onBeforeUnmount, onMounted, ref, watch} from "vue";

const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    description?: string;
    width?: string;
  }>(),
  {description: "", width: "720px"},
);

const emit = defineEmits<{close: []}>();
const panelRef = ref<HTMLElement | null>(null);
let lastFocused: HTMLElement | null = null;

watch(
  () => props.open,
  async (open) => {
    if (open) {
      lastFocused = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      await nextTick();
      panelRef.value?.focus();
    } else {
      lastFocused?.focus();
      lastFocused = null;
    }
  },
);

function handleKeydown(event: KeyboardEvent): void {
  if (event.key === "Escape" && props.open) emit("close");
}

onMounted(() => window.addEventListener("keydown", handleKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", handleKeydown));
</script>

<template>
  <div v-if="open" class="lr-drawer-backdrop" @click.self="emit('close')">
    <aside ref="panelRef" class="lr-drawer" :style="{width}" tabindex="-1" role="dialog" aria-modal="true" :aria-label="title">
      <header class="lr-drawer__head">
        <div>
          <h2>{{ title }}</h2>
          <p v-if="description">{{ description }}</p>
        </div>
        <button class="lr-drawer__close" type="button" aria-label="关闭" @click="emit('close')">×</button>
      </header>
      <div class="lr-drawer__body">
        <slot/>
      </div>
      <footer v-if="$slots.footer" class="lr-drawer__footer">
        <slot name="footer"/>
      </footer>
    </aside>
  </div>
</template>

<style scoped>
.lr-drawer-backdrop {
  position: fixed;
  z-index: 210;
  inset: 0;
  display: flex;
  justify-content: flex-end;
  background: rgb(44 44 42 / 30%);
}

.lr-drawer {
  display: flex;
  max-width: 100vw;
  min-height: 100vh;
  flex-direction: column;
  padding: 22px;
  background: var(--lr-surface);
  box-shadow: -8px 0 30px rgb(44 44 42 / 12%);
  outline: none;
}

.lr-drawer__head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 14px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.lr-drawer__head h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-lg);
  font-weight: 700;
}

.lr-drawer__head p {
  margin: 5px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.lr-drawer__close {
  width: 30px;
  height: 30px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-lg);
  cursor: pointer;
}

.lr-drawer__close:hover {
  background: var(--lr-surface-muted);
}

.lr-drawer__body {
  overflow-y: auto;
  flex: 1;
  padding: 18px 0;
}

.lr-drawer__footer {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 8px;
  padding-top: 14px;
  border-top: 1px solid var(--lr-border-soft);
}

@media (max-width: 700px) {
  .lr-drawer {
    width: 100% !important;
    padding: 16px;
  }
}
</style>
