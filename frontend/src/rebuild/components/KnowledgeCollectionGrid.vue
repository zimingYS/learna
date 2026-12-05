<script setup lang="ts">
import type {KnowledgeCollection} from "../../api/knowledge";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrEmptyState from "../components/LrEmptyState.vue";

defineProps<{collections: KnowledgeCollection[]}>();

defineEmits<{
  open: [collection: KnowledgeCollection];
  archive: [collection: KnowledgeCollection];
  restore: [collection: KnowledgeCollection];
  create: [];
}>();

const sourceLabels: Record<string, string> = {
  manual: "手动创建",
  import: "目录导入",
  ai_confirmed: "AI 确认",
};

function formatDate(value: string): string {
  return new Date(value).toLocaleDateString("zh-CN");
}
</script>

<template>
  <LrEmptyState
    v-if="collections.length === 0"
    title="还没有知识库"
    description="知识库是学习内容的顶层容器；创建后可按学科、章节、小节继续组织。"
  >
    <template #actions>
      <LrButton variant="primary" @click="$emit('create')">新建知识库</LrButton>
    </template>
  </LrEmptyState>
  <div v-else class="kb-grid-cards">
    <article v-for="collection in collections" :key="collection.id" class="kb-card">
      <div class="kb-card__top">
        <span class="kb-card__color" :style="{background: collection.cover_color || 'var(--lr-brand)'}"/>
        <div class="kb-card__copy">
          <h2>{{ collection.name }}</h2>
          <p v-if="collection.description">{{ collection.description }}</p>
          <p v-else class="kb-muted">未填写说明</p>
        </div>
        <LrBadge :tone="collection.status === 'active' ? 'success' : 'neutral'">
          {{ collection.status === "active" ? "进行中" : "已归档" }}
        </LrBadge>
      </div>
      <div class="kb-card__meta">
        <span>{{ collection.node_count }} 个目录节点</span>
        <span>{{ collection.content_count }} 份学习文档</span>
        <span>{{ sourceLabels[collection.source] ?? collection.source }}</span>
        <span>更新于 {{ formatDate(collection.updated_at) }}</span>
      </div>
      <div class="kb-card__actions">
        <LrButton variant="primary" size="sm" @click="$emit('open', collection)">打开</LrButton>
        <LrButton variant="ghost" size="sm" @click="$emit('archive', collection)">归档/删除</LrButton>
        <LrButton
          v-if="collection.status === 'archived'"
          variant="secondary"
          size="sm"
          @click="$emit('restore', collection)"
        >
          恢复
        </LrButton>
      </div>
    </article>
  </div>
</template>

<style scoped>
.kb-grid-cards {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 16px;
}

.kb-card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 18px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
}

.kb-card__top {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}

.kb-card__color {
  width: 10px;
  min-height: 44px;
  flex-shrink: 0;
  border-radius: 999px;
}

.kb-card__copy {
  min-width: 0;
  flex: 1;
}

.kb-card__copy h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.kb-card__copy p {
  margin: 5px 0 0;
  font-size: var(--lr-text-sm);
  line-height: 1.6;
}

.kb-card__meta {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 14px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.kb-card__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: auto;
}

.kb-muted {
  margin: 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-sm);
  line-height: 1.65;
}
</style>