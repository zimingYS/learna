<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRoute, useRouter} from "vue-router";
import {fetchDashboard, type DashboardData} from "../../api/analytics";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {fetchReviewItems} from "../../api/review";
import {fetchScheduledActivities, type ScheduledActivity} from "../../api/schedule";
import {fetchSessions, type SessionItem} from "../../api/sessions";
import {fetchProposals, type ProposalItem} from "../../api/proposals";
import {fetchTaskSummaries, type TaskSummaryItem} from "../../api/planning";
import {businessDateTimeText, businessToday} from "../../lib/business-date";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import {PROJECT_TYPE_LABELS} from "../../views/projects/project-rules";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrStatCard from "../components/LrStatCard.vue";
import LrTabs from "../components/LrTabs.vue";
import RebuildScheduleDialog from "../components/RebuildScheduleDialog.vue";
import RebuildTodoPanel from "../components/RebuildTodoPanel.vue";

const dashboard = ref<DashboardData | null>(null);
const projects = ref<ProjectItem[]>([]);
const todayActivities = ref<ScheduledActivity[]>([]);
const sessions = ref<SessionItem[]>([]);
const proposals = ref<ProposalItem[]>([]);
const taskSummaries = ref<Record<string, TaskSummaryItem>>({});
const dueToday = ref(0);
const overdue = ref(0);
const loading = ref(true);
const error = ref("");
const todayTab = ref("plan");
const todayTabs = [
  {value: "plan", label: "学习计划"},
  {value: "todo", label: "待办清单"},
];
const route = useRoute();
const router = useRouter();
const scheduleOpen = ref(false);
const scheduleTab = ref<"task" | "review">("task");
const schedulePresetTask = ref("");
const scheduleProjectId = ref("");

const activeProjects = computed(() => projects.value.filter((item) => item.status === "active"));
const hasProjects = computed(() => projects.value.length > 0);
const todayTasks = computed(() => todayActivities.value.filter((item) => item.status !== "cancelled"));
const todayMinutes = computed(() => todayTasks.value.reduce((sum, item) => sum + item.planned_minutes, 0));
const todayDone = computed(() => todayTasks.value.filter((item) => item.status === "completed").length);
const continueProject = computed(
  () =>
    activeProjects.value.find((project) => taskSummaries.value[project.id]?.next_task) ??
    activeProjects.value[0] ??
    projects.value[0] ??
    null,
);
const continueTask = computed(() =>
  continueProject.value ? taskSummaries.value[continueProject.value.id]?.next_task ?? null : null,
);
const pendingDrafts = computed(() => proposals.value.filter((item) => item.status === "pending").length);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  const today = businessToday();
  const results = await Promise.allSettled([
    fetchDashboard(),
    fetchProjects({page: 1, page_size: 100}),
    fetchScheduledActivities({from: today, to: today}),
    fetchSessions({page: 1, page_size: 5}),
    fetchProposals({page: 1, page_size: 100, status: "pending"}),
    fetchReviewItems({page: 1, page_size: 1, due: "today"}),
    fetchReviewItems({page: 1, page_size: 1, due: "overdue"}),
  ]);

  const [dashboardResult, projectResult, activityResult, sessionResult, proposalResult, dueResult, overdueResult] = results;
  if (dashboardResult.status === "fulfilled") dashboard.value = dashboardResult.value;
  if (projectResult.status === "fulfilled") projects.value = projectResult.value.items;
  if (activityResult.status === "fulfilled") todayActivities.value = activityResult.value.items;
  if (sessionResult.status === "fulfilled") sessions.value = sessionResult.value.items;
  if (proposalResult.status === "fulfilled") proposals.value = proposalResult.value.items;
  if (dueResult.status === "fulfilled") dueToday.value = Math.max(0, dueResult.value.total - (overdueResult.status === "fulfilled" ? overdueResult.value.total : 0));
  if (overdueResult.status === "fulfilled") overdue.value = overdueResult.value.total;

  const ids = projects.value.map((project) => project.id);
  if (ids.length > 0) {
    try {
      const summaries = await fetchTaskSummaries(ids);
      taskSummaries.value = Object.fromEntries(summaries.items.map((item) => [item.project_id, item]));
    } catch {
      taskSummaries.value = {};
    }
  }

  const failed = results.find((result) => result.status === "rejected");
  if (failed?.status === "rejected") error.value = "部分工作台数据暂时不可用，已展示其余数据。";
  loading.value = false;
}

