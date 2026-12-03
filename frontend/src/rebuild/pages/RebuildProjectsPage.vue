<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import {RouterLink, useRoute} from "vue-router";
import {fetchReviewLoad, type ReviewLoadItem} from "../../api/analytics";
import {fetchTaskSummaries, type TaskSummaryItem} from "../../api/planning";
import {fetchProjects, createProject, type ProjectItem, type ProjectStatus, type ProjectType} from "../../api/projects";
import {fetchProposals} from "../../api/proposals";
import {describeError} from "../../api/http";
import {formatDateTime} from "../../lib/datetime";
import {PROJECT_STATUS_LABELS, PROJECT_TYPE_LABELS} from "../../views/projects/project-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";

const route = useRoute();
const projects = ref<ProjectItem[]>([]);
const summaries = ref<Record<string, TaskSummaryItem>>({});
const reviewLoad = ref<ReviewLoadItem[]>([]);
const draftCounts = ref<Record<string, number>>({});
const loading = ref(true);
const error = ref("");
const statusFilter = ref<"all" | ProjectStatus>("all");
const search = ref(typeof route.query.q === "string" ? route.query.q : "");
const createOpen = ref(false);
const createError = ref("");
const creating = ref(false);
const form = ref({name: "", description: "", project_type: "study" as ProjectType, importance_level: "3"});

const statusOptions: {value: "all" | ProjectStatus; label: string}[] = [
  {value: "all", label: "全部"},
  {value: "active", label: "进行中"},
  {value: "draft", label: "草稿"},
  {value: "paused", label: "已暂停"},
  {value: "completed", label: "已完成"},
  {value: "archived", label: "已归档"},
];

const typeOptions = Object.entries(PROJECT_TYPE_LABELS).map(([value, label]) => ({value, label}));

watch(
  () => route.query.q,
  (value) => {
    if (typeof value === "string") search.value = value;
  },
);

const visibleProjects = computed(() => {
  const query = search.value.trim().toLowerCase();
  return projects.value.filter((project) => {
    if (statusFilter.value !== "all" && project.status !== statusFilter.value) return false;
    if (query === "") return true;
    return project.name.toLowerCase().includes(query) || (project.description ?? "").toLowerCase().includes(query);
  });
});

const statusCounts = computed(() => {
  const counts: Record<string, number> = {all: projects.value.length};
  projects.value.forEach((project) => {
    counts[project.status] = (counts[project.status] ?? 0) + 1;
  });
  return counts;
});

function reviewCounts(projectId: string): {due: number; overdue: number} {
  const items = reviewLoad.value.filter((item) => item.project_id === projectId);
  return {
    due: items.filter((item) => !item.overdue && item.days_until === 0).length,
    overdue: items.filter((item) => item.overdue).length,
  };
}

