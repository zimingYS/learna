<script setup lang="ts">
export interface LrTimelineItem {
  id: string;
  time: string;
  title: string;
  description?: string;
  tone?: "neutral" | "info" | "success" | "warning" | "danger";
}

withDefaults(
  defineProps<{
    items: LrTimelineItem[];
    emptyText?: string;
  }>(),
  {emptyText: "暂无历史记录。"},
);
</script>

<template>
  <div class="lr-timeline">
    <p v-if="items.length === 0" class="lr-timeline__empty">{{ emptyText }}</p>
    <ol v-else>
      <li v-for="item in items" :key="item.id" :class="['lr-timeline__item', `lr-timeline__item--${item.tone ?? 'neutral'}`]">
        <span class="lr-timeline__dot" aria-hidden="true"/>
        <div class="lr-timeline__body">
          <div class="lr-timeline__head">
            <strong>{{ item.title }}</strong>
            <time>{{ item.time }}</time>
          </div>
          <p v-if="item.description">{{ item.description }}</p>
        </div>
      </li>
    </ol>
  </div>
</template>

<style scoped>
.lr-timeline__empty {
  margin: 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-sm);
}

.lr-timeline ol {
  display: flex;
  flex-direction: column;
  gap: 0;
  padding: 0;
  margin: 0;
  list-style: none;
}

.lr-timeline__item {
  position: relative;
  display: flex;
  gap: 10px;
  padding: 8px 0;
}

.lr-timeline__item:not(:last-child)::before {
  position: absolute;
  top: 18px;
  bottom: -4px;
  left: 5px;
  width: 1px;
  background: var(--lr-border-soft);
  content: "";
}

.lr-timeline__dot {
  z-index: 1;
  width: 11px;
  height: 11px;
  flex-shrink: 0;
  margin-top: 4px;
  border: 2px solid var(--lr-surface);
  border-radius: 50%;
  background: var(--lr-ink-tertiary);
}

.lr-timeline__item--success .lr-timeline__dot {
  background: var(--lr-success);
}

.lr-timeline__item--warning .lr-timeline__dot {
  background: var(--lr-warning);
}

.lr-timeline__item--danger .lr-timeline__dot {
  background: var(--lr-danger);
}

.lr-timeline__body {
  min-width: 0;
  flex: 1;
}

.lr-timeline__head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
}

.lr-timeline__head strong {
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
}

.lr-timeline__head time {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.lr-timeline__body p {
  margin: 3px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  line-height: 1.55;
}
</style>
