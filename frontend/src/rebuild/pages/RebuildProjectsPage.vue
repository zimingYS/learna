<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import {RouterLink, useRoute, useRouter} from "vue-router";
import {fetchReviewLoad, type ReviewLoadItem} from "../../api/analytics";
import {fetchTaskSummaries, fetchTasks, fetchRoadmaps, fetchStages, type TaskItem, type TaskSummaryItem} from "../../api/planning";
import {fetchAssessments, type MasteryAssessmentItem} from "../../api/mastery";
import {fetchSessions, type SessionItem} from "../../api/sessions";
import {fetchProjects, createProject, type DeadlineType, type ProjectItem, type ProjectStatus, type ProjectType} from "../../api/projects";
import {fetchProposals, type ProposalItem} from "../../api/proposals";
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
const router = useRouter();
const projects = ref<ProjectItem[]>([]);
const summaries = ref<Record<string, TaskSummaryItem>>({});
const currentStageNames = ref<Record<string, string>>({});
const reviewLoad = ref<ReviewLoadItem[]>([]);
const draftCounts = ref<Record<string, number>>({});
const loading = ref(true);
const error = ref("");
const statusFilter = ref<"all" | ProjectStatus>("all");
const search = ref(typeof route.query.q === "string" ? route.query.q : "");
const sortBy = ref<"updated" | "importance" | "name">("updated");
const viewMode = ref<"card" | "list">("card");
const activitySessions = ref<SessionItem[]>([]);
const activityAssessments = ref<MasteryAssessmentItem[]>([]);
const activityTasks = ref<TaskItem[]>([]);
const activityProposals = ref<ProposalItem[]>([]);
const createOpen = ref(false);
const createError = ref("");
const creating = ref(false);
const form = ref({
  name: "",
  description: "",
  project_type: "study" as ProjectType,
  importance_level: "3",
  deadline_type: "none" as DeadlineType,
  deadline_date: "",
});
const advancedOpen = ref(false);

const statusOptions: {value: "all" | ProjectStatus; label: string}[] = [
  {value: "all", label: "全部"},
  {value: "active", label: "进行中"},
  {value: "draft", label: "草稿"},
  {value: "paused", label: "已暂停"},
  {value: "completed", label: "已完成"},
];

const sortOptions = [
  {value: "updated", label: "最近活跃"},
  {value: "importance", label: "重要程度"},
  {value: "name", label: "项目名称"},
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
  return projects.value
    .filter((project) => {
      if (statusFilter.value !== "all" && project.status !== statusFilter.value) return false;
      if (query === "") return true;
      return project.name.toLowerCase().includes(query) || (project.description ?? "").toLowerCase().includes(query);
    })
    .sort((left, right) => {
      if (sortBy.value === "importance") return right.importance_level - left.importance_level || left.name.localeCompare(right.name, "zh-CN");
      if (sortBy.value === "name") return left.name.localeCompare(right.name, "zh-CN");
      return right.updated_at.localeCompare(left.updated_at);
    });
});

const showSidebar = computed(() => visibleProjects.value.length > 0 && visibleProjects.value.length <= 2);
const activityProject = computed(() => visibleProjects.value[0] ?? null);
const recentCompletedTasks = computed(() => activityTasks.value.filter((task) => task.status === "completed").sort((left, right) => (right.completed_at ?? "").localeCompare(left.completed_at ?? "")).slice(0, 3));
const recentAssessments = computed(() => [...activityAssessments.value].sort((left, right) => right.assessed_at.localeCompare(left.assessed_at)).slice(0, 3));
const recentProposals = computed(() => activityProposals.value.slice(0, 3));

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

function currentStageOf(projectId: string): string {
  return currentStageNames.value[projectId] ?? "";
}

function progressOf(projectId: string): number {
  const summary = summaries.value[projectId];
  if (!summary || summary.total === 0) return 0;
  return Math.min(100, Math.round((summary.done / summary.total) * 100));
}

