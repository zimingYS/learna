<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import ProjectCard from "../components/projects/ProjectCard.vue";
import ProjectListRow from "../components/projects/ProjectListRow.vue";
import ProjectFormDialog from "../components/projects/ProjectFormDialog.vue";
import ProjectGridSkeleton from "../components/projects/ProjectGridSkeleton.vue";
import ProjectsEmptyState from "../components/projects/ProjectsEmptyState.vue";
import {fetchProjects, type ProjectItem, type ProjectStatus} from "../api/projects";
import {fetchTaskSummaries} from "../api/planning";
import {describeError} from "../api/http";
import {useProjectsStore} from "../stores/projects";
import {
  groupProjects,
  PROJECT_SORT_OPTIONS,
  readProjectSortMode,
  readProjectViewMode,
  saveProjectSortMode,
  saveProjectViewMode,
  sortProjects,
  type ProjectSortMode,
  type ProjectViewMode,
} from "./projects/project-list-rules";
import {PROJECT_STATUS_LABELS, PROJECT_STATUS_OPTIONS} from "./projects/project-rules";

interface CardContext {
  state: "loading" | "ready" | "error";
  total: number;
  done: number;
  nextTitle?: string;
  nextMinutes: number | null;
}

const store = useProjectsStore();
const keyword = ref("");
const viewMode = ref<ProjectViewMode>(readProjectViewMode());
const sortMode = ref<ProjectSortMode>(readProjectSortMode());

const visibleItems = computed(() => {
  const query = keyword.value.trim().toLowerCase();
  if (query === "") {
    return store.items;
  }
  return store.items.filter((item) => {
    return item.name.toLowerCase().includes(query) || (item.description ?? "").toLowerCase().includes(query);
  });
});

const sortedItems = computed(() => sortProjects(visibleItems.value, sortMode.value));
const groups = computed(() => groupProjects(sortedItems.value));

const statusCounts = ref<Record<ProjectStatus, number | null>>({
  active: null,
  draft: null,
  paused: null,
  completed: null,
  archived: null,
});
const countsLoading = ref(true);

async function loadStatusCounts(): Promise<void> {
  countsLoading.value = true;
  const statuses = ["active", "draft", "paused", "completed", "archived"] as const;
  const results = await Promise.allSettled(
    statuses.map((status) => fetchProjects({status, page: 1, page_size: 1})),
  );
  const next = {...statusCounts.value};

  results.forEach((result, index) => {
    const status = statuses[index];
    if (result.status === "fulfilled") {
      next[status] = result.value.total;
    } else {
      next[status] = null;
    }
  });

  statusCounts.value = next;
  countsLoading.value = false;
}

watch(viewMode, (mode) => {
  saveProjectViewMode(mode);
});

watch(sortMode, (mode) => {
  saveProjectSortMode(mode);
});

const showCreate = ref(false);
const cardContext = ref<Record<string, CardContext>>({});
const cardContextError = ref("");

async function loadCardContext(): Promise<void> {
  const projects = store.items.filter((project) => project.status !== "archived");
  cardContextError.value = "";

  if (projects.length === 0) {
    cardContext.value = {};
    return;
  }

  const loading: Record<string, CardContext> = {};
  for (const project of projects) {
    loading[project.id] = {state: "loading", total: 0, done: 0, nextMinutes: null};
  }
  cardContext.value = loading;

  try {
    const data = await fetchTaskSummaries(projects.map((project) => project.id));
    const byProject = new Map(data.items.map((item) => [item.project_id, item]));
    const next: Record<string, CardContext> = {};

    for (const project of projects) {
      const item = byProject.get(project.id);
      next[project.id] = {
        state: "ready",
        total: item?.total ?? 0,
        done: item?.done ?? 0,
        nextTitle: item?.next_task?.title,
        nextMinutes: item?.next_task?.estimated_minutes ?? null,
      };
    }

    cardContext.value = next;
  } catch (cause: unknown) {
    cardContextError.value = describeError(cause);
    const failed: Record<string, CardContext> = {};
    for (const project of projects) {
      failed[project.id] = {state: "error", total: 0, done: 0, nextMinutes: null};
    }
    cardContext.value = failed;
  }
}

watch(
  () => store.items,
  () => {
    void loadCardContext();
  },
  {immediate: true},
);

async function handleToggleArchived(event: Event): Promise<void> {
  const target = event.target as HTMLInputElement;

  await store.setIncludeArchived(target.checked);
}

