<script setup lang="ts">
import {confirmAction} from "../../lib/confirm";
import {computed, onMounted, ref, watch} from "vue";
import {RouterLink, useRoute} from "vue-router";
import {
  attachContent,
  detachContent,
  fetchContent,
  fetchContents,
  fetchProjectContents,
  type ContentDetailItem,
  type ContentItem,
  type ContentType,
  type ProjectContentItem,
  type ProjectContentStatus,
  updateProjectContent,
} from "../../api/contents";
import {describeError} from "../../api/http";
import ContentFormDialog from "../../components/contents/ContentFormDialog.vue";
import EmptyState from "../../components/ui/EmptyState.vue";
import LoadMoreBar from "../../components/ui/LoadMoreBar.vue";
import ModalDialog from "../../components/ui/ModalDialog.vue";
import {formatDateTime} from "../../lib/datetime";
import {
  CONTENT_TYPE_LABELS,
  CONTENT_TYPE_OPTIONS,
  MASTERY_LEVEL_LABELS,
  PROJECT_STATUS_LABELS,
} from "../contents/contents-rules";
import {sessionStartPath} from "../sessions/session-start";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));

const links = ref<ProjectContentItem[]>([]);
const linksTotal = ref(0);
const linksPage = ref(1);
const linksPageSize = 50;
const loadingMore = ref(false);
const contents = ref<ContentItem[]>([]);
const contentLoadFailed = ref(false);
const loading = ref(true);
const error = ref("");
const notice = ref("");

const selectedLinkId = ref("");
const selectedDetail = ref<ContentDetailItem | null>(null);
const detailLoading = ref(false);

const keyword = ref("");
const contentTypeFilter = ref<ContentType | "">("");
const contentStatusFilter = ref<ProjectContentStatus | "">("");

const attachOpen = ref(false);
const attachKeyword = ref("");
const attachingId = ref("");
const createOpen = ref(false);

const contentById = computed(() => {
  const map = new Map<string, ContentItem>();
  contents.value.forEach((item) => map.set(item.id, item));
  return map;
});

const linkedIds = computed(() => new Set(links.value.map((item) => item.content_id)));
const availableContents = computed(() => {
  const query = attachKeyword.value.trim().toLowerCase();
  return contents.value.filter(
    (item) =>
      !linkedIds.value.has(item.id) &&
      (query === "" || item.title.toLowerCase().includes(query)),
  );
});

const selectedLink = computed(
  () => links.value.find((item) => item.id === selectedLinkId.value) ?? null,
);

const visibleLinks = computed(() =>
  links.value.filter((link) => {
    const content = contentById.value.get(link.content_id);
    if (contentTypeFilter.value !== "" && content?.content_type !== contentTypeFilter.value) {
      return false;
    }
    if (contentStatusFilter.value !== "" && link.current_status !== contentStatusFilter.value) {
      return false;
    }
    const query = keyword.value.trim().toLowerCase();
    if (query !== "") {
      const title = content?.title?.toLowerCase() ?? titleOf(link).toLowerCase();
      const description = content?.description?.toLowerCase() ?? "";
      if (!title.includes(query) && !description.includes(query)) {
        return false;
      }
    }
    return true;
  }),
);

const groups = computed(() =>
  CONTENT_TYPE_OPTIONS.map((option) => ({
    ...option,
    items: links.value.filter(
      (link) => contentById.value.get(link.content_id)?.content_type === option.value,
    ),
    count: links.value.filter(
      (link) => contentById.value.get(link.content_id)?.content_type === option.value,
    ).length,
  })).filter((group) => group.count > 0),
);

const stats = computed(() => {
  const achieved = links.value.filter((link) => link.current_status === "achieved").length;
  const learning = links.value.filter(
    (link) =>
      link.current_status === "not_started" ||
      link.current_status === "learning" ||
      link.current_status === "reviewing",
  ).length;
  return {total: linksTotal.value, achieved, learning};
});

const selectedContent = computed(() =>
  selectedLink.value ? contentById.value.get(selectedLink.value.content_id) ?? null : null,
);

const startTo = computed(() => {
  if (!selectedLink.value) return "#";
  const content = selectedContent.value;
  return sessionStartPath({
    projectId: projectId.value,
    contentIds: [selectedLink.value.content_id],
    activityType: "theory",
    title: content?.title ?? titleOf(selectedLink.value),
  });
});

