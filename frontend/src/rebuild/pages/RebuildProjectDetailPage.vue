<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRoute} from "vue-router";
import {fetchReviewLoad} from "../../api/analytics";
import {fetchProjectContents} from "../../api/contents";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {fetchProposals} from "../../api/proposals";
import {fetchScheduledActivities, type ScheduledActivity} from "../../api/schedule";
import {fetchSessions, type SessionItem} from "../../api/sessions";
import {fetchTaskSummaries, type TaskSummaryItem} from "../../api/planning";
import {describeError} from "../../api/http";
import {businessToday} from "../../lib/business-date";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import {PROJECT_STATUS_LABELS, PROJECT_TYPE_LABELS} from "../../views/projects/project-rules";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrStatCard from "../components/LrStatCard.vue";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const summary = ref<TaskSummaryItem | null>(null);
const contentsCount = ref(0);
const due = ref(0);
const overdue = ref(0);
const drafts = ref(0);
const todayActivities = ref<ScheduledActivity[]>([]);
const sessions = ref<SessionItem[]>([]);
const loading = ref(true);
const error = ref("");

const tabs = computed(() => [
  {to: `/projects/${projectId.value}`, label: "概览"},
  {to: `/projects/${projectId.value}/goals`, label: "目标与阶段"},
  {to: `/projects/${projectId.value}/tasks`, label: "任务"},
  {to: `/projects/${projectId.value}/sessions`, label: "学习记录"},
  {to: `/projects/${projectId.value}/mastery`, label: "掌握度"},
  {to: `/projects/${projectId.value}/reviews`, label: "复习"},
  {to: `/projects/${projectId.value}/ai-drafts`, label: "AI 建议"},
]);

const todayTasks = computed(() =>
  todayActivities.value.filter((activity) => activity.status !== "cancelled"),
);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  const today = businessToday();
  try {
    const [projectData, contentData, sessionData, reviewData, proposalData, summaryData, activityData] = await Promise.all([
      fetchProject(projectId.value),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 1}),
      fetchSessions({page: 1, page_size: 5, primary_project_id: projectId.value}),
      fetchReviewLoad(),
      fetchProposals({project_id: projectId.value, status: "pending", page_size: 1}),
      fetchTaskSummaries([projectId.value]),
      fetchScheduledActivities({from: today, to: today, project_id: projectId.value}),
    ]);
    project.value = projectData;
    contentsCount.value = contentData.total;
    sessions.value = sessionData.items;
    due.value = reviewData.items.filter((item) => item.project_id === projectId.value && !item.overdue && item.days_until === 0).length;
    overdue.value = reviewData.items.filter((item) => item.project_id === projectId.value && item.overdue).length;
    drafts.value = proposalData.total;
    summary.value = summaryData.items[0] ?? null;
    todayActivities.value = activityData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <div v-if="loading" class="project-loading">
      <LrSkeleton :height="22" width="220px"/>
      <LrSkeleton :height="13" width="420px"/>
      <LrSkeleton :height="38" width="100%"/>
      <div class="lr-grid-3">
        <LrSkeleton v-for="index in 4" :key="index" :height="102" width="100%"/>
      </div>
    </div>

    <LrErrorState v-else-if="error" :message="error" @retry="load"/>

    <template v-else-if="project">
      <LrPageHeader
        :eyebrow="`${PROJECT_TYPE_LABELS[project.project_type]} · ${PROJECT_STATUS_LABELS[project.status]}`"
        :title="project.name"
        :description="project.description || '暂无项目目标描述。'"
      >
        <template #actions>
          <RouterLink class="project-action" :to="`/projects/${project.id}/settings`">项目设置</RouterLink>
          <RouterLink class="project-action project-action--primary" :to="`/projects/${project.id}/execute`">开始学习</RouterLink>
        </template>
      </LrPageHeader>

      <nav class="project-tabs" aria-label="项目分区">
        <RouterLink v-for="tab in tabs" :key="tab.to" :to="tab.to" exact-active-class="project-tab--active">
          {{ tab.label }}
        </RouterLink>
      </nav>

      <div class="project-stats">
        <LrStatCard label="任务完成" :value="summary ? `${summary.done}/${summary.total}` : '0/0'" hint="本项目任务" />
        <LrStatCard label="学习内容" :value="contentsCount" hint="项目关联内容" tone="info" />
        <LrStatCard label="复习风险" :value="overdue" hint="逾期，不自动改期" :tone="overdue > 0 ? 'warning' : 'neutral'" />
        <LrStatCard label="AI 待确认" :value="drafts" hint="草案需人工确认" :tone="drafts > 0 ? 'danger' : 'neutral'" />
      </div>

      <div class="project-detail-columns">
        <LrCard padding="lg">
          <div class="section-head">
            <h2>今日任务</h2>
            <RouterLink class="lr-link" :to="`/projects/${project.id}/tasks`">全部任务 →</RouterLink>
          </div>
          <p v-if="todayTasks.length === 0" class="lr-caption">今天还没有安排任务。 <RouterLink class="lr-link" to="/dashboard?schedule=task">去安排 →</RouterLink></p>
          <ul v-else class="project-task-list">
            <li v-for="activity in todayTasks" :key="activity.id">
              <span class="task-dot" aria-hidden="true"/>
              <div>
                <strong>{{ activity.title || "学习任务" }}</strong>
                <small>计划 {{ formatMinutes(activity.planned_minutes) }}</small>
              </div>
              <RouterLink class="lr-link" :to="`/projects/${project.id}/execute`">去学习</RouterLink>
            </li>
          </ul>
        </LrCard>

        <LrCard padding="lg">
          <div class="section-head">
            <h2>风险与复习</h2>
            <RouterLink class="lr-link" :to="`/projects/${project.id}/reviews`">复习队列 →</RouterLink>
          </div>
          <div class="risk-row">
            <div><strong>{{ overdue }}</strong><span>逾期复习</span></div>
            <div><strong>{{ due }}</strong><span>今日到期</span></div>
          </div>
          <p class="lr-caption">逾期只生成重排建议，确认后才调整时间。</p>
        </LrCard>
      </div>

      <LrCard padding="lg">
        <div class="section-head">
          <h2>最近学习活动</h2>
          <span class="lr-caption">仅显示本项目主要学习记录</span>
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
        <LrEmptyState v-else title="本项目还没有学习记录" description="从学习执行页开始一次学习，完成后会在这里出现。" compact/>
      </LrCard>
    </template>
  </div>