async function clearFilter(): Promise<void> {
  keyword.value = "";
  await store.setStatus("all");
}

function groupCountText(status: ProjectStatus): string {
  const count = statusCounts.value[status];
  if (count === null) {
    return countsLoading.value ? "统计中…" : "计数暂不可用";
  }
  return `共 ${count} 个`;
}

async function handleSaved(project: ProjectItem): Promise<void> {
  showCreate.value = false;

  // 新项目默认是 draft；当前筛选若只显示其他状态，创建后必须回到全部，避免"创建成功但看不见"
  keyword.value = "";
  if (store.status !== "all" && store.status !== project.status) {
    await store.setStatus("all");
  } else {
    await store.load();
  }
  await loadStatusCounts();
}

onMounted(() => {
  void store.load();
  void loadStatusCounts();
});
</script>

<template>
  <main class="projects-page">
    <div class="projects-container">
      <header class="page-header">
        <div class="header-copy">
          <h1>我的项目</h1>
          <p>管理你的学习目标与实践计划</p>

          <div class="status-summary" aria-label="项目状态统计">
            <div>
              <strong>{{ countsLoading ? "—" : statusCounts.active ?? "—" }}</strong>
              <span>进行中</span>
            </div>
            <div>
              <strong>{{ countsLoading ? "—" : statusCounts.draft ?? "—" }}</strong>
              <span>草稿</span>
            </div>
            <div>
              <strong>{{ countsLoading ? "—" : statusCounts.completed ?? "—" }}</strong>
              <span>已完成</span>
            </div>
          </div>
        </div>

        <div class="header-actions">
          <div class="view-toggle" role="group" aria-label="项目视图">
            <button
              :class="{'view-toggle__btn--active': viewMode === 'card'}"
              :aria-pressed="viewMode === 'card'"
              class="view-toggle__btn"
              type="button"
              @click="viewMode = 'card'"
            >
              卡片
            </button>
            <button
              :class="{'view-toggle__btn--active': viewMode === 'list'}"
              :aria-pressed="viewMode === 'list'"
              class="view-toggle__btn"
              type="button"
              @click="viewMode = 'list'"
            >
              列表
            </button>
          </div>

          <button class="create-btn" type="button" @click="showCreate = true">
            <span aria-hidden="true" class="plus-icon">+</span>
            新建项目
          </button>
        </div>
      </header>

      <section class="filter-bar" aria-label="项目筛选">
        <div class="status-tabs">
          <button
            v-for="option in PROJECT_STATUS_OPTIONS"
            :key="option.value"
            :class="{'tab--active': store.status === option.value}"
            class="tab"
            type="button"
            @click="store.setStatus(option.value)"
          >
            {{ option.label }}
          </button>
        </div>

        <input
          v-model="keyword"
          class="project-search"
          type="search"
          placeholder="搜索项目名称或描述"
          aria-label="搜索项目"
        >

        <label class="sort-field">
          <span>排序</span>
          <select v-model="sortMode" class="sort-select" aria-label="项目排序">
            <option v-for="option in PROJECT_SORT_OPTIONS" :key="option.value" :value="option.value">
              {{ option.label }}
            </option>
          </select>
        </label>

        <label v-if="store.status === 'all'" class="archive-toggle">
          <input
            :checked="store.includeArchived"
            type="checkbox"
            @change="handleToggleArchived"
          />
          包含已归档
        </label>
      </section>

      <p v-if="store.error" class="error-banner" role="alert">
        <span class="error-icon">!</span>
        <span>{{ store.error }}</span>
      </p>

      <p v-if="cardContextError" class="error-banner" role="alert">
        任务统计加载失败：{{ cardContextError }}
      </p>

      <p v-if="!store.loading && store.total > 0" class="result-summary">
        共 <strong>{{ store.total }}</strong> 个项目
      </p>

      <ProjectGridSkeleton v-if="store.loading && store.items.length === 0"/>

      <template v-else-if="store.items.length > 0 && visibleItems.length > 0">
        <section
          v-for="group in groups"
          :key="group.status"
          class="project-group"
        >
          <header class="group-head">
            <h2>{{ PROJECT_STATUS_LABELS[group.status] }}项目</h2>
            <span>{{ groupCountText(group.status) }}</span>
          </header>

          <div v-if="viewMode === 'card'" class="project-grid">
            <ProjectCard
              v-for="project in group.items"
              :key="project.id"
              :project="project"
              :context-state="cardContext[project.id]?.state ?? 'loading'"
              :task-total="cardContext[project.id]?.total ?? 0"
              :task-done="cardContext[project.id]?.done ?? 0"
              :next-task-title="cardContext[project.id]?.nextTitle"
              :next-task-minutes="cardContext[project.id]?.nextMinutes ?? null"
            />
          </div>

          <div v-else class="project-list">
            <ProjectListRow
              v-for="project in group.items"
              :key="project.id"
              :project="project"
              :context-state="cardContext[project.id]?.state ?? 'loading'"
              :task-total="cardContext[project.id]?.total ?? 0"
              :task-done="cardContext[project.id]?.done ?? 0"
              :next-task-title="cardContext[project.id]?.nextTitle"
              :next-task-minutes="cardContext[project.id]?.nextMinutes ?? null"
            />
          </div>
        </section>
      </template>

      <div v-else-if="keyword.trim() !== '' && store.items.length > 0" class="search-empty">
        <p>没有匹配的项目</p>
        <button class="clear-search" type="button" @click="keyword = ''">清除搜索</button>
      </div>

      <ProjectsEmptyState
        v-else
        :filtered="store.status !== 'all' || store.includeArchived"
        @create="showCreate = true"
        @reset="clearFilter"
      />

      <footer v-if="store.total > 0" class="pagination-footer">
        <span class="pagination-info">
          第 <strong>{{ store.page }}</strong> / {{ store.totalPages }} 页 · 每页 12 个
        </span>

        <nav class="pagination" aria-label="项目分页">
          <button
            :disabled="store.page <= 1 || store.loading"
            class="page-btn"
            type="button"
            @click="store.goToPage(store.page - 1)"
          >
            <span aria-hidden="true">‹</span>
            上一页
          </button>

          <button
            :disabled="store.page >= store.totalPages || store.loading"
            class="page-btn"
            type="button"
            @click="store.goToPage(store.page + 1)"
          >
            下一页
            <span aria-hidden="true">›</span>
          </button>
        </nav>
      </footer>
    </div>

    <ProjectFormDialog
      :open="showCreate"
      :project="null"
      @close="showCreate = false"
      @saved="handleSaved"
    />
  </main>
