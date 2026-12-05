<script setup lang="ts">
import type {ContentDetailItem, ContentType} from "../../api/contents";
import type {KnowledgeNode} from "../../api/knowledge";
import {CONTENT_TYPE_LABELS} from "../../views/contents/contents-rules";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrSkeleton from "../components/LrSkeleton.vue";

defineProps<{
  node: KnowledgeNode | null;
  path: string;
  contentDetail: ContentDetailItem | null;
  loading: boolean;
  error: string;
}>();

defineEmits<{
  "edit-node": [];
  "create-child": [];
  "delete-node": [];
  "edit-content": [];
  "detach-content": [];
  "open-usage": [];
  "create-content": [];
  "attach-content": [];
  "open-side": [];
  retry: [];
}>();

function contentTypeLabel(type: ContentType): string {
  return CONTENT_TYPE_LABELS[type];
}

function formatDate(value: string): string {
  return new Date(value).toLocaleDateString("zh-CN");
}
</script>

<template>
  <LrCard padding="lg">
    <LrEmptyState
      v-if="!node"
      title="从左侧选择一个目录或小节"
      description="目录负责组织，小节承载学习文档；右侧可管理资料与项目关联。"
      compact
    />
    <template v-else>
      <div class="node-head">
        <div>
          <p class="kb-eyebrow">{{ path }}</p>
          <h2>{{ node.title }}</h2>
          <p class="kb-muted">
            {{ node.node_kind === "folder" ? "目录节点" : "小节节点" }}
            · 更新于 {{ formatDate(node.updated_at) }}
          </p>
        </div>
        <div class="node-actions">
          <LrButton class="kb-side-toggle" variant="secondary" size="sm" @click="$emit('open-side')">
            资料与关联
          </LrButton>
          <LrButton variant="secondary" size="sm" @click="$emit('edit-node')">重命名/移动</LrButton>
          <LrButton variant="ghost" size="sm" @click="$emit('create-child')">+ 子节点</LrButton>
          <LrButton variant="danger" size="sm" @click="$emit('delete-node')">删除节点</LrButton>
        </div>
      </div>

      <div v-if="loading" class="assets-loading">
        <LrSkeleton :height="20" width="40%"/>
        <LrSkeleton :height="120" width="100%"/>
      </div>
      <LrErrorState v-else-if="error" :message="error" @retry="$emit('retry')"/>

      <template v-else-if="contentDetail">
        <div class="content-head">
          <div>
            <h3>{{ contentDetail.title }}</h3>
            <p class="kb-muted">
              {{ contentTypeLabel(contentDetail.content_type) }} ·
              {{ contentDetail.status === "active" ? "有效" : "已归档" }}
              · {{ contentDetail.body_format === "markdown" ? "Markdown" : "纯文本" }}
            </p>
            <p v-if="contentDetail.description" class="content-desc">{{ contentDetail.description }}</p>
          </div>
          <div class="node-actions">
            <LrButton variant="ghost" size="sm" @click="$emit('open-usage')">学习去向</LrButton>
            <LrButton variant="secondary" size="sm" @click="$emit('edit-content')">编辑文档</LrButton>
            <LrButton variant="ghost" size="sm" @click="$emit('detach-content')">解除挂载</LrButton>
          </div>
        </div>
        <pre v-if="contentDetail.body" class="kb-body">{{ contentDetail.body }}</pre>
        <p v-else class="kb-muted">这份文档还没有正文，点击“编辑文档”开始记录。</p>
      </template>

      <LrEmptyState
        v-else
        title="这个小节还没有学习文档"
        description="学习文档可编辑、可关联任务与项目，不会被当作附件。"
        compact
      >
        <template #actions>
          <LrButton variant="primary" size="sm" @click="$emit('create-content')">新建学习文档</LrButton>
          <LrButton variant="secondary" size="sm" @click="$emit('attach-content')">关联已有内容</LrButton>
        </template>
      </LrEmptyState>
    </template>
  </LrCard>
</template>

<style scoped>
.node-head,
.content-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.node-head h2 {
  margin: 2px 0 4px;
  color: var(--lr-ink);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-xl);
  font-weight: 800;
}

.content-head {
  margin-bottom: 12px;
  padding-bottom: 12px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.content-head h3 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.node-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 6px;
}

.kb-side-toggle {
  display: none;
}

.kb-eyebrow {
  margin: 0;
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  font-weight: 600;
}

.kb-muted {
  margin: 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-sm);
  line-height: 1.65;
}

.content-desc {
  margin: 6px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  line-height: 1.65;
}

.kb-body {
  overflow-x: auto;
  margin: 10px 0 0;
  padding: 14px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface-muted);
  color: var(--lr-ink);
  font-family: "DM Sans", "Noto Sans SC", monospace;
  font-size: var(--lr-text-sm);
  line-height: 1.7;
  white-space: pre-wrap;
  word-break: break-word;
}

.assets-loading {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-top: 14px;
}

@media (max-width: 900px) {
  .kb-side-toggle {
    display: inline-flex;
  }

  .node-head {
    flex-direction: column;
  }

  .node-actions {
    justify-content: flex-start;
  }
}
</style>