<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink} from "vue-router";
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

const activeProjects = computed(() => projects.value.filter((item) => item.status === "active"));
const todayTasks = computed(() => todayActivities.value.filter((item) => item.status !== "cancelled"));
const continueProject = computed(
  () =>
    activeProjects.value.find((project) => taskSummaries.value[project.id]?.next_task) ??
    activeProjects.value[0] ??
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
    fetchProjects({page: 1, page_size: 100, status: "active"}),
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

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <LrPageHeader
      eyebrow="今天"
      title="工作台"
      :description="`${businessToday()} · 先完成今天最重要的一段学习。`"
    >
      <template #actions>
        <LrButton size="sm" variant="secondary" @click="todayTab = 'todo'">+ 添加待办</LrButton>
        <RouterLink class="lr-link" to="/assistant">问 AI 助手 →</RouterLink>
        <RouterLink class="lr-link" to="/projects">查看项目 →</RouterLink>
      </template>
    </LrPageHeader>

    <LrErrorState v-if="error" :message="error" @retry="load"/>

    <div class="lr-grid-3 dashboard-stats">
      <LrStatCard label="今日任务" :value="loading ? '—' : todayTasks.length" hint="今天已安排的计划" />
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

    <LrCard v-else-if="continueProject" padding="lg" class="continue-card">
      <div class="continue-card__copy">
        <p class="lr-caption">继续学习</p>
        <h2>{{ continueTask?.title ?? continueProject.name }}</h2>
        <p class="lr-muted">
          {{ continueProject.name }}
          <template v-if="continueTask?.estimated_minutes"> · 预计 {{ formatMinutes(continueTask.estimated_minutes) }}</template>
        </p>
      </div>
      <RouterLink class="lr-btn lr-btn--primary" :to="`/projects/${continueProject.id}/execute`">
        继续学习
      </RouterLink>
    </LrCard>

    <LrEmptyState
      v-else-if="!loading"
      title="今天还没有学习项目"
      description="创建第一个项目，把目标拆成阶段和任务后开始学习。"
    >
      <template #actions>
        <RouterLink class="lr-btn lr-btn--primary" to="/projects">去创建项目</RouterLink>
      </template>
    </LrEmptyState>

    <div class="dashboard-columns">
      <LrCard padding="lg">
        <div class="section-title-row section-title-row--tabs">
          <h2>今日计划</h2>
          <LrTabs :tabs="todayTabs" :model-value="todayTab" aria-label="今日计划分区" @update="todayTab = $event"/>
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
          <LrEmptyState v-else title="今天没有安排任务" description="从项目里选择任务加入今日计划。" compact/>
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
          <p v-else class="lr-caption">暂无进行中的项目。</p>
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
  </div>
</template>

<style scoped>
.dashboard-stats {
  grid-template-columns: repeat(4, minmax(0, 1fr));
}

.continue-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 20px;

  background: linear-gradient(110deg, var(--lr-brand-soft), var(--lr-surface) 70%);
}

.continue-card__copy h2 {
  margin: 4px 0 4px;
  color: var(--lr-ink);
  font-size: 20px;
  font-weight: 500;
}

.continue-card__copy .lr-caption {
  margin: 0;
}

.continue-card > .lr-btn {
  display: inline-flex;
  min-height: 40px;
  align-items: center;
  padding: 0 16px;
  border-radius: var(--lr-radius-sm);
  background: var(--lr-brand);
  color: #fff;
  font-size: 13px;
  font-weight: 500;
  text-decoration: none;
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
  font-size: 14px;
  font-weight: 500;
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
  font-size: 12.5px;
  font-weight: 500;
}

.today-list p,
.activity-list p {
  margin: 2px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: 11px;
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
  font-size: 26px;
  font-weight: 500;
  line-height: 1;
}

.review-numbers span {
  color: var(--lr-ink-secondary);
  font-size: 11px;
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
  font-size: 12.5px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.project-mini-list small {
  color: var(--lr-ink-tertiary);
  font-size: 10.5px;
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
  .continue-card {
    align-items: flex-start;
    flex-direction: column;
  }
}
</style>