</template>

<style scoped>
.projects-page {
  min-height: 100%;
  color: var(--ink-1);
}

.projects-container {
  width: 100%;
  max-width: var(--page-width-l);
  margin: 0 auto;
}

/* ==================== 页头 ==================== */

.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 20px;

  margin-bottom: 22px;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 27px;
  font-weight: 720;
  letter-spacing: -0.7px;
}

.page-header p {
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 13.5px;
  line-height: 1.6;
}

.header-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
}

.status-summary {
  display: flex;
  flex-wrap: wrap;
  gap: 22px;
  margin-top: 14px;
}

.status-summary div {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.status-summary strong {
  color: var(--ink-1);
  font-size: 20px;
  font-weight: 720;
  line-height: 1.1;
}

.status-summary span {
  color: var(--ink-4);
  font-size: 11px;
}

.view-toggle {
  display: inline-flex;
  gap: 2px;

  padding: 3px;

  border: 1px solid var(--line);
  border-radius: var(--radius-pill);

  background: var(--surface);
}

.view-toggle__btn {
  padding: 5px 12px;

  border: 0;
  border-radius: var(--radius-pill);

  background: transparent;
  color: var(--ink-3);

  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.view-toggle__btn:hover {
  color: var(--brand-strong);
}

.view-toggle__btn--active {
  background: var(--brand-soft);
  color: var(--brand-strong);
}

.create-btn {
  display: inline-flex;
  flex-shrink: 0;
  min-height: 42px;
  align-items: center;
  gap: 8px;
  padding: 0 18px;

  border: none;
  border-radius: var(--radius-pill);

  background: var(--brand);
  box-shadow: 0 10px 22px -12px rgb(59 130 246 / 75%);
  color: #fff;

  font-size: 14px;
  font-weight: 600;
  cursor: pointer;

  transition: background-color 0.2s ease, transform 0.2s ease;
}

.create-btn:hover {
  background: var(--brand-strong);
  transform: translateY(-1px);
}

.create-btn:focus-visible,
.tab:focus-visible,
.page-btn:focus-visible,
.ghost-btn:focus-visible {
  outline: 2px solid var(--brand);
  outline-offset: 2px;
}

.plus-icon {
  font-size: 20px;
  font-weight: 400;
  line-height: 1;
}

/* ==================== 筛选 ==================== */

.filter-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 14px;

  padding: 7px 10px;
  margin-bottom: 20px;

  border: 1px solid var(--line);
  border-radius: var(--radius-pill);

  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.project-search {
  width: 260px;
  height: 40px;
  padding: 0 14px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  background: var(--surface);
  color: var(--ink-1);
  font: inherit;
}

.project-search:focus {
  border-color: var(--brand);
  box-shadow: 0 0 0 3px var(--brand-ring);
  outline: none;
}

.sort-field {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: var(--ink-4);
  font-size: 12px;
  white-space: nowrap;
}

.sort-select {
  height: 38px;
  padding: 0 30px 0 11px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  background: var(--surface);
  color: var(--ink-2);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}

.sort-select:focus {
  border-color: var(--brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--brand-ring);
}

.search-empty {
  padding: 60px 20px;
  border: 1px dashed var(--line-strong);
  border-radius: var(--radius-md);
  color: var(--ink-3);
  text-align: center;
}

.clear-search {
  padding: 7px 14px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  background: var(--surface);
  color: var(--brand-strong);
  cursor: pointer;
}

.status-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.tab {
  padding: 7px 14px;

  border: none;
  border-radius: var(--radius-pill);

  background: transparent;
  color: var(--ink-3);

  font-size: 13px;
  font-weight: 500;
  cursor: pointer;

  transition: background-color 0.18s ease, color 0.18s ease;
}

.tab:hover {
  background: var(--surface-muted);
  color: var(--brand);
}

.tab--active {
  background: var(--brand-soft);
  color: var(--brand);
  font-weight: 600;
}

.search-empty p { margin: 0 0 12px; }

.archive-toggle {
  display: inline-flex;
  align-items: center;
  gap: 7px;

  padding-right: 6px;

  color: var(--ink-3);
  font-size: 13px;
  cursor: pointer;
  user-select: none;
}

.archive-toggle input {
  width: 15px;
  height: 15px;
  accent-color: var(--brand);
  cursor: pointer;
}

/* ==================== 提示 ==================== */

.error-banner {
  display: flex;
  align-items: center;
  gap: 9px;

  padding: 11px 14px;
  margin: 0 0 18px;

  border: 1px solid var(--rose-line);
  border-radius: var(--radius-sm);

  background: var(--rose-soft);
  color: var(--rose-ink);

  font-size: 13px;
}

.error-icon {
  display: inline-flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;

  width: 16px;
  height: 16px;

  border-radius: 50%;

  background: var(--rose);
  color: #fff;

  font-size: 11px;
  font-weight: 700;
}

.result-summary {
  margin: 0 0 14px;
  color: var(--ink-3);
  font-size: 12.5px;
}

.result-summary strong {
  color: var(--brand);
}

/* ==================== 分组 ==================== */

.project-group {
  margin-bottom: 26px;
}

.project-group:last-of-type {
  margin-bottom: 0;
}

.group-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 10px;
}

.group-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 15px;
  font-weight: 680;
}