const pendingProposalTotal = computed(() =>
  Object.values(draftCounts.value).reduce((sum, count) => sum + count, 0),
);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchProjects({page: 1, page_size: 100});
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

    const stageEntries = await Promise.all(
      data.items.map(async (item) => {
        try {
          const roadmaps = await fetchRoadmaps(item.id, 1, 20);
          const active = roadmaps.items.find((roadmap) => roadmap.status === "active");
          if (!active) return [item.id, ""] as const;
          const stages = await fetchStages(item.id, active.id);
          const current =
            stages.items.find((stage) => stage.status === "active") ??
            stages.items.slice().sort((left, right) => left.sequence_no - right.sequence_no)[0];
          return [item.id, current?.name ?? ""] as const;
        } catch {
          return [item.id, ""] as const;
        }
      }),
    );
    currentStageNames.value = Object.fromEntries(stageEntries);
    if (showSidebar.value) await loadActivity(visibleProjects.value[0]?.id ?? "");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function loadActivity(projectId: string): Promise<void> {
  if (projectId === "") {
    activitySessions.value = [];
    activityAssessments.value = [];
    activityTasks.value = [];
    activityProposals.value = [];
    return;
  }
  const [sessionData, assessmentData, taskData, proposalData] = await Promise.all([
    fetchSessions({page: 1, page_size: 5, primary_project_id: projectId}).catch(() => ({items: []})),
    fetchAssessments({project_id: projectId, page: 1, page_size: 10}).catch(() => ({items: []})),
    fetchTasks(projectId, {page: 1, page_size: 100}).catch(() => ({items: []})),
    fetchProposals({project_id: projectId, page: 1, page_size: 5}).catch(() => ({items: []})),
  ]);
  activitySessions.value = sessionData.items;
  activityAssessments.value = assessmentData.items;
  activityTasks.value = taskData.items;
  activityProposals.value = proposalData.items;
}

watch(
  () => (showSidebar.value ? activityProject.value?.id ?? "" : ""),
  (projectId) => {
    if (projectId) void loadActivity(projectId);
  },
);

