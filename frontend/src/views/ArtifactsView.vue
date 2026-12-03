<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useRoute} from "vue-router";
import {
  fetchArtifact,
  fetchArtifacts,
  type ArtifactDetail,
  type ArtifactSummary,
  type ArtifactType,
} from "../api/artifact";
import {describeError} from "../api/http";
import {fetchProjects, type ProjectItem} from "../api/projects";
import ArtifactContentsDialog from "../components/artifact/ArtifactContentsDialog.vue";
import ArtifactDetailPanel from "../components/artifact/ArtifactDetailPanel.vue";
import ArtifactFormDialog from "../components/artifact/ArtifactFormDialog.vue";
import ArtifactListPanel from "../components/artifact/ArtifactListPanel.vue";
import LoadMoreBar from "../components/ui/LoadMoreBar.vue";
import ProjectSectionTabs from "../components/projects/ProjectSectionTabs.vue";
import {ARTIFACT_TYPE_OPTIONS} from "./artifact/artifact-rules";

const route = useRoute();
const projectId =
  typeof route.params.projectId === "string" ? route.params.projectId : "";
const sectionTabs = [
  {label: "练习", to: `/projects/${projectId}/practice`},
  {label: "成果", to: `/projects/${projectId}/artifacts`},
];
const items = ref<ArtifactSummary[]>([]);
const total = ref(0);
const loading = ref(false);
const loadingMore = ref(false);
const page = ref(1);
const pageSize = 50;
const error = ref("");

const projects = ref<ProjectItem[]>([]);
const projectNames = computed(() => {
  const map: Record<string, string> = {};
  projects.value.forEach((project) => {
    map[project.id] = project.name;
  });
  return map;
});
const projectFilter = ref("");
const typeFilter = ref<ArtifactType | "">("");
const keyword = ref("");

const selectedId = ref<string | null>(null);
const selected = ref<ArtifactDetail | null>(null);
const detailLoading = ref(false);

const formOpen = ref(false);
const editing = ref<ArtifactDetail | null>(null);
const contentsOpen = ref(false);

onMounted(async () => {
  projectFilter.value = projectId;
  await Promise.all([loadProjects(), loadList()]);
});

