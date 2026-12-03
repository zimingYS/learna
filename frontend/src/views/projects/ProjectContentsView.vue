<script setup lang="ts">
import {confirmAction} from "../../lib/confirm";
import {computed, onMounted, ref} from "vue";
import {useRoute} from "vue-router";
import {
  attachContent,
  createContent,
  detachContent,
  fetchContents,
  fetchProjectContents,
  type ContentItem,
  type ContentType,
  type ProjectContentItem,
  type ProjectContentStatus,
  updateProjectContent,
} from "../../api/contents";
import {describeError} from "../../api/http";
import LoadMoreBar from "../../components/ui/LoadMoreBar.vue";
import {CONTENT_TYPE_LABELS, CONTENT_TYPE_OPTIONS} from "../contents/contents-rules";
import {PROJECT_STATUS_LABELS} from "../contents/contents-rules";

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

const addContentId = ref("");
const newTitle = ref("");
const newType = ref<ContentType>("knowledge_point");
const creating = ref(false);

const filteredLinks = computed(() =>
  links.value.filter((link) => {
    const content = contentById.value.get(link.content_id);
    if (contentTypeFilter.value !== "" && content?.content_type !== contentTypeFilter.value) {
      return false;
    }
    if (contentStatusFilter.value !== "" && link.current_status !== contentStatusFilter.value) {
      return false;
    }
    return true;
  }),
);

const linkedIds = computed(() => new Set(links.value.map((item) => item.content_id)));
const availableContents = computed(() =>
  contents.value.filter((item) => !linkedIds.value.has(item.id)),
);
const contentTypeFilter = ref("");
const contentStatusFilter = ref("");
const contentById = computed(() => {
  const map = new Map<string, ContentItem>();
  contents.value.forEach((item) => map.set(item.id, item));
  return map;
});

const statusOptions: {value: Exclude<ProjectContentStatus, "achieved">; label: string}[] = [
  {value: "not_started", label: "未开始"},
  {value: "learning", label: "学习中"},
  {value: "reviewing", label: "复习中"},
  {value: "waived", label: "已豁免"},
];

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

onMounted(load);