function summaryOf(projectId: string): TaskSummaryItem | undefined {
  return summaries.value[projectId];
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchProjects({page: 1, page_size: 100, include_archived: true});
    projects.value = data.items;

    const ids = data.items.map((item) => item.id);
    const [summaryResult, loadResult, ...proposalResults] = await Promise.all([
      ids.length > 0 ? fetchTaskSummaries(ids) : Promise.resolve({items: []}),
      fetchReviewLoad(),
      ...ids.map((id) => fetchProposals({project_id: id, status: "pending", page_size: 1})),
    ]);
    summaries.value = Object.fromEntries(summaryResult.items.map((item) => [item.project_id, item]));
    reviewLoad.value = loadResult.items;
    draftCounts.value = Object.fromEntries(ids.map((id, index) => [id, proposalResults[index]?.total ?? 0]));
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function openCreate(): void {
  createError.value = "";
  form.value = {name: "", description: "", project_type: "study", importance_level: "3"};
  createOpen.value = true;
}

async function submitCreate(): Promise<void> {
  if (form.value.name.trim() === "") {
    createError.value = "请输入项目名称";
    return;
  }
  creating.value = true;
  createError.value = "";
  try {
    await createProject({
      name: form.value.name.trim(),
      description: form.value.description.trim() || undefined,
      project_type: form.value.project_type,
      importance_level: Number(form.value.importance_level),
    });
    createOpen.value = false;
    await load();
  } catch (cause: unknown) {
    createError.value = describeError(cause);
  } finally {
    creating.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <LrPageHeader eyebrow="项目" title="项目" description="每个项目独立拥有目标、阶段、任务、掌握度和复习队列。">
      <template #actions>
        <LrButton variant="primary" @click="openCreate">+ 新建项目</LrButton>
      </template>
    </LrPageHeader>

    <div class="project-toolbar">
      <div class="status-tabs" role="tablist" aria-label="项目状态筛选">
        <button
          v-for="option in statusOptions"
          :key="option.value"
          :class="['status-tab', {'status-tab--active': statusFilter === option.value}]"
          type="button"
          role="tab"
          :aria-selected="statusFilter === option.value"
          @click="statusFilter = option.value"
        >
          {{ option.label }}
          <span>{{ statusCounts[option.value] ?? 0 }}</span>
        </button>
      </div>
      <input v-model="search" class="project-search" type="search" placeholder="搜索项目名称或描述" aria-label="搜索项目">
    </div>

    <LrErrorState v-if="error" :message="error" @retry="load"/>

    <div v-if="loading" class="project-grid">
      <LrCard v-for="index in 4" :key="index" padding="lg">
        <div class="project-skeleton">
          <LrSkeleton :height="18" width="45%"/>
          <LrSkeleton :height="12" width="72%"/>
          <LrSkeleton :height="12" width="56%"/>
          <LrSkeleton :height="30" width="100%" />
        </div>
      </LrCard>
    </div>

    <LrEmptyState
      v-else-if="visibleProjects.length === 0"
      :title="projects.length === 0 ? '还没有学习项目' : '当前筛选下没有项目'"
      :description="projects.length === 0 ? '先建一个项目作为学习容器，再拆出目标和任务。' : '换个状态或清除搜索。'"
    >
      <template #actions>
        <LrButton variant="primary" @click="openCreate">新建项目</LrButton>
      </template>
    </LrEmptyState>

    <div v-else class="project-grid">
      <LrCard v-for="project in visibleProjects" :key="project.id" padding="lg" class="project-card">
        <div class="project-card__head">
          <div>
            <h2>{{ project.name }}</h2>
            <p>{{ PROJECT_TYPE_LABELS[project.project_type] }} · {{ PROJECT_STATUS_LABELS[project.status] }}</p>
          </div>
          <LrBadge :tone="project.status === 'active' ? 'success' : project.status === 'paused' ? 'warning' : 'neutral'">
            {{ PROJECT_STATUS_LABELS[project.status] }}
          </LrBadge>
        </div>

        <p class="project-description">{{ project.description || "暂无项目目标描述。" }}</p>

        <div class="project-metrics">
          <span><strong>{{ summaryOf(project.id)?.done ?? 0 }}/{{ summaryOf(project.id)?.total ?? 0 }}</strong> 任务</span>
          <span><strong>{{ reviewCounts(project.id).due }}</strong> 到期复习</span>
          <span><strong>{{ reviewCounts(project.id).overdue }}</strong> 逾期</span>
          <span><strong>{{ draftCounts[project.id] ?? 0 }}</strong> AI 草案</span>
        </div>

        <div class="project-next">
          <span class="lr-caption">下一步</span>
          <strong>{{ summaryOf(project.id)?.next_task?.title ?? "尚未安排下一步任务" }}</strong>
        </div>

        <div class="project-card__foot">
          <span class="lr-caption">
            截止：{{ project.deadline_at ? formatDateTime(project.deadline_at) : "未设置" }}
          </span>
          <RouterLink class="lr-link" :to="`/projects/${project.id}`">进入项目 →</RouterLink>
        </div>
      </LrCard>
    </div>

    <LrDialog
      :open="createOpen"
      title="新建项目"
      description="先建立项目，之后在项目内配置目标与阶段。"
      confirm-label="创建项目"
      :prevent-close="creating"
      @close="createOpen = false"
      @confirm="submitCreate"
    >
      <div class="create-form">
        <LrInput id="create-project-name" v-model="form.name" label="项目名称" required placeholder="例如：考研数学"/>
        <label class="lr-field">
          <span class="lr-field__label">项目类型</span>
          <select v-model="form.project_type" class="lr-select">
            <option v-for="option in typeOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
          </select>
        </label>
        <label class="lr-field">
          <span class="lr-field__label">重要程度</span>
          <select v-model="form.importance_level" class="lr-select">
            <option v-for="level in 5" :key="level" :value="String(level)">I{{ level }}</option>
          </select>
        </label>
        <label class="lr-field">
          <span class="lr-field__label">项目目标描述</span>
          <textarea v-model="form.description" class="lr-textarea" rows="3" placeholder="写下这个项目要达成的结果"/>
        </label>
        <p v-if="createError" class="create-error" role="alert">{{ createError }}</p>
      </div>
    </LrDialog>
  </div>
</template>

<style scoped>
.project-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.status-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
  padding: 4px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
}

.status-tab {
  display: inline-flex;
  min-height: 32px;
  align-items: center;
  gap: 6px;
  padding: 0 10px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--lr-ink-secondary);
  font-size: 12px;
  cursor: pointer;
}

.status-tab span {
  color: var(--lr-ink-tertiary);
  font-size: 10px;
}

.status-tab--active {
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
}

.project-search {
  width: min(280px, 100%);
  min-height: 38px;
  padding: 0 11px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font-size: 12.5px;
}

.project-search:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.project-grid {
  display: grid;
  gap: 16px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.project-card__head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.project-card h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: 16px;
  font-weight: 500;
}

.project-card__head p {
  margin: 3px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: 11px;
}

.project-description {
  min-height: 38px;
  margin: 14px 0;
  color: var(--lr-ink-secondary);
  font-size: 12.5px;
  line-height: 1.6;
}

.project-metrics {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  padding: 10px 0;
  border-top: 1px dashed var(--lr-border-soft);
  border-bottom: 1px dashed var(--lr-border-soft);
}

.project-metrics span {
  display: flex;
  flex-direction: column;
  gap: 1px;
  color: var(--lr-ink-tertiary);
  font-size: 10.5px;
}

.project-metrics strong {
  color: var(--lr-ink);
  font-size: 15px;
  font-weight: 500;
}

.project-next {
  display: flex;
  flex-direction: column;
  gap: 3px;
  margin-top: 11px;
}

.project-next strong {
  overflow: hidden;
  color: var(--lr-ink);
  font-size: 12.5px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.project-card__foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-top: 14px;
}

.project-skeleton {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.create-form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.lr-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.lr-field__label {
  color: var(--lr-ink-secondary);
  font-size: 11.5px;
}

.lr-select,
.lr-textarea {
  width: 100%;
  min-height: 40px;
  padding: 0 10px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: 13px;
}

.lr-textarea {
  padding: 9px 10px;
  resize: vertical;
}

.lr-select:focus,
.lr-textarea:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.create-error {
  margin: 0;
  color: var(--lr-danger);
  font-size: 12px;
}

@media (max-width: 1000px) {
  .project-grid {
    grid-template-columns: 1fr;
  }
}
</style>
