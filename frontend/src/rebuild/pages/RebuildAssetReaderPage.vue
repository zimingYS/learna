<script setup lang="ts">
import {computed, nextTick, onBeforeUnmount, onMounted, ref, watch} from "vue";
import {useRoute, useRouter} from "vue-router";
import {
  fetchContent,
  updateContent,
  type ContentDetailItem,
  type ContentType,
} from "../../api/contents";
import {describeError} from "../../api/http";
import {
  downloadResource,
  fetchCollectionProjects,
  fetchCollection,
  fetchNodeResources,
  fetchNodeTree,
  type KnowledgeCollection,
  type KnowledgeNode,
  type KnowledgeResource,
  type ProjectLinkItem,
  type ResourceType,
} from "../../api/knowledge";
import {CONTENT_TYPE_LABELS} from "../../views/contents/contents-rules";
import KnowledgeMarkdownView from "../components/KnowledgeMarkdownView.vue";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import {showLrToast} from "../components/lrToast";

const route = useRoute();
const router = useRouter();

const collectionId = computed(() => String(route.params.collectionId ?? ""));
const currentNodeId = computed(() => String(route.params.nodeId ?? ""));

const collection = ref<KnowledgeCollection | null>(null);
const tree = ref<KnowledgeNode[]>([]);
const content = ref<ContentDetailItem | null>(null);
const resources = ref<KnowledgeResource[]>([]);
const projectLinks = ref<ProjectLinkItem[]>([]);
const loading = ref(true);
const error = ref("");
const readingProgress = ref(0);
const fontSize = ref(17);
const scrollContainer = ref<HTMLElement | null>(null);

const editOpen = ref(false);
const editSaving = ref(false);
const editError = ref("");
const editForm = ref({
  title: "",
  description: "",
  body: "",
  body_format: "markdown" as "markdown" | "plain_text",
});

const resourceTypeLabels: Record<ResourceType, string> = {
  link: "链接",
  video: "视频",
  note: "笔记",
  file: "文件",
};

const currentNode = computed(() => findNode(tree.value, currentNodeId.value));
const outline = computed(() => flattenSections(tree.value));
const outlineIndex = computed(() => outline.value.findIndex((item) => item.id === currentNodeId.value));
const previousNode = computed(() => (outlineIndex.value > 0 ? outline.value[outlineIndex.value - 1] : null));
const nextNode = computed(() =>
  outlineIndex.value >= 0 && outlineIndex.value < outline.value.length - 1
    ? outline.value[outlineIndex.value + 1]
    : null,
);
const metaDescription = computed(() => {
  if (!content.value) return "";
  return `${CONTENT_TYPE_LABELS[content.value.content_type]} · 更新于 ${formatDate(content.value.updated_at)} · 阅读进度 ${readingProgress.value}%`;
});

function findNode(nodes: KnowledgeNode[], nodeId: string): KnowledgeNode | null {
  for (const node of nodes) {
    if (node.id === nodeId) return node;
    const child = findNode(node.children, nodeId);
    if (child) return child;
  }
  return null;
}

interface OutlineItem {
  id: string;
  title: string;
  depth: number;
}

function flattenSections(nodes: KnowledgeNode[], depth = 1): OutlineItem[] {
  const result: OutlineItem[] = [];
  for (const node of nodes) {
    if (node.node_kind === "section") {
      result.push({id: node.id, title: node.title, depth});
    }
    result.push(...flattenSections(node.children, depth + 1));
  }
  return result;
}

function formatDate(value: string): string {
  return new Date(value).toLocaleDateString("zh-CN");
}

function contentTypeLabel(type: ContentType): string {
  return CONTENT_TYPE_LABELS[type];
}

function progressKey(): string {
  return content.value ? `learna-reader-progress-${content.value.id}` : "";
}

function handleScroll(): void {
  const element = scrollContainer.value;
  if (!element) return;
  const max = element.scrollHeight - element.clientHeight;
  const percent = max > 0 ? Math.round((element.scrollTop / max) * 100) : 0;
  readingProgress.value = Math.min(100, Math.max(0, percent));
  if (progressKey()) localStorage.setItem(progressKey(), String(readingProgress.value));
}

