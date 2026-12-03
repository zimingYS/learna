<script setup lang="ts">
import {computed} from "vue";

type EmptyStateIcon = "folder" | "search" | "book" | "clock" | "chart" | "spark" | "none";

const props = defineProps<{
  title: string;
  description?: string;
  icon?: EmptyStateIcon;
  compact?: boolean;
  inline?: boolean;
}>();

const ICON_PATHS: Record<Exclude<EmptyStateIcon, "none">, string[]> = {
  folder: [
    "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z",
  ],
  search: ["M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14Z", "m20 20-3.5-3.5"],
  book: ["M4 5a2 2 0 0 1 2-2h13v18H6a2 2 0 0 1-2-2Z", "M8 7h7M8 11h5"],
  clock: ["M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z", "M12 7.5V12l3 2"],
  chart: ["M6 20v-6M12 20V6M18 20v-9", "M3 20h18"],
  spark: [
    "M12 3.5 13.9 8.6 19 10.5l-5.1 1.9L12 17.5l-1.9-5.1L5 10.5l5.1-1.9Z",
    "M18.5 15.5l.7 1.9 1.9.7-1.9.7-.7 1.9-.7-1.9-1.9-.7 1.9-.7Z",
  ],
};

const iconPaths = computed(() =>
  props.icon && props.icon !== "none" ? ICON_PATHS[props.icon] : [],
);
</script>

<template>
  <section
    :class="[
      'empty-state',
      {'empty-state--compact': compact, 'empty-state--inline': inline},
    ]"
  >
    <div v-if="icon !== 'none'" class="empty-state__icon">
      <slot name="icon">
        <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
             stroke-linejoin="round" stroke-width="1.5" viewBox="0 0 24 24">
          <path v-for="path in iconPaths" :key="path" :d="path"/>
        </svg>
      </slot>
    </div>

    <h2 class="empty-state__title">{{ title }}</h2>
    <p v-if="description || $slots.default" class="empty-state__description">
      <slot>{{ description }}</slot>
    </p>

    <div v-if="$slots.actions" class="empty-state__actions">
      <slot name="actions"/>
    </div>
  </section>
</template>

<style scoped>
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;

  padding: 52px 24px;

  border: 1px dashed var(--line-strong);
  border-radius: var(--radius-card);

  background: var(--surface);
  text-align: center;
}

.empty-state--compact {
  padding: 28px 20px;
}

.empty-state--inline {
  border: 0;
  background: transparent;
}

.empty-state__icon {
  display: flex;
  align-items: center;
  justify-content: center;

  width: 52px;
  height: 52px;
  margin-bottom: 14px;

  border-radius: 15px;

  background: var(--brand-soft);
  color: var(--brand);
}

.empty-state--compact .empty-state__icon {
  width: 42px;
  height: 42px;
  margin-bottom: 10px;
  border-radius: 12px;
}

.empty-state__icon svg {
  width: 25px;
  height: 25px;
}

.empty-state--compact .empty-state__icon svg {
  width: 21px;
  height: 21px;
}

.empty-state__title {
  margin: 0;

  color: var(--ink-1);
  font-size: var(--text-section);
  font-weight: var(--weight-semibold);
  line-height: 1.4;
}

.empty-state--compact .empty-state__title {
  font-size: var(--text-card-title);
}

.empty-state__description {
  max-width: 460px;
  margin: 8px 0 0;

  color: var(--ink-3);
  font-size: var(--text-body-sm);
  line-height: 1.7;
}

.empty-state__actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 10px;
  margin-top: 20px;
}

.empty-state--compact .empty-state__actions {
  margin-top: 14px;
}

@media (max-width: 600px) {
  .empty-state {
    padding: 40px 18px;
  }

  .empty-state__actions {
    display: grid;
    width: 100%;
  }
}
</style>
