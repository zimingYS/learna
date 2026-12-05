<script setup lang="ts">
import {computed, ref, watch} from "vue";
import type {ContentDetailItem, ContentType} from "../../api/contents";
import type {KnowledgeCollection, KnowledgeNode} from "../../api/knowledge";
import {CONTENT_TYPE_LABELS} from "../../views/contents/contents-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrSkeleton from "../components/LrSkeleton.vue";

const props = defineProps<{
  collection: KnowledgeCollection | null;
  node: KnowledgeNode | null;
  path: string;
  contentDetail: ContentDetailItem | null;
  loading: boolean;
  error: string;
  stats: {
    directFolders: number;
    directSections: number;
    descendantSections: number;
    projects: number;
  };
}>();

defineEmits<{
  "create-root-folder": [];
  "import-directory": [];
  "create-child-folder": [];
  "create-child-section": [];
  "select-node": [node: KnowledgeNode];
  "edit-node": [];
  "delete-node": [];
  "edit-content": [];
  "detach-content": [];
  "open-usage": [];
  "read-content": [];
  "create-content": [];
  "attach-content": [];
  "open-side": [];
  retry: [];
}>();

const expanded = ref(false);
const isDirectory = computed(
  () => props.node !== null && (props.node.node_kind === "folder" || props.node.children.length > 0),
);
const body = computed(() => props.contentDetail?.body ?? "");
const bodyPreview = computed(() =>
  expanded.value || body.value.length <= 700 ? body.value : `${body.value.slice(0, 700)}…`,
);

watch(
  () => props.contentDetail?.id,
  () => {
    expanded.value = false;
  },
);

function contentTypeLabel(type: ContentType): string {
  return CONTENT_TYPE_LABELS[type];
}

function formatDate(value: string): string {
  return new Date(value).toLocaleDateString("zh-CN");
}
</script>

<template>
  <LrCard padding="lg">
    <!-- 状态 A：未选择任何节点 -->
    <section v-if="!node" class="start-state">
      <span class="start-icon" aria-hidden="true">▤</span>
      <h2>开始建立你的知识体系</h2>
      <p>
        创建根目录组织不同学科，或者导入已有的知识清单。{{ collection ? `当前知识库：${collection.name}` : "" }}
      </p>
      <div class="start-actions">
        <LrButton variant="primary" @click="$emit('create-root-folder')">新建根目录</LrButton>
        <LrButton variant="secondary" @click="$emit('import-directory')">导入目录</LrButton>
      </div>
    </section>

    <template v-else>
      <div class="node-head">
        <div>
          <p class="kb-eyebrow">{{ path }}</p>
          <h2>{{ node.title }}</h2>
          <p class="kb-muted">
            {{ isDirectory ? "目录 · 管理本目录下的子目录、小节与学习内容。" : "学习小节 · 阅读和编辑本节的学习文档。" }}
            · 更新于 {{ formatDate(node.updated_at) }}
          </p>
        </div>
        <div class="node-actions">
          <LrButton class="kb-side-toggle" variant="secondary" size="sm" @click="$emit('open-side')">
            {{ isDirectory ? "目录信息" : "小节资料" }}
          </LrButton>
          <LrButton variant="ghost" size="sm" @click="$emit('edit-node')">重命名/移动</LrButton>
          <LrButton variant="danger" size="sm" @click="$emit('delete-node')">删除</LrButton>
        </div>
      </div>

      <!-- 状态 B：选中目录，展示下级内容与统计 -->
      <template v-if="isDirectory">
        <div class="stat-grid">
          <div class="stat-card">
            <strong>{{ stats.directFolders }}</strong>
            <span>直接子目录</span>
          </div>
          <div class="stat-card">
            <strong>{{ stats.directSections }}</strong>
            <span>直接小节</span>
          </div>
          <div class="stat-card">
            <strong>{{ stats.descendantSections }}</strong>
            <span>全部学习小节</span>
          </div>
          <div class="stat-card">
            <strong>{{ stats.projects }}</strong>
            <span>关联项目</span>
          </div>
        </div>

        <div class="section-head">
          <h3>下级内容</h3>
          <span>{{ node.children.length }} 项</span>
        </div>
        <LrEmptyState
          v-if="node.children.length === 0"
          title="这个目录还是空的"
          description="创建子目录继续分层，或直接创建学习小节并编写文档。"
          compact
        >
          <template #actions>
            <LrButton variant="primary" size="sm" @click="$emit('create-child-folder')">新建子目录</LrButton>
            <LrButton variant="secondary" size="sm" @click="$emit('create-child-section')">新建小节</LrButton>
          </template>
        </LrEmptyState>
        <ul v-else class="child-list">
          <li v-for="child in node.children" :key="child.id">
            <button class="child-row" type="button" @click="$emit('select-node', child)">
              <span :class="['child-icon', `child-icon--${child.node_kind}`]" aria-hidden="true">
                {{ child.node_kind === "folder" ? "▣" : "▤" }}
              </span>
              <span class="child-copy">
                <strong>{{ child.title }}</strong>
                <span>
                  {{ child.node_kind === "folder" ? `${child.children.length} 个子项` : "学习小节" }}
                  <template v-if="child.content"> · 已挂载文档</template>
                </span>
              </span>
              <span class="child-chevron" aria-hidden="true">›</span>
            </button>
          </li>
        </ul>
        <div class="directory-actions">
          <LrButton variant="primary" size="sm" @click="$emit('create-child-folder')">+ 创建子目录</LrButton>
          <LrButton variant="secondary" size="sm" @click="$emit('create-child-section')">+ 创建小节</LrButton>
        </div>
      </template>

      <!-- 状态 C：选中小节，展示学习文档 -->
      <template v-else>
        <div v-if="loading" class="assets-loading">
          <LrSkeleton :height="20" width="40%"/>
          <LrSkeleton :height="120" width="100%"/>
        </div>
        <LrErrorState v-else-if="error" :message="error" @retry="$emit('retry')"/>

        <template v-else-if="contentDetail">
          <div class="content-meta">
            <LrBadge tone="info">{{ contentTypeLabel(contentDetail.content_type) }}</LrBadge>
            <span>{{ contentDetail.status === "active" ? "有效" : "已归档" }}</span>
            <span>个人掌握：尚未评价</span>
          </div>
          <h3 class="content-title">{{ contentDetail.title }}</h3>
          <p v-if="contentDetail.description" class="content-desc">{{ contentDetail.description }}</p>
          <div class="content-preview">
            <pre v-if="body" class="kb-body">{{ bodyPreview }}</pre>
            <p v-else class="kb-muted">这份文档还没有正文，点击“编辑文档”开始记录。</p>
          </div>
          <div class="content-actions">
            <LrButton v-if="body.length > 700" variant="ghost" size="sm" @click="expanded = !expanded">
              {{ expanded ? "收起预览" : "展开预览" }}
            </LrButton>
            <LrButton variant="primary" size="sm" @click="$emit('read-content')">开始阅读</LrButton>
            <LrButton variant="secondary" size="sm" @click="$emit('edit-content')">编辑文档</LrButton>
            <LrButton variant="ghost" size="sm" @click="$emit('open-usage')">学习去向</LrButton>
            <LrButton variant="ghost" size="sm" @click="$emit('detach-content')">解除挂载</LrButton>
          </div>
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
    </template>
  </LrCard>