function taskCount(projectId: string): string {
  const summary = taskSummaries.value[projectId];
  return summary ? `${summary.done}/${summary.total}` : "—";
}

function activityTitle(activity: ScheduledActivity): string {
  return activity.title?.trim() || (activity.activity_type === "task" ? "计划任务" : activity.activity_type === "review" ? "复习计划" : "自由学习");
}

function openSchedule(tab: "task" | "review" = "task"): void {
  scheduleTab.value = tab;
  if (tab === "review") scheduleProjectId.value = "";
  scheduleOpen.value = true;
}

function goFirstActivity(): void {
  const activity = todayTasks.value[0];
  if (activity?.project_id) {
    const query = activity.task_id ? `?task_id=${activity.task_id}` : "";
    void router.push(`/projects/${activity.project_id}/execute${query}`);
  } else {
    void router.push("/projects");
  }
}

function goProjects(): void {
  void router.push("/projects");
}

async function onScheduled(): Promise<void> {
  await load();
}

onMounted(async () => {
  await load();
  if (route.query.schedule === "review") {
    scheduleTab.value = "review";
    scheduleOpen.value = true;
  } else if (route.query.schedule === "task") {
    scheduleTab.value = "task";
    if (typeof route.query.project_id === "string") scheduleProjectId.value = route.query.project_id;
    scheduleOpen.value = true;
  }
});
</script>