const statusOptions: {value: Exclude<ProjectContentStatus, "achieved">; label: string}[] = [
  {value: "not_started", label: "未开始"},
  {value: "learning", label: "学习中"},
  {value: "reviewing", label: "复习中"},
  {value: "waived", label: "已豁免"},
];

watch(
  visibleLinks,
  (items) => {
    if (items.length === 0) {
      selectedLinkId.value = "";
      selectedDetail.value = null;
      return;
    }
    if (!items.some((item) => item.id === selectedLinkId.value)) {
      void select(items[0].id);
    }
  },
  {immediate: true},
);

onMounted(() => {
  void load();
});

async function load(reset = true): Promise<void> {
  loading.value = true;
  error.value = "";
  contentLoadFailed.value = false;
  if (reset) linksPage.value = 1;

  try {
    const [linkData, contentData] = await Promise.all([
      fetchProjectContents({
        project_id: projectId.value,
        page: linksPage.value,
        page_size: linksPageSize,
      }),
      fetchContents({page: 1, page_size: 100}),
    ]);
    links.value = reset ? linkData.items : [...links.value, ...linkData.items];
    linksTotal.value = linkData.total;
    contents.value = contentData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
    contentLoadFailed.value = true;
    if (reset) {
      links.value = [];
      linksTotal.value = 0;
    }
  } finally {
    loading.value = false;
  }
}

async function loadMore(): Promise<void> {
  if (loading.value || loadingMore.value || links.value.length >= linksTotal.value) return;
  loadingMore.value = true;
  linksPage.value += 1;
  try {
    const data = await fetchProjectContents({
      project_id: projectId.value,
      page: linksPage.value,
      page_size: linksPageSize,
    });
    links.value = [...links.value, ...data.items];
    linksTotal.value = data.total;
  } catch (cause: unknown) {
    linksPage.value -= 1;
    error.value = describeError(cause);
  } finally {
    loadingMore.value = false;
  }
}

async function select(linkId: string): Promise<void> {
  selectedLinkId.value = linkId;
  const link = links.value.find((item) => item.id === linkId);
  if (!link) {
    selectedDetail.value = null;
    return;
  }

  detailLoading.value = true;
  try {
    selectedDetail.value = await fetchContent(link.content_id);
  } catch {
    selectedDetail.value = null;
  } finally {
    detailLoading.value = false;
  }
}