async function loadProjects(): Promise<void> {
  try {
    const data = await fetchProjects({page: 1, page_size: 100});
    projects.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function loadList(reset = true): Promise<void> {
  loading.value = true;
  error.value = "";
  if (reset) page.value = 1;
  try {
    const data = await fetchArtifacts({
      page: page.value,
      page_size: pageSize,
      project_id: projectFilter.value || undefined,
      artifact_type: typeFilter.value === "" ? undefined : typeFilter.value,
      keyword: keyword.value.trim() || undefined,
    });
    items.value = reset ? data.items : [...items.value, ...data.items];
    total.value = data.total;

    // 主从布局默认选中第一条，避免右侧长期停留在“请选择”的大块空白。
    if (data.items.length > 0 && !items.value.some((item) => item.id === selectedId.value)) {
      await select(items.value[0].id);
    } else if (items.value.length === 0) {
      selectedId.value = null;
      selected.value = null;
    }
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

async function loadMore(): Promise<void> {
  if (loading.value || loadingMore.value || items.value.length >= total.value) return;
  loadingMore.value = true;
  page.value += 1;
  try {
    await loadList(false);
  } finally {
    loadingMore.value = false;
  }
}

async function select(id: string): Promise<void> {
  selectedId.value = id;
  await loadDetail(id);
}

async function loadDetail(id: string): Promise<void> {
  detailLoading.value = true;
  try {
    selected.value = await fetchArtifact(id);
  } catch (err: unknown) {
    error.value = describeError(err);
    selected.value = null;
  } finally {
    detailLoading.value = false;
  }
}

function openCreate(): void {
  editing.value = null;
  formOpen.value = true;
}

function openEdit(): void {
  editing.value = selected.value;
  formOpen.value = true;
}

function openContents(): void {
  if (selected.value !== null) {
    contentsOpen.value = true;
  }
}

async function onSaved(): Promise<void> {
  formOpen.value = false;
  await loadList();
  if (selectedId.value !== null) {
    await loadDetail(selectedId.value);
  }
}

async function onContentsSaved(): Promise<void> {
  contentsOpen.value = false;
  if (selectedId.value !== null) {
    await loadDetail(selectedId.value);
  }
  await loadList();
}

async function onDeleted(): Promise<void> {
  selectedId.value = null;
  selected.value = null;
  await loadList();
}

async function applyFilters(): Promise<void> {
  await loadList();
}

function clearFilters(): void {
  projectFilter.value = "";
  typeFilter.value = "";
  keyword.value = "";
  void loadList();
}
</script>

<template>
  <main class="artifacts-page">
    <div class="artifacts-container">
      <ProjectSectionTabs v-if="projectId" :items="sectionTabs"/>
      <header class="page-header">
        <div>
          <h1 :class="{'page-title--compact': projectId !== ''}">{{ projectId ? "项目成果" : "全部成果" }}</h1>
          <p>
            把做出来的东西存下来：Git 仓库、Commit、PR、演示链接、文档或作品地址。
            成果必须归属项目，可关联多个技能点；附件支持上传、下载与删除。
          </p>
        </div>
      </header>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>

      <section class="filter-bar">
        <select v-if="projectId === ''" v-model="projectFilter" class="pf-input filter-select">
          <option value="">全部项目</option>
          <option v-for="project in projects" :key="project.id" :value="project.id">
            {{ project.name }}
          </option>
        </select>
        <select v-model="typeFilter" class="pf-input filter-select">
          <option value="">全部类型</option>
          <option v-for="item in ARTIFACT_TYPE_OPTIONS" :key="item.value" :value="item.value">
            {{ item.label }}
          </option>
        </select>
        <input
          v-model="keyword"
          class="pf-input filter-keyword"
          placeholder="搜索成果标题"
          maxlength="100"
          @keyup.enter="applyFilters"
        >
        <button class="pf-btn pf-btn--ghost" type="button" @click="applyFilters">筛选</button>
        <button class="pf-btn pf-btn--ghost" type="button" @click="clearFilters">重置</button>
      </section>

      <div class="artifacts-body">
        <ArtifactListPanel
          :items="items"
          :total="total"
          :loading="loading"
          :selected-id="selectedId"
          :show-project="projectId === ''"
          :project-names="projectNames"
          @select="select"
          @create="openCreate"
        />
        <ArtifactDetailPanel
          :artifact="selected"
          :loading="detailLoading"
          @edit="openEdit"
          @edit-contents="openContents"
          @deleted="onDeleted"
        />
      </div>

      <LoadMoreBar
        :loaded="items.length"
        :total="total"
        :loading="loadingMore"
        @load="loadMore"
      />
    </div>

    <ArtifactFormDialog
      :open="formOpen"
      :artifact="editing"
      @close="formOpen = false"
      @saved="onSaved"
    />

    <ArtifactContentsDialog
      :open="contentsOpen"
      :artifact="selected"
      @close="contentsOpen = false"
      @saved="onContentsSaved"
    />
  </main>
</template>

<style scoped>
.artifacts-page {
  min-height: 100%;
  color: var(--ink-1);
}

.artifacts-container {
  width: 100%;
  max-width: var(--page-width-l);
  margin: 0 auto;
}

.page-header {
  margin-bottom: 18px;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 28px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.page-header h1.page-title--compact {
  font-size: 20px;
  letter-spacing: 0;
}

.page-header p {
  max-width: 780px;
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.error-banner {
  margin: 0 0 14px;
  padding: 10px 14px;
  border: 1px solid var(--rose-line-soft);
  border-radius: var(--radius-md);
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.filter-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-bottom: 14px;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.filter-select {
  width: 160px;
}

.filter-keyword {
  flex: 1;
  min-width: 180px;
}

.artifacts-body {
  display: grid;
  grid-template-columns: minmax(300px, 0.95fr) minmax(0, 1.45fr);
  gap: 16px;
  align-items: start;
}

@media (max-width: 900px) {
  .artifacts-body {
    grid-template-columns: 1fr;
  }
}
</style>
