<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref, watch} from "vue";
import {useRoute} from "vue-router";
import {
  fetchContentAnalysis,
  fetchDashboard,
  fetchLifeAnalysis,
  fetchPlanAnalysis,
  fetchProjectAnalysis,
  fetchReviewLoad,
  type AnalyticsGranularity,
  type AnalyticsRangeQuery,
  type ContentAnalysisData,
  type DashboardData,
  type LifeAnalysisData,
  type PlanAnalysisData,
  type ProjectAnalysisData,
  type ReviewLoadData,
} from "../api/analytics";
import {describeError} from "../api/http";
import {fetchProjects, type ProjectItem} from "../api/projects";
import ContentPanel from "../components/report/ContentPanel.vue";
import DashboardPanel from "../components/report/DashboardPanel.vue";
import LifePanel from "../components/report/LifePanel.vue";
import PlanAnalysisPanel from "../components/report/PlanAnalysisPanel.vue";
import ProjectPanel from "../components/report/ProjectPanel.vue";
import ReviewLoadPanel from "../components/report/ReviewLoadPanel.vue";

const from = ref("");
const to = ref("");
const granularity = ref<AnalyticsGranularity>("day");
const route = useRoute();
const routeProjectId =
  typeof route.params.projectId === "string" ? route.params.projectId : "";
const projects = ref<ProjectItem[]>([]);
const selectedProjectId = ref(routeProjectId);

const isProjectView = computed(() => routeProjectId !== "");
const inProgressProjectCount = computed(
  () => projects.value.filter((project) => project.status === "active").length,
);

const dashboard = ref<DashboardData | null>(null);
const dashboardLoading = ref(false);
const projectData = ref<ProjectAnalysisData | null>(null);
const projectLoading = ref(false);
const contentData = ref<ContentAnalysisData | null>(null);
const contentLoading = ref(false);
const reviewLoad = ref<ReviewLoadData | null>(null);
const reviewLoading = ref(false);
const planData = ref<PlanAnalysisData | null>(null);
const planLoading = ref(false);
const lifeData = ref<LifeAnalysisData | null>(null);
const lifeLoading = ref(false);
const error = ref("");

onMounted(async () => {
  await Promise.all([
    loadProjects(),
    loadDashboard(),
    loadReviewLoad(),
    loadPlanAnalysis(),
    loadLifeAnalysis(),
    ...(routeProjectId !== "" ? [loadProject(routeProjectId), loadContent(routeProjectId)] : []),
  ]);
});

watch(selectedProjectId, async (id) => {
  if (id === "") {
    projectData.value = null;
    contentData.value = null;
    return;
  }
  await Promise.all([loadProject(id), loadContent(id)]);
});

function rangeQuery(includeGranularity = true): AnalyticsRangeQuery {
  return {
    from: from.value || undefined,
    to: to.value || undefined,
    granularity: includeGranularity ? granularity.value : undefined,
  };
}

