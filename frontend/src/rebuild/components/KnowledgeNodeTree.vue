<script setup lang="ts">
import {ref} from "vue";
import type {KnowledgeNode} from "../../api/knowledge";

defineProps<{
  nodes: KnowledgeNode[];
  selectedId: string | null;
}>();

defineEmits<{select: [node: KnowledgeNode]}>();

const open = ref(true);
</script>

<template>
  <ul class="node-list">
    <li v-for="node in nodes" :key="node.id">
      <div
        :class="['node-row', {'node-row--selected': node.id === selectedId}]"
        role="button"
        tabindex="0"
        @click="$emit('select', node)"
        @keydown.enter="$emit('select', node)"
      >
        <button
          v-if="node.children.length"
          class="node-caret"
          type="button"
          :aria-label="open ? '折叠' : '展开'"
          @click.stop="open = !open"
        >
          {{ open ? "▾" : "▸" }}
        </button>
        <span v-else class="node-caret node-caret--empty" aria-hidden="true"/>
        <span :class="['node-icon', `node-icon--${node.node_kind}`]" aria-hidden="true">
          {{ node.node_kind === "folder" ? "▣" : "▤" }}
        </span>
        <span class="node-title">{{ node.title }}</span>
        <span v-if="node.content" class="node-doc">文档</span>
      </div>
      <KnowledgeNodeTree
        v-if="open && node.children.length"
        :nodes="node.children"
        :selected-id="selectedId"
        @select="$emit('select', $event)"
      />
    </li>
  </ul>
</template>

<style scoped>
.node-list {
  display: flex;
  flex-direction: column;
  gap: 1px;
  padding: 0 0 0 12px;
  margin: 0;
  list-style: none;
}

.node-list .node-list {
  padding-left: 16px;
}

.node-row {
  display: flex;
  min-height: 34px;
  align-items: center;
  gap: 6px;
  padding: 4px 7px;
  border-radius: 6px;
  color: var(--lr-ink);
  cursor: pointer;
}

.node-row:hover {
  background: var(--lr-surface-muted);
}

.node-row:focus-visible {
  outline: 2px solid var(--lr-brand);
  outline-offset: -1px;
}

.node-row--selected {
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
}

.node-caret {
  width: 16px;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
  cursor: pointer;
}

.node-caret--empty {
  cursor: default;
}

.node-icon {
  color: var(--lr-brand);
  font-size: var(--lr-text-sm);
}

.node-icon--section {
  color: var(--lr-ink-tertiary);
}

.node-title {
  overflow: hidden;
  flex: 1;
  font-size: var(--lr-text-sm);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.node-doc {
  flex-shrink: 0;
  padding: 1px 5px;
  border-radius: 4px;
  background: var(--lr-info-soft);
  color: var(--lr-info);
  font-size: 10px;
}
</style>