function openCreate(): void {
  createError.value = "";
  form.value = {
    name: "",
    description: "",
    project_type: "study",
    importance_level: "3",
    deadline_type: "none",
    deadline_date: "",
  };
  advancedOpen.value = false;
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
    const created = await createProject({
      name: form.value.name.trim(),
      description: form.value.description.trim() || undefined,
      project_type: form.value.project_type,
      importance_level: Number(form.value.importance_level),
      deadline_type: form.value.deadline_type,
      deadline_at:
        form.value.deadline_type !== "none" && form.value.deadline_date
          ? `${form.value.deadline_date}T23:59:00+08:00`
          : undefined,
    });
    createOpen.value = false;
    await router.push(`/projects/${created.id}/initialize?step=outcome`);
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
    <LrPageHeader eyebrow="项目" title="我的项目" description="管理学习目标，跟踪项目进展，持续积累学习成果。">
      <template #actions>
        <LrButton variant="primary" @click="openCreate">+ 创建项目</LrButton>
      </template>
    </LrPageHeader>

    <LrCard padding="lg" class="management-toolbar">
      <div class="management-head">
        <div><h2>项目管理</h2><p>按状态、关键词和排序管理你的学习项目。</p></div>
        <div class="overview-chips">
          <span class="overview-chip"><strong>{{ statusCounts.active ?? 0 }}</strong> 进行中</span>
          <span class="overview-chip"><strong>{{ statusCounts.draft ?? 0 }}</strong> 草稿</span>
          <span class="overview-chip overview-chip--coral"><strong>{{ pendingProposalTotal }}</strong> AI 待处理</span>
        </div>
      </div>
      <div class="status-row">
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
      </div>
      <div class="filter-row">
        <input v-model="search" class="project-search" type="search" placeholder="搜索项目名称或描述..." aria-label="搜索项目">
        <label class="sort-field"><span>排序</span><select v-model="sortBy" class="sort-select" aria-label="项目排序"><option v-for="option in sortOptions" :key="option.value" :value="option.value">{{ option.label }}</option></select></label>
        <div class="view-switch" role="group" aria-label="项目视图"><button :class="{'view-switch__active': viewMode === 'card'}" type="button" @click="viewMode = 'card'">卡片</button><button :class="{'view-switch__active': viewMode === 'list'}" type="button" @click="viewMode = 'list'">列表</button></div>
      </div>
    </LrCard>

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

    <div v-else :class="['projects-layout', {'projects-layout--sidebar': showSidebar}]">
      <section class="project-section">
        <div class="section-heading"><h2>项目列表</h2><span class="lr-caption">共 {{ visibleProjects.length }} 个项目</span></div>
        <div :class="['project-grid', {'project-grid--list': viewMode === 'list', 'project-grid--dense': visibleProjects.length > 6}]">
          <LrCard v-for="project in visibleProjects" :key="project.id" padding="lg" class="project-card" :data-status="project.status">
            <div class="project-card__head">
              <div>
                <h2>{{ project.name }}</h2>
                <p>{{ PROJECT_TYPE_LABELS[project.project_type] }} · {{ PROJECT_STATUS_LABELS[project.status] }}</p>
              </div>
              <LrBadge :tone="project.status === 'active' ? 'success' : project.status === 'paused' ? 'warning' : 'neutral'">
                {{ PROJECT_STATUS_LABELS[project.status] }}
              </LrBadge>
            </div>

            <p class="project-description">{{ project.outcome_title || project.description || "暂无项目最终成果。" }}</p>

            <p class="project-stage-line">
              <span class="lr-caption">当前阶段</span>
              <strong>{{ currentStageOf(project.id) || "未规划" }}</strong>
            </p>

            <div
              v-if="(summaryOf(project.id)?.total ?? 0) > 0"
              class="project-progress"
              :aria-label="`任务完成 ${progressOf(project.id)}%`"
            >
              <span :style="{ width: `${progressOf(project.id)}%` }"/>
            </div>
            <p v-else class="project-progress-empty">尚未创建任务</p>

            <div class="project-metrics">
              <span v-if="(summaryOf(project.id)?.total ?? 0) > 0"><strong>{{ summaryOf(project.id)?.done ?? 0 }}/{{ summaryOf(project.id)?.total ?? 0 }}</strong> 任务完成</span>
              <span v-else>等待创建任务</span>
              <span><strong>{{ reviewCounts(project.id).due }}</strong> 待复习</span>
              <span><strong>{{ reviewCounts(project.id).overdue }}</strong> 逾期</span>
              <span><strong>{{ draftCounts[project.id] ?? 0 }}</strong> AI 待处理</span>
            </div>

            <div class="project-next">
              <span class="lr-caption">下一步</span>
              <strong>{{ summaryOf(project.id)?.next_task?.title ?? "完善学习目标" }}</strong>
            </div>

            <div class="project-card__foot">
              <span class="lr-caption">截止：{{ project.deadline_at ? formatDateTime(project.deadline_at) : "未设置" }}</span>
              <div class="project-card__actions">
                <RouterLink v-if="project.status === 'draft'" class="project-quick-action" :to="`/projects/${project.id}/initialize`">继续初始化</RouterLink>
                <RouterLink v-else-if="project.status === 'active'" class="project-quick-action" :to="`/dashboard?schedule=task&project_id=${project.id}`">安排今日</RouterLink>
                <RouterLink class="lr-link" :to="`/projects/${project.id}`">进入项目 →</RouterLink>
              </div>
            </div>
          </LrCard>
        </div>
      </section>

      <aside v-if="showSidebar && activityProject" class="project-dynamics">
        <LrCard padding="lg">
          <div class="section-heading"><h2>项目动态</h2><span class="lr-caption">最近的学习项目活动</span></div>
          <LrEmptyState v-if="activitySessions.length === 0 && recentCompletedTasks.length === 0 && recentAssessments.length === 0 && recentProposals.length === 0" title="暂无项目动态" description="建立学习目标、任务和学习记录后，项目动态会显示在这里。" compact/>
          <div v-else class="dynamic-list">
            <section v-if="activitySessions.length" class="dynamic-group"><h3>最近学习</h3><div v-for="session in activitySessions.slice(0, 3)" :key="session.id" class="dynamic-row"><strong>{{ session.title || "学习活动" }}</strong><span>{{ session.started_at.slice(0, 10) }} · {{ session.duration_minutes }} 分钟</span></div></section>
            <section v-if="recentCompletedTasks.length" class="dynamic-group"><h3>最近完成任务</h3><div v-for="task in recentCompletedTasks" :key="task.id" class="dynamic-row"><strong>{{ task.title }}</strong><span>{{ task.completed_at?.slice(0, 10) ?? "已完成" }}</span></div></section>
            <section v-if="recentAssessments.length" class="dynamic-group"><h3>最近掌握度</h3><div v-for="assessment in recentAssessments" :key="assessment.id" class="dynamic-row"><strong>{{ assessment.assessment_method }}</strong><span>{{ assessment.assessed_at.slice(0, 10) }} · 认定 {{ assessment.recognized_level ?? "—" }}</span></div></section>
            <section v-if="recentProposals.length" class="dynamic-group"><h3>最近 AI 建议</h3><div v-for="proposal in recentProposals" :key="proposal.id" class="dynamic-row"><strong>{{ proposal.proposal_type }}</strong><span>{{ proposal.reason }}</span></div></section>
          </div>
        </LrCard>

        <LrCard padding="lg">
          <div class="section-heading"><h2>快速入口</h2></div>
          <div class="quick-links">
            <RouterLink :to="`/projects/${activityProject.id}/goals`">目标与阶段 ↗</RouterLink>
            <RouterLink :to="`/projects/${activityProject.id}/mastery`">学习内容与掌握度 ↗</RouterLink>
            <RouterLink :to="`/projects/${activityProject.id}/tasks`">任务 ↗</RouterLink>
            <RouterLink :to="`/projects/${activityProject.id}/settings`">项目设置 ↗</RouterLink>
          </div>
        </LrCard>
      </aside>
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
        <LrInput id="create-project-name" v-model="form.name" label="项目名称" required placeholder="例如：28考研"/>
        <label class="lr-field">
          <span class="lr-field__label">项目描述（可选）</span>
          <textarea v-model="form.description" class="lr-textarea" rows="3" placeholder="简单描述这个项目想做什么"/>
        </label>
        <details class="advanced-settings" :open="advancedOpen" @toggle="advancedOpen = ($event.target as HTMLDetailsElement).open">
          <summary>高级设置（可选）</summary>
          <div class="advanced-grid">
            <label class="lr-field">
              <span class="lr-field__label">项目类型</span>
              <select v-model="form.project_type" class="lr-select">
                <option v-for="option in typeOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
              </select>
            </label>
            <label class="lr-field">
              <span class="lr-field__label">项目优先级</span>
              <select v-model="form.importance_level" class="lr-select">
                <option v-for="level in 5" :key="level" :value="String(level)">I{{ level }}</option>
              </select>
            </label>
            <label class="lr-field">
              <span class="lr-field__label">截止类型</span>
              <select v-model="form.deadline_type" class="lr-select">
                <option value="none">不设置</option>
                <option value="soft">软截止</option>
                <option value="fixed">固定截止</option>
              </select>
            </label>
            <LrInput
              v-if="form.deadline_type !== 'none'"
              id="create-project-deadline"
              v-model="form.deadline_date"
              label="截止日期"
              type="date"
            />
          </div>
          <p class="advanced-note">开始日期与每周最低投入可在项目设置中继续配置。</p>
        </details>
        <p class="create-hint">创建后进入初始化向导：最终成果、阶段规划、阶段目标和第一次学习可以逐步完成，随时可以退出。</p>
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
  font-size: var(--lr-text-sm);
  cursor: pointer;
}