async function attachExisting(): Promise<void> {
  if (addContentId.value === "") {
    error.value = "请选择要关联的内容";
    return;
  }
  error.value = "";
  try {
    await attachContent({
      project_id: projectId.value,
      content_id: addContentId.value,
      priority: 3,
    });
    addContentId.value = "";
    notice.value = "内容已关联到当前项目";
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function createAndAttach(): Promise<void> {
  const title = newTitle.value.trim();
  if (title === "") {
    error.value = "请输入内容标题";
    return;
  }
  creating.value = true;
  error.value = "";
  try {
    const created = await createContent({
      title,
      content_type: newType.value,
    });
    await attachContent({
      project_id: projectId.value,
      content_id: created.item.id,
      priority: 3,
    });
    newTitle.value = "";
    notice.value = "内容已创建并关联到当前项目";
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    creating.value = false;
  }
}

async function updateLink(id: string, patch: Parameters<typeof updateProjectContent>[1]): Promise<void> {
  error.value = "";
  try {
    await updateProjectContent(id, patch);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function detach(id: string, title: string): Promise<void> {
  if (!await confirmAction({title: "删除确认", message: `解除“${title}”与当前项目的关联？不会删除全局内容资产。`, tone: "danger"})) {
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

function updateStatus(id: string, value: string): void {
  void updateLink(id, {
    current_status: value as Exclude<ProjectContentStatus, "achieved">,
  });
}

function titleOf(link: ProjectContentItem): string {
  const content = contentById.value.get(link.content_id);
  if (content) return content.title;
  return contentLoadFailed.value ? "内容信息暂不可用" : "（内容已归档或不可访问）";
}
</script>

<template>
  <main class="project-contents-page">
    <header class="page-header">
      <h1 class="page-title--compact">项目学习内容</h1>
      <p>
        这里维护当前项目的学习要求；正文与标签属于全局知识资产，修改正文会影响其他引用项目。
      </p>
    </header>

    <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice">{{ notice }}</p>

    <section class="panel">
      <h2>添加内容</h2>
      <div class="add-grid">
        <label class="field">
          <span>从知识库关联</span>
          <select v-model="addContentId" class="pf-input">
            <option value="">选择已有内容</option>
            <option v-for="item in availableContents" :key="item.id" :value="item.id">
              {{ item.title }}
            </option>
          </select>
        </label>
        <button class="pf-btn pf-btn--ghost" type="button" @click="attachExisting">
          关联已有内容
        </button>

        <label class="field">
          <span>新建内容标题</span>
          <input v-model="newTitle" class="pf-input" maxlength="200" type="text">
        </label>
        <label class="field">
          <span>内容类型</span>
          <select v-model="newType" class="pf-input">
            <option v-for="item in CONTENT_TYPE_OPTIONS" :key="item.value" :value="item.value">
              {{ item.label }}
            </option>
          </select>
        </label>
        <button class="pf-btn pf-btn--primary" :disabled="creating" type="button" @click="createAndAttach">
          {{ creating ? "创建中…" : "新建并关联" }}
        </button>
      </div>
    </section>

    <section class="panel">
      <div class="content-filters">
        <label>
          类型
          <select v-model="contentTypeFilter" class="pf-input">
            <option value="">全部类型</option>
            <option v-for="item in CONTENT_TYPE_OPTIONS" :key="item.value" :value="item.value">
              {{ item.label }}
            </option>
          </select>
        </label>
        <label>
          状态
          <select v-model="contentStatusFilter" class="pf-input">
            <option value="">全部状态</option>
            <option v-for="item in statusOptions" :key="item.value" :value="item.value">
              {{ item.label }}
            </option>
            <option value="achieved">已达标</option>
          </select>
        </label>
      </div>

      <div class="list-head">
        <h2>本项目内容</h2>
        <span>共 {{ linksTotal }} 项</span>
      </div>

      <p v-if="loading" class="state">加载中…</p>
      <p v-else-if="links.length === 0" class="state">这个项目还没有关联学习内容。</p>
      <p v-else-if="filteredLinks.length === 0" class="state">当前筛选条件下没有内容。</p>

      <ul v-else class="content-list">
        <li v-for="link in filteredLinks" :key="link.id" class="content-row">
          <div class="content-main">
            <strong>{{ titleOf(link) }}</strong>
            <span class="meta">
              {{ contentById.get(link.content_id)?.content_type
                ? CONTENT_TYPE_LABELS[contentById.get(link.content_id)!.content_type]
                : "内容" }}
              <span aria-hidden="true">·</span>
              {{ PROJECT_STATUS_LABELS[link.current_status] }}
            </span>
          </div>

          <label class="inline-field">
            <span>目标等级</span>
            <select
              :value="link.target_mastery_level ?? ''"
              @change="updateLink(link.id, {target_mastery_level: Number(($event.target as HTMLSelectElement).value)})"
            >
              <option value="" disabled>未设置</option>
              <option v-for="level in 5" :key="level" :value="level - 1">L{{ level - 1 }}</option>
            </select>
          </label>

          <label class="inline-field">
            <span>状态</span>
            <select
              :value="link.current_status"
              @change="updateStatus(link.id, ($event.target as HTMLSelectElement).value)"
            >
              <option v-for="item in statusOptions" :key="item.value" :value="item.value">
                {{ item.label }}
              </option>
            </select>
          </label>

          <label class="inline-field">
            <span>优先级</span>
            <select
              :value="link.priority"
              @change="updateLink(link.id, {priority: Number(($event.target as HTMLSelectElement).value)})"
            >
              <option v-for="priority in 5" :key="priority" :value="priority">{{ priority }}</option>
            </select>
          </label>

          <RouterLink class="asset-link" :to="{path: '/knowledge', query: {q: titleOf(link)}}">
            查看全局资产
          </RouterLink>
          <button class="detach-btn" type="button" @click="detach(link.id, titleOf(link))">
            解除关联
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
  </main>
</template>

<style scoped>
.project-contents-page {
  max-width: var(--page-width-m);
  margin: 0 auto;
}

.page-header h1 {
  margin: 0 0 7px;
  color: var(--ink-1);
  font-size: 25px;
  font-weight: 720;
}

.page-header h1.page-title--compact {
  font-size: 20px;
}

.page-header p {
  margin: 0 0 18px;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.panel {
  padding: 18px 20px;
  margin-bottom: 16px;
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.panel h2 {
  margin: 0 0 12px;
  color: var(--ink-1);
  font-size: 15px;
  font-weight: 650;
}

.add-grid {
  display: grid;
  align-items: end;
  gap: 10px;
  grid-template-columns: minmax(0, 1.4fr) auto minmax(0, 1.4fr) minmax(0, 0.8fr) auto;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.content-filters {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-bottom: 12px;
}

.content-filters label {
  display: flex;
  align-items: center;
  gap: 7px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.content-filters .pf-input {
  width: auto;
  min-width: 120px;
}

.list-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 10px;
}

.list-head h2 {
  margin: 0;
}

.list-head span {
  color: var(--ink-4);
  font-size: 12px;
}

.state {
  color: var(--ink-3);
  font-size: 13px;
}

.content-list {
  display: grid;
  gap: 0;
  padding: 0;
  margin: 0;
  list-style: none;
}

.content-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  padding: 12px 0;
  border-top: 1px solid var(--line);
}

.content-main {
  min-width: 200px;
  flex: 1;
}

.content-main strong {
  display: block;
  color: var(--ink-1);
  font-size: 13px;
}

.meta {
  display: block;
  margin-top: 4px;
  color: var(--ink-4);
  font-size: 11px;
}

.inline-field {
  display: flex;
  align-items: center;
  gap: 5px;
  color: var(--ink-4);
  font-size: 11px;
}

.inline-field select {
  height: 30px;
  padding: 0 6px;
  border: 1px solid var(--line);
  border-radius: 7px;
  background: var(--surface-muted);
  font-size: 11.5px;
}

.asset-link {
  color: var(--brand);
  font-size: 11.5px;
  text-decoration: none;
}

.detach-btn {
  border: none;
  background: transparent;
  color: var(--ink-4);
  font-size: 11.5px;
  cursor: pointer;
}

.detach-btn:hover {
  color: var(--rose);
}

.error-banner {
  padding: 9px 12px;
  margin: 0 0 14px;
  border: 1px solid var(--rose-line-soft);
  border-radius: var(--radius-sm);
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.notice {
  margin: 0 0 14px;
  color: var(--success-ink);
  font-size: 12.5px;
}

@media (max-width: 900px) {
  .add-grid {
    grid-template-columns: 1fr;
  }
}
</style>