async function loadProjects(): Promise<void> {
  try {
    const data = await fetchProjects({page: 1, page_size: 100});
    projects.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function loadDashboard(): Promise<void> {
  dashboardLoading.value = true;
  error.value = "";
  try {
    dashboard.value = await fetchDashboard(rangeQuery());
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    dashboardLoading.value = false;
  }
}

async function loadProject(id: string): Promise<void> {
  projectLoading.value = true;
  try {
    projectData.value = await fetchProjectAnalysis(id, rangeQuery());
  } catch (err: unknown) {
    error.value = describeError(err);
    projectData.value = null;
  } finally {
    projectLoading.value = false;
  }
}

async function loadContent(id: string): Promise<void> {
  contentLoading.value = true;
  try {
    contentData.value = await fetchContentAnalysis(id);
  } catch (err: unknown) {
    error.value = describeError(err);
    contentData.value = null;
  } finally {
    contentLoading.value = false;
  }
}

let rangeTimer: ReturnType<typeof setTimeout> | undefined;

watch([from, to, granularity], () => {
  if (rangeTimer !== undefined) {
    clearTimeout(rangeTimer);
  }
  rangeTimer = setTimeout(() => {
    void applyRange();
  }, 400);
});

onBeforeUnmount(() => {
  if (rangeTimer !== undefined) {
    clearTimeout(rangeTimer);
  }
});

async function applyRange(): Promise<void> {
  await Promise.all([loadDashboard(), loadReviewLoad(), loadPlanAnalysis(), loadLifeAnalysis()]);
  if (selectedProjectId.value !== "") {
    await loadProject(selectedProjectId.value);
  }
}

async function loadReviewLoad(): Promise<void> {
  reviewLoading.value = true;
  try {
    reviewLoad.value = await fetchReviewLoad();
  } catch (err: unknown) {
    error.value = describeError(err);
    reviewLoad.value = null;
  } finally {
    reviewLoading.value = false;
  }
}

async function loadPlanAnalysis(): Promise<void> {
  planLoading.value = true;
  try {
    planData.value = await fetchPlanAnalysis(rangeQuery());
  } catch (err: unknown) {
    error.value = describeError(err);
    planData.value = null;
  } finally {
    planLoading.value = false;
  }
}

async function loadLifeAnalysis(): Promise<void> {
  lifeLoading.value = true;
  try {
    lifeData.value = await fetchLifeAnalysis(rangeQuery(false));
  } catch (err: unknown) {
    error.value = describeError(err);
    lifeData.value = null;
  } finally {
    lifeLoading.value = false;
  }
}

function selectProject(id: string): void {
  selectedProjectId.value = id;
}
</script>

<template>
  <main class="reports-page">
    <div class="reports-container">
      <header class="page-header">
        <div>
          <h1 :class="{'page-title--compact': isProjectView}">{{ isProjectView ? "项目分析" : "数据分析" }}</h1>
          <p v-if="isProjectView">
            只读统计：当前项目的时间投入、任务与阶段进度、内容掌握分布与薄弱项。
            时区固定为 Asia/Shanghai；默认最近 7 天，最长 365 天。
          </p>
          <p v-else>
            只读统计：学习时长、按日 / 按周 / 按月趋势、项目投入与任务/阶段进度、内容掌握分布。
            时区固定为 Asia/Shanghai；默认最近 7 天，最长 365 天。
          </p>
        </div>
      </header>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>

      <section class="filter-bar">
        <label class="date-field">
          <span>开始</span>
          <input v-model="from" class="pf-input" type="date" :max="to || undefined">
        </label>
        <label class="date-field">
          <span>结束</span>
          <input v-model="to" class="pf-input" type="date" :min="from || undefined">
        </label>
        <label class="date-field">
          <span>粒度</span>
          <select v-model="granularity" class="pf-input">
            <option value="day">按日</option>
            <option value="week">按周</option>
            <option value="month">按月</option>
          </select>
        </label>
        <button class="pf-btn pf-btn--ghost" type="button" @click="applyRange">应用区间</button>
        <span class="filter-hint">留空则默认最近 7 天</span>
      </section>

      <DashboardPanel
        v-if="!isProjectView"
        :data="dashboard"
        :loading="dashboardLoading"
        :in-progress-count="inProgressProjectCount"
      />

      <div class="analysis-grid">
        <ProjectPanel
          :data="projectData"
          :loading="projectLoading"
          :projects="projects"
          :selected-id="selectedProjectId"
          :locked="isProjectView"
          @select="selectProject"
        />
        <ContentPanel
          :data="contentData"
          :loading="contentLoading"
          :projects="projects"
          :selected-id="selectedProjectId"
          :locked="isProjectView"
          @select="selectProject"
        />
      </div>

      <ReviewLoadPanel v-if="!isProjectView" :data="reviewLoad" :loading="reviewLoading"/>
      <PlanAnalysisPanel v-if="!isProjectView" :data="planData" :loading="planLoading"/>
      <LifePanel v-if="!isProjectView" :data="lifeData" :loading="lifeLoading"/>
    </div>
  </main>
</template>

<style scoped>
.reports-page {
  min-height: 100%;
  color: var(--ink-1);
}

.reports-container {
  display: flex;
  flex-direction: column;
  gap: 16px;

  width: 100%;
  max-width: var(--page-width-l);
  margin: 0 auto;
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
  max-width: 820px;
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.error-banner {
  margin: 0;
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
  align-items: flex-end;
  gap: 10px;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.date-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.date-field .pf-input {
  width: 160px;
}

.filter-hint {
  color: var(--ink-4);
  font-size: 11.5px;
}

.analysis-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
  align-items: start;
}

@media (max-width: 900px) {
  .analysis-grid {
    grid-template-columns: 1fr;
  }
}
</style>