</template>

<style scoped>
.project-loading {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.project-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
  padding: 4px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
}

.project-tabs a {
  padding: 7px 11px;
  border-radius: 6px;
  color: var(--lr-ink-secondary);
  font-size: 12.5px;
  text-decoration: none;
}

.project-tabs a:hover {
  background: var(--lr-surface-muted);
}

.project-tabs a.project-tab--active {
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-weight: 500;
}

.project-stats {
  display: grid;
  gap: 16px;
  grid-template-columns: repeat(4, minmax(0, 1fr));
}

.project-action {
  display: inline-flex;
  min-height: 36px;
  align-items: center;
  padding: 0 12px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink-secondary);
  font-size: 12px;
  font-weight: 500;
  text-decoration: none;
}

.project-action:hover {
  border-color: var(--lr-brand);
  color: var(--lr-brand-strong);
}

.project-action--primary {
  border-color: var(--lr-brand);
  background: var(--lr-brand);
  color: #fff;
}

.project-action--primary:hover {
  background: var(--lr-brand-strong);
  color: #fff;
}

.project-detail-columns {
  display: grid;
  align-items: start;
  gap: 16px;
  grid-template-columns: minmax(0, 1.35fr) minmax(260px, 0.8fr);
}

.section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
}

.section-head h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: 14px;
  font-weight: 500;
}

.project-task-list,
.activity-list {
  display: flex;
  flex-direction: column;
  gap: 0;
  padding: 0;
  margin: 12px 0 0;
  list-style: none;
}

.project-task-list li,
.activity-list li {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  padding: 9px 0;
  border-bottom: 1px solid var(--lr-border-soft);
}

.project-task-list li:last-child,
.activity-list li:last-child {
  border-bottom: 0;
}

.task-dot,
.activity-dot {
  width: 7px;
  height: 7px;
  flex-shrink: 0;
  margin-top: 7px;
  border-radius: 50%;
  background: var(--lr-brand);
}

.project-task-list li > div,
.activity-list li > div {
  min-width: 0;
  flex: 1;
}

.project-task-list strong,
.activity-list strong {
  display: block;
  overflow: hidden;
  color: var(--lr-ink);
  font-size: 12.5px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.project-task-list small,
.activity-list p {
  margin: 2px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: 11px;
}

.project-task-list .lr-link {
  flex-shrink: 0;
}

.risk-row {
  display: flex;
  gap: 24px;
  margin-top: 14px;
}

.risk-row div {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.risk-row strong {
  color: var(--lr-ink);
  font-size: 27px;
  font-weight: 500;
  line-height: 1;
}

.risk-row span {
  color: var(--lr-ink-secondary);
  font-size: 11px;
}

@media (max-width: 1000px) {
  .project-stats {
  display: grid;
  gap: 16px;
  grid-template-columns: repeat(4, minmax(0, 1fr));
}

.project-action {
  display: inline-flex;
  min-height: 36px;
  align-items: center;
  padding: 0 12px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink-secondary);
  font-size: 12px;
  font-weight: 500;
  text-decoration: none;
}

.project-action:hover {
  border-color: var(--lr-brand);
  color: var(--lr-brand-strong);
}

.project-action--primary {
  border-color: var(--lr-brand);
  background: var(--lr-brand);
  color: #fff;
}

.project-action--primary:hover {
  background: var(--lr-brand-strong);
  color: #fff;
}

.project-detail-columns {
    grid-template-columns: 1fr;
  }
}
</style>
