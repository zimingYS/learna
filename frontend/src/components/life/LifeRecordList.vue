<script setup lang="ts">
import type {LifeRecord, LifeRecordType} from "../../api/life";
import {
  LIFE_TYPE_LABELS,
  recordDateText,
  recordSummary,
  recordTitle,
} from "../../views/life/life-rules";

defineProps<{
  items: LifeRecord[];
  total: number;
  loading: boolean;
  recordType: LifeRecordType;
}>();

const emit = defineEmits<{
  create: [];
  edit: [record: LifeRecord];
  delete: [record: LifeRecord];
}>();
</script>

<template>
  <section class="panel">
    <header class="panel-head">
      <div>
        <h2>{{ LIFE_TYPE_LABELS[recordType] }}记录</h2>
        <p>{{ total }} 条</p>
      </div>
      <button class="pf-btn pf-btn--primary" type="button" @click="emit('create')">新建记录</button>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <p v-else-if="items.length === 0" class="panel-state">
      暂无{{ LIFE_TYPE_LABELS[recordType] }}记录。可点击右上角「新建记录」逐条添加，或在工具栏使用「批量导入」。
      生活记录是可选的，不影响学习功能。
    </p>

    <ul v-else class="item-list">
      <li v-for="item in items" :key="item.id" class="item-row">
        <div class="item-main">
          <div class="item-top">
            <span class="item-title">{{ recordTitle(item) }}</span>
            <span class="item-date">{{ recordDateText(item) }}</span>
          </div>
          <p class="item-summary">{{ recordSummary(item) }}</p>
          <p v-if="item.note" class="item-note">{{ item.note }}</p>
        </div>
        <div class="item-actions">
          <button class="mini-btn" type="button" @click="emit('edit', item)">编辑</button>
          <button class="mini-btn mini-btn--danger" type="button" @click="emit('delete', item)">
            删除
          </button>
        </div>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.panel {
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 18px 20px;
  border-bottom: 1px solid var(--line);
}

.panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 650;
}

.panel-head p {
  margin: 4px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.panel-state {
  margin: 0;
  padding: 28px 20px;
  color: var(--ink-3);
  font-size: 13px;
  text-align: center;
}

.item-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 560px;
  margin: 0;
  padding: 12px;
  overflow-y: auto;
  list-style: none;
}

.item-row {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding: 13px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.item-main {
  min-width: 0;
  flex: 1;
}

.item-top {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
}

.item-title {
  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 600;
}

.item-date {
  flex-shrink: 0;
  color: var(--ink-4);
  font-size: 11.5px;
}

.item-summary {
  margin: 5px 0 0;
  color: var(--ink-2);
  font-size: 12.5px;
  line-height: 1.6;
  word-break: break-word;
}

.item-note {
  margin: 4px 0 0;
  color: var(--ink-4);
  font-size: 11.5px;
  line-height: 1.6;
}

.item-actions {
  display: flex;
  flex-shrink: 0;
  gap: 6px;
}

.mini-btn {
  padding: 5px 9px;
  border: 1px solid var(--line);
  border-radius: var(--radius-sm);
  background: var(--surface);
  color: var(--ink-2);
  font-size: 11.5px;
  cursor: pointer;
  transition: border-color 0.18s var(--ease), color 0.18s var(--ease);
}

.mini-btn:hover {
  border-color: var(--line-strong);
  color: var(--brand);
}

.mini-btn--danger:hover {
  border-color: var(--rose-line-soft);
  color: var(--rose-ink);
}
</style>