.status-tab span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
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
  font-size: var(--lr-text-sm);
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
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.project-card__head p {
  margin: 3px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.project-description {
  min-height: 38px;
  margin: 14px 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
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
  font-size: var(--lr-text-xs);
}

.project-metrics strong {
  color: var(--lr-ink);
  font-size: var(--lr-text-md);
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
  font-size: var(--lr-text-sm);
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

.create-hint {
  margin: 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
  line-height: 1.6;
}

.advanced-settings {
  padding: 10px 12px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface-muted);
}

.advanced-settings summary {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
  font-weight: 600;
  cursor: pointer;
}

.advanced-grid {
  display: grid;
  gap: 10px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  margin-top: 10px;
}

.advanced-note {
  margin: 8px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.lr-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.lr-field__label {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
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
  font-size: var(--lr-text-base);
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
  font-size: var(--lr-text-sm);
}

@media (max-width: 1000px) {
  .project-grid {
    grid-template-columns: 1fr;
  }
}

.projects-page { max-width: var(--lr-content); }
.management-toolbar { padding: 18px 20px; }
.management-head { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; }
.management-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.management-head p { margin: 4px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.status-row { margin-top: 14px; }
.status-tabs { display: inline-flex; flex-wrap: wrap; gap: 2px; padding: 4px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); }
.status-tab { display: inline-flex; min-height: 31px; align-items: center; gap: 6px; padding: 0 10px; border: 0; border-radius: 6px; background: transparent; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); cursor: pointer; }
.status-tab span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.status-tab--active { background: var(--lr-surface); color: var(--lr-brand-strong); font-weight: 500; box-shadow: var(--lr-shadow-sm); }
.filter-row { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; padding-top: 13px; margin-top: 13px; border-top: 1px solid var(--lr-border-soft); }
.project-search { width: min(320px, 100%); min-height: 38px; padding: 0 11px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font-size: var(--lr-text-sm); }
.project-search:focus { border-color: var(--lr-brand); outline: none; box-shadow: 0 0 0 3px var(--lr-focus); }
.sort-field { display: inline-flex; align-items: center; gap: 6px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.sort-select { min-height: 37px; padding: 0 28px 0 9px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink-secondary); font: inherit; font-size: var(--lr-text-xs); }
.view-switch { display: flex; gap: 2px; padding: 3px; margin-left: auto; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); }
.view-switch button { min-height: 29px; padding: 0 10px; border: 0; border-radius: 5px; background: transparent; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); cursor: pointer; }
.view-switch__active { background: var(--lr-surface-muted); color: var(--lr-ink) !important; font-weight: 500; }
.projects-layout { display: grid; align-items: start; gap: 18px; grid-template-columns: minmax(0, 1fr); }
.projects-layout--sidebar { grid-template-columns: minmax(0, 1fr) minmax(280px, 0.36fr); }
.project-section { min-width: 0; }
.section-heading { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; margin-bottom: 10px; }
.section-heading h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-heading h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.project-grid { display: grid; gap: 16px; grid-template-columns: repeat(2, minmax(0, 1fr)); }
.project-grid--dense { grid-template-columns: repeat(3, minmax(0, 1fr)); }
.projects-layout--sidebar .project-grid { grid-template-columns: 1fr; }
.project-grid--list { grid-template-columns: 1fr; }
.project-grid--list .project-card { padding: 14px 16px; }
.project-grid--list .project-description { min-height: 0; margin: 8px 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.project-grid--list .project-metrics { padding: 8px 0; }
.project-dynamics { display: flex; flex-direction: column; gap: 16px; }
.dynamic-list { display: flex; flex-direction: column; gap: 14px; margin-top: 12px; }
.dynamic-group { display: flex; flex-direction: column; gap: 4px; }
.dynamic-row { display: flex; flex-direction: column; gap: 2px; padding: 6px 0; border-bottom: 1px solid var(--lr-border-soft); }
.dynamic-row:last-child { border-bottom: 0; }
.dynamic-row strong { overflow: hidden; color: var(--lr-ink); font-size: var(--lr-text-xs); font-weight: 500; text-overflow: ellipsis; white-space: nowrap; }
.dynamic-row span { overflow: hidden; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); text-overflow: ellipsis; white-space: nowrap; }
.quick-links { display: flex; flex-direction: column; gap: 9px; margin-top: 12px; }
.quick-links a { color: var(--lr-brand-strong); font-size: var(--lr-text-sm); text-decoration: none; }
.quick-links a:hover { text-decoration: underline; }
@media (max-width: 1200px) { .projects-layout--sidebar { grid-template-columns: 1fr; } .project-dynamics { display: grid; grid-template-columns: minmax(0, 1fr) minmax(260px, 0.6fr); } }
@media (max-width: 900px) { .project-grid, .project-grid--dense { grid-template-columns: 1fr; } .project-dynamics { grid-template-columns: 1fr; } }
@media (max-width: 650px) { .management-head { flex-direction: column; } .filter-row { align-items: stretch; flex-direction: column; } .project-search { width: 100%; } .view-switch { align-self: flex-start; margin-left: 0; } }