</template>

<style scoped>
.start-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  padding: 64px 24px;
  text-align: center;
}

.start-icon {
  display: inline-flex;
  width: 52px;
  height: 52px;
  align-items: center;
  justify-content: center;
  border-radius: 16px;
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-size: 24px;
}

.start-state h2 {
  margin: 0;
  color: var(--lr-ink);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-xl);
  font-weight: 800;
}

.start-state p {
  max-width: 46ch;
  margin: 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  line-height: 1.7;
}

.start-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
  margin-top: 8px;
}

.node-head {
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

.stat-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
  margin: 16px 0;
}

.stat-card {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 12px 14px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface-muted);
}

.stat-card strong {
  color: var(--lr-ink);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-xl);
  font-weight: 800;
}

.stat-card span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.section-head h3 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.section-head span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.child-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 8px 0 0;
  list-style: none;
}

.child-row {
  display: flex;
  width: 100%;
  align-items: center;
  gap: 9px;
  padding: 10px 8px;
  border: 0;
  border-radius: var(--lr-radius-sm);
  background: transparent;
  color: var(--lr-ink);
  text-align: left;
  cursor: pointer;
}

.child-row:hover {
  background: var(--lr-surface-muted);
}

.child-icon {
  color: var(--lr-brand);
  font-size: var(--lr-text-sm);
}

.child-icon--section {
  color: var(--lr-ink-tertiary);
}

.child-copy {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 2px;
}

.child-copy strong {
  overflow: hidden;
  font-size: var(--lr-text-sm);
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.child-copy span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.child-chevron {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-lg);
}

.directory-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid var(--lr-border-soft);
}

.content-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  margin-top: 14px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.content-title {
  margin: 12px 0 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-lg);
  font-weight: 700;
}

.content-desc {
  margin: 6px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  line-height: 1.65;
}

.content-preview {
  margin-top: 10px;
}

.kb-body {
  overflow-x: auto;
  margin: 0;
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

.content-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 6px;
  margin-top: 12px;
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

  .stat-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>