async function updateLink(
  id: string,
  patch: Parameters<typeof updateProjectContent>[1],
): Promise<void> {
  error.value = "";
  try {
    await updateProjectContent(id, patch);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

function updateStatus(id: string, value: string): void {
  void updateLink(id, {
    current_status: value as Exclude<ProjectContentStatus, "achieved">,
  });
}

async function detach(id: string, title: string): Promise<void> {
  if (!await confirmAction({title: "解除关联", message: `解除“${title}”与当前项目的关联？不会删除全局内容资产。`, tone: "danger"})) {
    return;
  }
  try {
    await detachContent(id);
    notice.value = "已解除项目关联，全局内容仍保留";
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function attach(item: ContentItem): Promise<void> {
  if (attachingId.value !== "") return;
  attachingId.value = item.id;
  try {
    await attachContent({
      project_id: projectId.value,
      content_id: item.id,
      priority: 3,
    });
    notice.value = `已添加「${item.title}」`;
    attachOpen.value = false;
    attachKeyword.value = "";
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    attachingId.value = "";
  }
}

async function onContentCreated(): Promise<void> {
  createOpen.value = false;
  notice.value = "内容已创建，可从「添加已有内容」加入当前项目";
  await load();
}

function titleOf(link: ProjectContentItem): string {
  const content = contentById.value.get(link.content_id);
  if (content) return content.title;
  return contentLoadFailed.value ? "内容信息暂不可用" : "（内容已归档或不可访问）";
}

function typeOf(link: ProjectContentItem): string {
  const content = contentById.value.get(link.content_id);
  return content ? CONTENT_TYPE_LABELS[content.content_type] : "内容";
}

function targetLabel(level: number | null): string {
  return level === null ? "未设置" : (MASTERY_LEVEL_LABELS[level] ?? `L${level}`);
}
</script>

<template>
  <main class="project-contents-page">
    <header class="page-header">
      <div>
        <h1 class="page-title--compact">项目学习内容</h1>
        <p>
          按知识体系组织当前项目要学的内容。状态、目标和优先级属于当前项目；正文与标签属于全局知识资产。
        </p>
      </div>
      <div class="header-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="attachOpen = true">
          添加已有内容
        </button>
        <button class="pf-btn pf-btn--primary" type="button" @click="createOpen = true">
          新建内容
        </button>
      </div>
    </header>

    <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice">{{ notice }}</p>

    <section class="stats-row" aria-label="内容概览">
      <article class="stat-card">
        <span>全部内容</span>
        <strong>{{ stats.total }}</strong>
        <p>当前项目关联</p>
      </article>
      <article class="stat-card stat-card--green">
        <span>已掌握</span>
        <strong>{{ stats.achieved }}</strong>
        <p>已达成学习目标</p>
      </article>
      <article class="stat-card stat-card--amber">
        <span>待学习</span>
        <strong>{{ stats.learning }}</strong>
        <p>未开始 / 学习中 / 复习中</p>
      </article>
    </section>

    <div class="knowledge-workspace">
      <aside class="knowledge-tree panel">
        <header class="panel-head">
          <div>
            <h2>知识体系</h2>
            <p>按内容类型组织</p>
          </div>
        </header>

        <button
          :class="['tree-root', {'tree-root--active': contentTypeFilter === ''}]"
          type="button"
          @click="contentTypeFilter = ''"
        >
          <span>当前项目</span>
          <strong>{{ links.length }}</strong>
        </button>

        <div v-for="group in groups" :key="group.value" class="tree-group">
          <button
            :class="['tree-group-head', {'tree-group-head--active': contentTypeFilter === group.value}]"
            type="button"
            @click="contentTypeFilter = group.value"
          >
            <span>{{ group.label }}</span>
            <strong>{{ group.count }}</strong>
          </button>
          <ul class="tree-items">
            <li v-for="link in group.items" :key="link.id">
              <button
                :class="['tree-item', {'tree-item--active': link.id === selectedLinkId}]"
                type="button"
                @click="select(link.id)"
              >
                <span class="tree-item-title">{{ titleOf(link) }}</span>
                <span :class="['tree-item-status', `tree-item-status--${link.current_status}`]">
                  {{ PROJECT_STATUS_LABELS[link.current_status] }}
                </span>
              </button>
            </li>
          </ul>
        </div>

        <p v-if="!loading && links.length === 0" class="tree-empty">还没有关联学习内容。</p>
      </aside>

      <section class="content-list-panel panel">
        <header class="panel-head">
          <div>
            <h2>内容列表</h2>
            <p>{{ visibleLinks.length }} / {{ links.length }} 项</p>
          </div>
        </header>

        <div class="content-filters">
          <input
            v-model="keyword"
            class="pf-input"
            type="search"
            placeholder="搜索内容标题或说明"
            aria-label="搜索内容"
          >
          <select v-model="contentStatusFilter" class="pf-input" aria-label="按学习状态筛选">
            <option value="">全部状态</option>
            <option v-for="option in statusOptions" :key="option.value" :value="option.value">
              {{ option.label }}
            </option>
            <option value="achieved">已掌握</option>
          </select>
        </div>

        <p v-if="loading" class="panel-state">加载中…</p>

        <EmptyState
          v-else-if="links.length === 0"
          title="还没有项目学习内容"
          description="从知识库添加已有内容，或新建一份内容后加入当前项目。"
          icon="book"
          compact
        >
          <template #actions>
            <button class="pf-btn pf-btn--ghost" type="button" @click="attachOpen = true">
              添加已有内容
            </button>
            <button class="pf-btn pf-btn--primary" type="button" @click="createOpen = true">
              新建内容
            </button>
          </template>
        </EmptyState>

        <p v-else-if="visibleLinks.length === 0" class="panel-state">当前筛选下没有内容。</p>

        <ul v-else class="content-list">
          <li v-for="link in visibleLinks" :key="link.id">
            <button
              :class="['content-card', {'content-card--active': link.id === selectedLinkId}]"
              type="button"
              @click="select(link.id)"
            >
              <span class="content-card-top">
                <strong>{{ titleOf(link) }}</strong>
                <span :class="['status-chip', `status-chip--${link.current_status}`]">
                  {{ PROJECT_STATUS_LABELS[link.current_status] }}
                </span>
              </span>
              <span class="content-card-meta">
                {{ typeOf(link) }}
                <span aria-hidden="true">·</span>
                目标 {{ targetLabel(link.target_mastery_level) }}
                <span aria-hidden="true">·</span>
                优先级 P{{ link.priority }}
              </span>
            </button>
          </li>
        </ul>

        <LoadMoreBar
          :loaded="links.length"
          :total="linksTotal"
          :loading="loadingMore"
          @load="loadMore"
        />
      </section>

      <aside v-if="selectedLink" class="content-detail panel">
        <header class="detail-head">
          <div>
            <span class="detail-type">{{ typeOf(selectedLink) }}</span>
            <h2>{{ titleOf(selectedLink) }}</h2>
          </div>
          <RouterLink
            class="asset-link"
            :to="{path: '/knowledge', query: {selected: selectedLink.content_id}}"
          >
            全局资产 →
          </RouterLink>
        </header>

        <p v-if="detailLoading" class="panel-state">正在读取内容详情…</p>

        <template v-else>
          <p class="detail-desc">{{ selectedContent?.description || "暂无说明。" }}</p>

          <dl class="detail-grid">
            <div class="detail-field">
              <dt>学习状态</dt>
              <dd>
                <select
                  :value="selectedLink.current_status"
                  @change="updateStatus(selectedLink.id, ($event.target as HTMLSelectElement).value)"
                >
                  <option v-for="option in statusOptions" :key="option.value" :value="option.value">
                    {{ option.label }}
                  </option>
                  <option value="achieved" disabled>已掌握（由评价流程写入）</option>
                </select>
              </dd>
            </div>
            <div class="detail-field">
              <dt>目标等级</dt>
              <dd>
                <select
                  :value="selectedLink.target_mastery_level ?? ''"
                  @change="updateLink(selectedLink.id, {target_mastery_level: Number(($event.target as HTMLSelectElement).value)})"
                >
                  <option value="" disabled>未设置</option>
                  <option v-for="level in 5" :key="level" :value="level - 1">
                    {{ MASTERY_LEVEL_LABELS[level - 1] }}
                  </option>
                </select>
              </dd>
            </div>
            <div class="detail-field">
              <dt>优先级</dt>
              <dd>
                <select
                  :value="selectedLink.priority"
                  @change="updateLink(selectedLink.id, {priority: Number(($event.target as HTMLSelectElement).value)})"
                >
                  <option v-for="priority in 5" :key="priority" :value="priority">P{{ priority }}</option>
                </select>
              </dd>
            </div>
            <div class="detail-field">
              <dt>最近更新</dt>
              <dd>{{ selectedContent ? formatDateTime(selectedContent.updated_at) : "—" }}</dd>
            </div>
          </dl>

          <div v-if="selectedDetail?.body" class="detail-body">
            <h3>正文预览</h3>
            <pre>{{ selectedDetail.body }}</pre>
          </div>

          <div class="detail-actions">
            <RouterLink class="pf-btn pf-btn--primary" :to="startTo">开始学习</RouterLink>
            <button
              class="pf-btn pf-btn--danger"
              type="button"
              @click="detach(selectedLink.id, titleOf(selectedLink))"
            >
              解除关联
            </button>
          </div>
        </template>
      </aside>
    </div>

    <ContentFormDialog
      :open="createOpen"
      :content="null"
      @close="createOpen = false"
      @saved="onContentCreated"
    />

    <ModalDialog
      :open="attachOpen"
      title="添加已有内容"
      description="从全局知识库选择内容加入当前项目，不会复制正文。"
      @close="attachOpen = false"
    >
      <div class="attach-dialog">
        <input
          v-model="attachKeyword"
          class="pf-input"
          type="search"
          placeholder="搜索可添加的内容"
          aria-label="搜索可添加内容"
        >
        <p v-if="availableContents.length === 0" class="panel-state">
          没有可添加的内容。请先在知识库新建内容。
        </p>
        <ul v-else class="attach-list">
          <li v-for="item in availableContents" :key="item.id">
            <div>
              <strong>{{ item.title }}</strong>
              <span>{{ CONTENT_TYPE_LABELS[item.content_type] }}</span>
            </div>
            <button
              class="pf-btn pf-btn--ghost"
              type="button"
              :disabled="attachingId !== ''"
              @click="attach(item)"
            >
              {{ attachingId === item.id ? "添加中…" : "添加" }}
            </button>
          </li>
        </ul>
      </div>
    </ModalDialog>
  </main>
</template>

<style scoped>
.project-contents-page {
  display: flex;
  flex-direction: column;
  gap: 16px;

  width: 100%;
  max-width: var(--page-width-l);
  margin: 0 auto;
}

.page-header {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 14px;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 20px;
  font-weight: 700;
}

.page-header p {
  max-width: 72ch;
  margin: 7px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.6;
}

.header-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.stats-row {
  display: grid;
  gap: 10px;
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

.stat-card {
  padding: 14px 16px;
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  background: var(--surface);
}

.stat-card span {
  color: var(--ink-4);
  font-size: 11.5px;
}

.stat-card strong {
  display: block;
  margin-top: 6px;
  color: var(--brand-strong);
  font-size: 24px;
  font-weight: 720;
}

.stat-card p {
  margin: 3px 0 0;
  color: var(--ink-3);
  font-size: 11px;
}

.stat-card--green strong {
  color: var(--green-ink);
}

.stat-card--amber strong {
  color: var(--amber-ink);
}

.knowledge-workspace {
  display: grid;
  align-items: start;
  gap: 16px;
  grid-template-columns: 248px minmax(0, 1fr) 340px;
}

.panel {
  padding: 16px 18px;
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  background: var(--surface);
}

.panel-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 12px;
}

.panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 15px;
  font-weight: 680;
}

.panel-head p {
  margin: 3px 0 0;
  color: var(--ink-4);
  font-size: 11px;
}

.panel-state {
  padding: 18px 0;
  margin: 0;
  color: var(--ink-3);
  font-size: 12.5px;
  text-align: center;
}

.tree-root,
.tree-group-head,
.tree-item {
  display: flex;
  width: 100%;
  align-items: center;
  justify-content: space-between;
  gap: 8px;

  border: 0;
  border-radius: 7px;

  background: transparent;
  color: var(--ink-2);

  font: inherit;
  text-align: left;
  cursor: pointer;
}

.tree-root {
  min-height: 38px;
  padding: 0 9px;

  background: var(--surface-muted);
  font-size: 13px;
  font-weight: 650;
}

.tree-root--active {
  background: var(--brand-soft);
  color: var(--brand-strong);
}

.tree-root strong,
.tree-group-head strong {
  color: var(--ink-4);
  font-size: 11px;
  font-weight: 600;
}

.tree-group {
  margin-top: 7px;
}

.tree-group-head {
  min-height: 32px;
  padding: 0 9px;
  color: var(--ink-3);
  font-size: 12px;
  font-weight: 600;
}

.tree-group-head--active {
  color: var(--brand-strong);
}

.tree-items {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0 0 0 6px;
  margin: 2px 0 0 8px;
  border-left: 1px solid var(--line);
  list-style: none;
}

.tree-item {
  min-height: 30px;
  padding: 0 7px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.tree-item:hover,
.tree-item--active {
  background: var(--surface-muted);
  color: var(--ink-1);
}

.tree-item--active {
  font-weight: 650;
}

.tree-item-title {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.tree-item-status {
  flex-shrink: 0;
  color: var(--ink-4);
  font-size: 10px;
}

.tree-item-status--achieved {
  color: var(--green-ink);
}

.tree-item-status--learning,
.tree-item-status--reviewing {
  color: var(--brand-strong);
}

.tree-empty {
  padding: 14px 8px;
  margin: 0;
  color: var(--ink-4);
  font-size: 11.5px;
}

.content-filters {
  display: flex;
  gap: 8px;
  margin-bottom: 10px;
}

.content-filters .pf-input {
  min-width: 0;
  flex: 1;
  height: 36px;
  font-size: 12px;
}

.content-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.content-card {
  display: flex;
  width: 100%;
  flex-direction: column;
  gap: 5px;

  padding: 11px 13px;

  border: 1px solid var(--line);
  border-radius: var(--radius-md);

  background: var(--surface);
  text-align: left;
  cursor: pointer;
}

.content-card:hover {
  border-color: var(--brand-line);
  background: var(--surface-muted);
}

.content-card--active {
  border-color: var(--brand);
  background: var(--brand-soft);
}

.content-card-top {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 8px;
}

.content-card-top strong {
  overflow: hidden;
  color: var(--ink-1);
  font-size: 13px;
  font-weight: 650;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.status-chip {
  flex-shrink: 0;
  padding: 2px 7px;
  border-radius: var(--radius-pill);

  background: var(--surface-muted);
  color: var(--ink-3);

  font-size: 10px;
  font-weight: 600;
}

.status-chip--achieved {
  background: var(--green-soft);
  color: var(--green-ink);
}

.status-chip--learning,
.status-chip--reviewing {
  background: var(--brand-soft);
  color: var(--brand-strong);
}

.status-chip--waived {
  background: var(--amber-soft);
  color: var(--amber-ink);
}

.content-card-meta {
  color: var(--ink-4);
  font-size: 10.5px;
}

.detail-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.detail-type {
  color: var(--brand-strong);
  font-size: 10.5px;
  font-weight: 650;
}

.detail-head h2 {
  margin: 4px 0 0;
  color: var(--ink-1);
  font-size: 17px;
  font-weight: 680;
  line-height: 1.4;
}

.asset-link {
  flex-shrink: 0;
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 600;
  text-decoration: none;
}

.detail-desc {
  margin: 14px 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.detail-grid {
  display: grid;
  gap: 10px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  margin: 0;
}

.detail-field {
  padding: 9px 10px;
  border-radius: var(--radius-control);
  background: var(--surface-muted);
}

.detail-field dt {
  color: var(--ink-4);
  font-size: 10.5px;
}

.detail-field dd {
  margin: 5px 0 0;
  color: var(--ink-2);
  font-size: 11.5px;
}

.detail-field select {
  width: 100%;
  min-height: 30px;
  padding: 0 6px;
  border: 1px solid var(--line-strong);
  border-radius: 6px;
  background: var(--surface);
  color: var(--ink-2);
  font: inherit;
}

.detail-body {
  margin-top: 14px;
}

.detail-body h3 {
  margin: 0 0 6px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.detail-body pre {
  overflow: auto;
  max-height: 140px;
  padding: 10px;
  margin: 0;

  border: 1px solid var(--line);
  border-radius: var(--radius-control);

  background: var(--surface-muted);
  color: var(--ink-2);

  font-family: inherit;
  font-size: 11.5px;
  line-height: 1.6;
  white-space: pre-wrap;
}

.detail-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 16px;
}

.attach-dialog {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.attach-list {
  display: flex;
  max-height: 360px;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 0;
  overflow-y: auto;
  list-style: none;
}

.attach-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 8px 10px;
  border-radius: var(--radius-control);
}

.attach-list li:hover {
  background: var(--surface-muted);
}

.attach-list strong {
  display: block;
  color: var(--ink-1);
  font-size: 12.5px;
}

.attach-list span {
  display: block;
  margin-top: 2px;
  color: var(--ink-4);
  font-size: 10.5px;
}

.pf-btn--danger {
  border-color: var(--rose-line);
  background: var(--rose-soft);
  color: var(--rose-ink);
}

@media (max-width: 1240px) {
  .knowledge-workspace {
    grid-template-columns: 220px minmax(0, 1fr);
  }

  .content-detail {
    grid-column: 1 / -1;
  }
}

@media (max-width: 860px) {
  .stats-row {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }

  .stat-card {
    padding: 11px 12px;
  }

  .stat-card strong {
    font-size: 20px;
  }

  .stat-card p {
    display: none;
  }

  .knowledge-workspace {
    grid-template-columns: 1fr;
  }

  .content-detail {
    grid-column: auto;
  }

  .detail-grid {
    grid-template-columns: 1fr;
  }
}
</style>