.overview-chips { display: flex; flex-wrap: wrap; gap: 6px; }
.overview-chip { padding: 4px 9px; border-radius: 999px; background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.overview-chip strong { margin-right: 2px; color: var(--lr-brand-strong); font-size: var(--lr-text-sm); }
.overview-chip--coral { background: var(--lr-accent-soft); }
.overview-chip--coral strong { color: var(--lr-accent-strong); }
.project-card { position: relative; overflow: hidden; border-radius: 20px; transition: box-shadow 0.18s ease, border-color 0.18s ease; }
.project-card:hover { border-color: var(--lr-brand); box-shadow: var(--lr-shadow-md); }
.project-card::before { position: absolute; top: 0; right: 0; left: 0; height: 4px; background: var(--lr-border); content: ""; }
.project-card[data-status="active"]::before { background: var(--lr-brand); }
.project-card[data-status="draft"]::before { background: var(--lr-ink-tertiary); }
.project-card[data-status="paused"]::before { background: var(--lr-warning); }
.project-card[data-status="completed"]::before { background: var(--lr-info); }
.project-progress { height: 7px; overflow: hidden; margin: 12px 0; border-radius: 999px; background: var(--lr-surface-muted); }
.project-progress span { display: block; height: 100%; border-radius: 999px; background: var(--lr-brand); transition: width 0.3s ease; }
.project-stage-line { display: flex; align-items: center; gap: 6px; margin: 0 0 8px; }
.project-stage-line strong { color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 600; }
.project-progress-empty { margin: 10px 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.project-card__actions { display: flex; align-items: center; gap: 10px; }
.project-quick-action { padding: 4px 9px; border-radius: 999px; background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-size: var(--lr-text-xs); font-weight: 600; text-decoration: none; }
.project-quick-action:hover { background: var(--lr-brand-strong); color: var(--lr-on-accent); }
</style>