<template>
  <div class="lr-page">
    <LrPageHeader
      eyebrow="今天"
      title="工作台"
      :description="`${businessToday()} · 先完成今天最重要的一段学习。`"
    >
      <template #actions>
        <LrButton variant="primary" @click="openSchedule('task')">安排今日</LrButton>
        <LrButton size="sm" variant="secondary" @click="todayTab = 'todo'">+ 待办</LrButton>
        <RouterLink class="lr-link" to="/assistant">问 AI 助手 →</RouterLink>
      </template>
    </LrPageHeader>

    <LrErrorState v-if="error" :message="error" @retry="load"/>

    <div class="lr-grid-3 dashboard-stats">
      <LrStatCard label="今日安排" :value="loading ? '—' : todayTasks.length" :hint="loading ? '今日计划中的学习活动' : `已完成 ${todayDone} 段`" />
      <LrStatCard label="到期复习" :value="loading ? '—' : dueToday" hint="今天到期，不含逾期" tone="info" />
      <LrStatCard label="逾期复习" :value="loading ? '—' : overdue" hint="只生成重排建议，不自动改期" tone="warning" />
      <LrStatCard label="AI 待确认" :value="loading ? '—' : pendingDrafts" hint="草案需人工确认后才写入" tone="danger" />
    </div>

    <LrCard v-if="loading" padding="lg">
      <div class="continue-skeleton">
        <LrSkeleton :height="12" width="90px"/>
        <LrSkeleton :height="22" width="260px"/>
        <LrSkeleton :height="34" width="120px"/>
      </div>
    </LrCard>

    <LrCard v-else-if="hasProjects" padding="lg" class="today-hero">
      <div class="today-hero__main">
        <p class="today-hero__date">{{ businessToday() }} · 今天</p>
        <h2>{{ todayTasks.length > 0 ? `今天安排了 ${todayTasks.length} 段学习` : "今天还没有安排" }}</h2>
        <p class="today-hero__sub">
          计划 {{ formatMinutes(todayMinutes) }}<template v-if="todayTasks.length > 0"> · 已完成 {{ todayDone }} 段</template>
          <template v-if="continueTask"> · 下一步：{{ continueTask.title }}</template>
        </p>
        <div class="today-hero__actions">
          <LrButton v-if="todayTasks.length > 0" variant="primary" @click="goFirstActivity">开始学习</LrButton>
          <LrButton v-else-if="activeProjects.length > 0" variant="primary" @click="openSchedule('task')">安排今日</LrButton>
          <LrButton v-else variant="primary" @click="goProjects">去项目管理</LrButton>
          <LrButton variant="secondary" @click="openSchedule('review')">安排复习</LrButton>
        </div>
      </div>
      <div class="today-hero__meter">
        <strong>{{ todayDone }}</strong>
        <span>/ {{ todayTasks.length }} 段完成</span>
      </div>
    </LrCard>

    <LrEmptyState
      v-else-if="!loading"
      title="先创建第一个学习项目"
      description="项目会承载目标、任务与学习记录；创建后即可安排今天的学习。"
    >
      <template #actions>
        <LrButton variant="primary" @click="goProjects">去创建项目</LrButton>
      </template>
    </LrEmptyState>

    <div class="dashboard-columns">
      <LrCard padding="lg">
        <div class="section-title-row section-title-row--tabs">
          <h2>今日计划</h2>
          <div class="plan-head-actions">
            <LrButton size="sm" variant="secondary" @click="openSchedule('task')">+ 安排</LrButton>
            <LrTabs :tabs="todayTabs" :model-value="todayTab" aria-label="今日计划分区" @update="todayTab = $event"/>
          </div>
        </div>
        <template v-if="todayTab === 'plan'">
          <p v-if="loading" class="lr-caption">正在读取今日计划…</p>
          <ul v-else-if="todayTasks.length > 0" class="today-list">
            <li v-for="activity in todayTasks" :key="activity.id">
              <span class="today-dot" aria-hidden="true"/>
              <div>
                <strong>{{ activityTitle(activity) }}</strong>
                <p>{{ activity.starts_at ? businessDateTimeText(activity.starts_at).slice(11, 16) : "未设时间" }} · 计划 {{ formatMinutes(activity.planned_minutes) }}</p>
              </div>
              <RouterLink class="lr-link" :to="activity.project_id ? `/projects/${activity.project_id}/execute` : '/projects'">
                去学习
              </RouterLink>
            </li>
          </ul>
          <LrEmptyState v-else title="今天没有安排任务" description="从任务或复习中选一项加入今天。">
            <template #actions><LrButton variant="primary" @click="openSchedule('task')">安排今日学习</LrButton></template>
          </LrEmptyState>
        </template>
        <RebuildTodoPanel v-else/>
      </LrCard>

      <div class="dashboard-side">
        <LrCard padding="lg">
          <div class="section-title-row">
            <h2>复习待办</h2>
            <RouterLink class="lr-link" to="/reviews">复习中心 →</RouterLink>
          </div>
          <div class="review-numbers">
            <div><strong>{{ overdue }}</strong><span>逾期</span></div>
            <div><strong>{{ dueToday }}</strong><span>今日到期</span></div>
          </div>
          <p class="lr-caption">逾期不会自动改期，确认重排建议后才生效。</p>
          <div class="review-actions"><LrButton size="sm" variant="secondary" @click="openSchedule('review')">安排复习</LrButton></div>
        </LrCard>

        <LrCard padding="lg">
          <div class="section-title-row">
            <h2>进行中的项目</h2>
            <RouterLink class="lr-link" to="/projects">管理项目 →</RouterLink>
          </div>
          <ul v-if="activeProjects.length > 0" class="project-mini-list">
            <li v-for="project in activeProjects.slice(0, 4)" :key="project.id">
              <RouterLink :to="`/projects/${project.id}`">
                <span>{{ project.name }}</span>
                <small>{{ PROJECT_TYPE_LABELS[project.project_type] }} · 任务 {{ taskCount(project.id) }}</small>
              </RouterLink>
            </li>
          </ul>
          <p v-else class="lr-caption">当前没有进行中的项目，去项目页启用或创建一个。</p>
        </LrCard>
      </div>
    </div>

    <LrCard padding="lg">
      <div class="section-title-row">
        <h2>最近学习活动</h2>
        <RouterLink class="lr-link" to="/projects">查看记录 →</RouterLink>
      </div>
      <ul v-if="sessions.length > 0" class="activity-list">
        <li v-for="session in sessions" :key="session.id">
          <span class="activity-dot" aria-hidden="true"/>
          <div>
            <strong>{{ session.title || "学习活动" }}</strong>
            <p>{{ session.started_at.slice(0, 10) }} · {{ formatMinutes(session.duration_minutes) }}</p>
          </div>
        </li>
      </ul>
      <p v-else class="lr-caption">完成一次学习后，这里会出现活动记录。</p>
    </LrCard>

    <RebuildScheduleDialog
      :open="scheduleOpen"
      :default-tab="scheduleTab"
      :preset-task-id="schedulePresetTask"
      :default-project-id="scheduleProjectId"
      @close="scheduleOpen = false"
      @scheduled="onScheduled"
    />
  </div>