.group-head span {
  color: var(--ink-4);
  font-size: 11.5px;
}

/* ==================== 卡片 / 列表 ==================== */

.project-grid {
  display: grid;
  gap: 16px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

@media (max-width: 1080px) {
  .project-grid {
    grid-template-columns: 1fr;
  }
}

.project-list {
  overflow: hidden;

  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
  box-shadow: var(--shadow-xs);
}


/* ==================== 分页 ==================== */

.pagination-footer {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;

  padding-top: 22px;
  margin-top: 24px;

  border-top: 1px solid var(--line);
}

.pagination-info {
  color: var(--ink-3);
  font-size: 13px;
}

.pagination-info strong {
  color: var(--ink-2);
}

.pagination {
  display: flex;
  gap: 8px;
}

.page-btn {
  display: inline-flex;
  min-height: 36px;
  align-items: center;
  gap: 5px;
  padding: 0 14px;

  border: 1px solid var(--line-strong);
  border-radius: 8px;

  background: var(--surface);
  color: var(--ink-2);

  font-size: 13px;
  cursor: pointer;

  transition: background-color 0.18s ease, border-color 0.18s ease;
}

.page-btn:hover:not(:disabled) {
  border-color: var(--line-strong);
  background: var(--surface-muted);
}

.page-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

@media (max-width: 768px) {
  .projects-page {
    padding: 24px 18px 36px;
  }

  .page-header {
    flex-direction: column;
    align-items: stretch;
  }

  .header-actions {
    width: 100%;
    justify-content: space-between;
  }

  .create-btn {
    flex: 1;
    justify-content: center;
  }

}
</style>