async function restoreProgress(): Promise<void> {
  await nextTick();
  const element = scrollContainer.value;
  const key = progressKey();
  if (!element || !key) return;
  const saved = Number(localStorage.getItem(key) ?? 0);
  const max = element.scrollHeight - element.clientHeight;
  if (saved > 0 && max > 0) {
    element.scrollTop = (saved / 100) * max;
  }
  readingProgress.value = Math.min(100, Math.max(0, saved));
}

async function loadReader(): Promise<void> {
  loading.value = true;
  error.value = "";
  content.value = null;
  try {
    const [collectionData, treeData, links] = await Promise.all([
      fetchCollection(collectionId.value),
      fetchNodeTree(collectionId.value),
      fetchCollectionProjects(collectionId.value),
    ]);
    collection.value = collectionData;
    tree.value = treeData.items;
    projectLinks.value = links.items;
    const node = currentNode.value;
    if (!node?.content) {
      return;
    }
    const [contentData, resourceData] = await Promise.all([
      fetchContent(node.content.id),
      fetchNodeResources(node.id),
    ]);
    content.value = contentData;
    resources.value = resourceData.items;
    await restoreProgress();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function goBack(): void {
  void router.push({
    path: "/learning-assets",
    query: {collection: collectionId.value, node: currentNodeId.value},
  });
}

function goToNode(nodeId: string): void {
  void router.push({
    name: "learning-asset-reader",
    params: {collectionId: collectionId.value, nodeId},
  });
}

function changeFontSize(delta: number): void {
  fontSize.value = Math.min(22, Math.max(14, fontSize.value + delta));
  localStorage.setItem("learna-reader-font-size", String(fontSize.value));
}

function openEdit(): void {
  if (!content.value) return;
  editForm.value = {
    title: content.value.title,
    description: content.value.description ?? "",
    body: content.value.body ?? "",
    body_format: content.value.body_format,
  };
  editError.value = "";
  editOpen.value = true;
}

async function submitEdit(): Promise<void> {
  if (!content.value || editSaving.value) return;
  if (!editForm.value.title.trim()) {
    editError.value = "请输入文档标题";
    return;
  }
  editSaving.value = true;
  editError.value = "";
  try {
    await updateContent(content.value.id, {
      title: editForm.value.title.trim(),
      description: editForm.value.description.trim() || null,
      body: editForm.value.body.trim() || null,
      body_format: editForm.value.body_format,
    });
    showLrToast("学习文档已保存");
    editOpen.value = false;
    await loadReader();
  } catch (cause: unknown) {
    editError.value = describeError(cause);
  } finally {
    editSaving.value = false;
  }
}

async function downloadResourceFile(resource: KnowledgeResource): Promise<void> {
  try {
    await downloadResource(resource);
  } catch (cause: unknown) {
    showLrToast(describeError(cause));
  }
}

watch(
  () => route.params.nodeId,
  async () => {
    await loadReader();
  },
);

onMounted(async () => {
  fontSize.value = Number(localStorage.getItem("learna-reader-font-size") ?? 17);
  scrollContainer.value = document.querySelector(".lr-content");
  scrollContainer.value?.addEventListener("scroll", handleScroll, {passive: true});
  await loadReader();
});

onBeforeUnmount(() => {
  scrollContainer.value?.removeEventListener("scroll", handleScroll);
});
</script>

<template>
  <div class="lr-page reader-page">
    <LrPageHeader
      eyebrow="学习资产 / 阅读"
      :title="content?.title || currentNode?.title || '学习资产阅读'"
      :description="metaDescription"
    >
      <template #actions>
        <LrButton variant="ghost" @click="goBack">← 返回工作空间</LrButton>
        <LrButton variant="ghost" size="sm" @click="changeFontSize(-1)">A−</LrButton>
        <LrButton variant="ghost" size="sm" @click="changeFontSize(1)">A＋</LrButton>
        <LrButton v-if="content" variant="secondary" @click="openEdit">编辑文档</LrButton>
      </template>
    </LrPageHeader>

    <LrErrorState v-if="error" :message="error" @retry="loadReader"/>

    <div v-else-if="loading" class="reader-loading">
      <LrSkeleton :height="24" width="40%"/>
      <LrSkeleton :height="220" width="100%"/>
      <LrSkeleton :height="220" width="100%"/>
    </div>

    <LrEmptyState
      v-else-if="!currentNode"
      title="找不到这个学习小节"
      description="它可能已被删除或移动。"
    >
      <template #actions>
        <LrButton variant="primary" @click="goBack">返回知识库工作空间</LrButton>
      </template>
    </LrEmptyState>

    <LrEmptyState
      v-else-if="!content"
      title="这个小节还没有学习文档"
      :description="`${currentNode.title} 还没有正文，返回工作空间后可以创建或挂载学习文档。`"
    >
      <template #actions>
        <LrButton variant="primary" @click="goBack">返回工作空间创建文档</LrButton>
      </template>
    </LrEmptyState>

    <div v-else class="reader-grid">
      <aside class="reader-outline">
        <LrCard padding="lg">
          <div class="pane-head">
            <h2>文章目录</h2>
            <span>{{ outline.length }} 篇</span>
          </div>
          <LrEmptyState v-if="outline.length === 0" title="暂无其他小节" compact/>
          <ul v-else class="outline-list">
            <li v-for="item in outline" :key="item.id">
              <button
                :class="['outline-row', {'outline-row--active': item.id === currentNodeId}]"
                :style="{paddingLeft: `${(item.depth - 1) * 14 + 8}px`}"
                type="button"
                @click="goToNode(item.id)"
              >
                {{ item.title }}
              </button>
            </li>
          </ul>
        </LrCard>
      </aside>

      <main class="reader-main">
        <LrCard padding="lg">
          <div class="reading-meta">
            <LrBadge tone="info">{{ contentTypeLabel(content.content_type) }}</LrBadge>
            <span>{{ content.status === "active" ? "有效" : "已归档" }}</span>
            <span>阅读进度 {{ readingProgress }}%</span>
          </div>
          <div class="progress-track" aria-hidden="true">
            <span :style="{width: `${readingProgress}%`}"/>
          </div>
          <p v-if="content.description" class="reading-desc">{{ content.description }}</p>
          <article class="reading-article" :style="{fontSize: `${fontSize}px`}">
            <KnowledgeMarkdownView :source="content.body ?? ''" :format="content.body_format"/>
          </article>
          <nav class="reader-nav">
            <LrButton v-if="previousNode" variant="ghost" @click="goToNode(previousNode.id)">
              ← {{ previousNode.title }}
            </LrButton>
            <span v-else/>
            <LrButton v-if="nextNode" variant="secondary" @click="goToNode(nextNode.id)">
              {{ nextNode.title }} →
            </LrButton>
          </nav>
        </LrCard>
      </main>

      <aside class="reader-side">
        <LrCard padding="lg">
          <div class="pane-head">
            <h2>关联资料</h2>
            <span>{{ resources.length }} 份</span>
          </div>
          <LrEmptyState
            v-if="resources.length === 0"
            title="暂无资料"
            description="返回工作空间可添加 PDF、网页链接或笔记。"
            compact
          />
          <ul v-else class="side-resource-list">
            <li v-for="resource in resources" :key="resource.id">
              <div class="side-resource-head">
                <LrBadge tone="info">{{ resourceTypeLabels[resource.resource_type] }}</LrBadge>
                <strong>{{ resource.title }}</strong>
              </div>
              <p v-if="resource.file_name" class="side-muted">
                {{ resource.file_name }} · {{ Math.round((resource.size_bytes ?? 0) / 1024) }} KB
              </p>
              <p v-if="resource.description" class="side-muted">{{ resource.description }}</p>
              <a
                v-if="resource.url"
                :href="resource.url"
                target="_blank"
                rel="noopener noreferrer"
                class="side-link"
              >
                {{ resource.url }}
              </a>
              <LrButton
                v-if="resource.resource_type === 'file'"
                variant="ghost"
                size="sm"
                @click="downloadResourceFile(resource)"
              >
                下载
              </LrButton>
            </li>
          </ul>

          <div class="pane-head pane-head--spaced">
            <h2>使用该内容的项目</h2>
            <span>{{ projectLinks.length }} 个</span>
          </div>
          <LrEmptyState
            v-if="projectLinks.length === 0"
            title="尚未关联项目"
            description="返回工作空间后可将知识库关联到项目。"
            compact
          />
          <ul v-else class="project-list">
            <li v-for="link in projectLinks" :key="link.project_id">
              <span>{{ link.project_name }}</span>
              <LrBadge tone="success">已关联</LrBadge>
            </li>
          </ul>

          <div class="pane-head pane-head--spaced">
            <h2>内容信息</h2>
          </div>
          <dl class="info-list">
            <div><dt>内容类型</dt><dd>{{ contentTypeLabel(content.content_type) }}</dd></div>
            <div><dt>个人掌握情况</dt><dd>尚未评价</dd></div>
            <div><dt>所属知识库</dt><dd>{{ collection?.name ?? "—" }}</dd></div>
            <div><dt>更新时间</dt><dd>{{ formatDate(content.updated_at) }}</dd></div>
          </dl>
        </LrCard>
      </aside>
    </div>

    <LrDialog
      :open="editOpen"
      title="编辑学习文档"
      description="保存后会立即刷新阅读视图。"
      width="640px"
      :prevent-close="editSaving"
      confirm-label="保存文档"
      @close="editOpen = false"
      @confirm="submitEdit"
    >
      <div class="form-stack">
        <LrInput id="reader-edit-title" v-model="editForm.title" label="文档标题" required/>
        <label class="lr-field">
          <span class="lr-field__label">说明</span>
          <textarea v-model="editForm.description" class="reader-textarea" rows="2"/>
        </label>
        <label class="lr-field">
          <span class="lr-field__label">正文</span>
          <textarea v-model="editForm.body" class="reader-textarea" rows="14"/>
        </label>
        <LrSelect
          id="reader-edit-format"
          :model-value="editForm.body_format"
          label="正文格式"
          :options="[{value: 'markdown', label: 'Markdown'}, {value: 'plain_text', label: '纯文本'}]"
          @update="editForm.body_format = $event as 'markdown' | 'plain_text'"
        />
        <p v-if="editError" class="form-error" role="alert">{{ editError }}</p>
      </div>
    </LrDialog>
  </div>
</template>

<style scoped>
.reader-page {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.reader-loading {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.reader-grid {
  display: grid;
  grid-template-columns: 220px minmax(0, 1fr) 300px;
  align-items: start;
  gap: 16px;
}

.reader-outline,
.reader-side {
  position: sticky;
  top: 12px;
}

.pane-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 10px;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.pane-head--spaced {
  margin-top: 16px;
}

.pane-head h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.pane-head span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.outline-list {
  display: flex;
  flex-direction: column;
  gap: 1px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.outline-row {
  width: 100%;
  padding: 7px 8px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  text-align: left;
  cursor: pointer;
}

.outline-row:hover {
  background: var(--lr-surface-muted);
}

.outline-row--active {
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-weight: 600;
}

.reading-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.progress-track {
  overflow: hidden;
  height: 3px;
  margin-top: 10px;
  border-radius: 999px;
  background: var(--lr-surface-muted);
}

.progress-track span {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--lr-brand);
  transition: width 0.15s ease;
}

.reading-desc {
  margin: 14px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  line-height: 1.7;
}

.reading-article {
  margin-top: 16px;
  color: var(--lr-ink);
}

.reader-nav {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-top: 24px;
  padding-top: 14px;
  border-top: 1px solid var(--lr-border-soft);
}

.side-resource-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.side-resource-list li {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 9px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
}

.side-resource-head {
  display: flex;
  align-items: center;
  gap: 6px;
}

.side-resource-head strong {
  overflow: hidden;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.side-muted {
  margin: 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
  line-height: 1.5;
}

.side-link {
  overflow: hidden;
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.project-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.project-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  padding: 7px 2px;
  border-bottom: 1px solid var(--lr-border-soft);
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
}

.info-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 0;
}

.info-list div {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  padding: 6px 0;
  border-bottom: 1px solid var(--lr-border-soft);
}

.info-list dt {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.info-list dd {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
}

.form-stack {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.reader-textarea {
  width: 100%;
  padding: 9px 10px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-base);
  resize: vertical;
}

.reader-textarea:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.form-error {
  margin: 0;
  color: var(--lr-danger);
  font-size: var(--lr-text-sm);
}

@media (max-width: 1180px) {
  .reader-grid {
    grid-template-columns: 220px minmax(0, 1fr);
  }

  .reader-side {
    position: static;
    grid-column: 1 / -1;
  }
}

@media (max-width: 900px) {
  .reader-grid {
    grid-template-columns: 1fr;
  }

  .reader-outline {
    position: static;
    order: 2;
  }

  .reader-main {
    order: 1;
  }

  .reader-side {
    order: 3;
  }
}
</style>