</template>

<style scoped>
.dashboard-stats {
  grid-template-columns: repeat(4, minmax(0, 1fr));
}

.today-hero {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 24px;
  border-color: transparent;
  background: var(--lr-brand-soft);
}

.today-hero__date {
  margin: 0 0 4px;
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.today-hero__main h2 {
  margin: 0 0 6px;
  color: var(--lr-ink);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-2xl);
  font-weight: 700;
  line-height: 1.15;
}

.today-hero__sub {
  margin: 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.today-hero__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 16px;
}

.today-hero__meter {
  display: flex;
  min-width: 108px;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 14px 16px;
  border: 1px solid var(--lr-brand);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
}

.today-hero__meter strong {
  color: var(--lr-brand-strong);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-display);
  font-weight: 500;
  line-height: 1;
}

.today-hero__meter span {
  margin-top: 4px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.plan-head-actions {
  display: flex;
  align-items: center;
  gap: 10px;
}

.review-actions {
  margin-top: 12px;
}

.dashboard-columns {
  display: grid;
  align-items: start;
  gap: 16px;
  grid-template-columns: minmax(0, 1.35fr) minmax(280px, 0.8fr);
}

.dashboard-side {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.section-title-row {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
}

.section-title-row h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.section-title-row--tabs {
  align-items: center;
}

.today-list,
.activity-list,
.project-mini-list {
  display: flex;
  flex-direction: column;
  gap: 0;
  padding: 0;
  margin: 12px 0 0;
  list-style: none;
}

.today-list li,
.activity-list li {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  padding: 9px 0;
  border-bottom: 1px solid var(--lr-border-soft);
}

.today-list li:last-child,
.activity-list li:last-child {
  border-bottom: 0;
}

.today-dot,
.activity-dot {
  width: 7px;
  height: 7px;
  flex-shrink: 0;
  margin-top: 7px;
  border-radius: 50%;
  background: var(--lr-brand);
}

.today-list li > div,
.activity-list li > div {
  min-width: 0;
  flex: 1;
}

.today-list strong,
.activity-list strong {
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
}

.today-list p,
.activity-list p {
  margin: 2px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.today-list .lr-link {
  flex-shrink: 0;
  margin-top: 2px;
}

.review-numbers {
  display: flex;
  gap: 24px;
  margin-top: 14px;
}

.review-numbers div {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.review-numbers strong {
  color: var(--lr-ink);
  font-size: var(--lr-text-2xl);
  font-weight: 500;
  line-height: 1;
}

.review-numbers span {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
}

.project-mini-list li a {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 8px 0;
  color: var(--lr-ink);
  text-decoration: none;
}

.project-mini-list li a:hover {
  color: var(--lr-brand-strong);
}

.project-mini-list span {
  overflow: hidden;
  font-size: var(--lr-text-sm);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.project-mini-list small {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.continue-skeleton {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

@media (max-width: 1100px) {
  .dashboard-stats {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .dashboard-columns {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 640px) {
  .today-hero {
    align-items: flex-start;
    flex-direction: column;
  }

  .today-hero__meter {
    width: 100%;
    flex-direction: row;
    justify-content: flex-start;
    gap: 8px;
  }
}
</style>
