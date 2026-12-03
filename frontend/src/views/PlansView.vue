<script setup lang="ts">
import {confirmAction} from "../lib/confirm";
import {computed, onMounted, ref, watch} from "vue";
import {describeError} from "../api/http";
import {fetchProjects, type ProjectItem} from "../api/projects";
import {fetchTasks, type TaskItem} from "../api/planning";
import {fetchReviewItems, type ReviewItem} from "../api/review";
import {useRouter} from "vue-router";
import {
  deleteScheduledActivity,
  fetchDailyGoals,
  fetchScheduledActivities,
  fetchScheduleSuggestions,
  updateScheduledActivity,
  type DailyGoal,
  type ScheduleActivityStatus,
  type ScheduleSuggestionData,
  type ScheduledActivity,
} from "../api/schedule";
import ActivityFormDialog from "../components/schedule/ActivityFormDialog.vue";
import ActivityListPanel from "../components/schedule/ActivityListPanel.vue";
import DailyGoalPanel from "../components/schedule/DailyGoalPanel.vue";
import {
  ACTIVITY_TYPE_LABELS,
  formatDateLabel,
  formatMinutes,
  formatTimeRange,
  STATUS_LABELS,
  todayShanghai,
} from "./schedule/schedule-rules";
import {activityStartContext, sessionStartPath} from "./sessions/session-start";
import {useRefreshStore} from "../stores/refresh";

const router = useRouter();
const refresh = useRefreshStore();
const date = ref(todayShanghai());
const goal = ref<DailyGoal | null>(null);
const activities = ref<ScheduledActivity[]>([]);
const suggestions = ref<ScheduleSuggestionData | null>(null);
const projects = ref<ProjectItem[]>([]);
const loading = ref(false);
const error = ref("");
const dialogOpen = ref(false);
const editingActivity = ref<ScheduledActivity | null>(null);
const unscheduledTasks = ref<TaskItem[]>([]);
const dueReviews = ref<ReviewItem[]>([]);
const presetProjectId = ref("");
const presetTaskId = ref("");
const presetReviewItemId = ref("");

const hasUnscheduled = computed(() => unscheduledTasks.value.length > 0);
const dueReviewCount = computed(() => dueReviews.value.length);
const plannedMinutes = computed(() =>
  activities.value
    .filter((item) => item.status !== "cancelled")
    .reduce((sum, item) => sum + item.planned_minutes, 0),
);
const completedCount = computed(
  () => activities.value.filter((item) => item.status === "completed").length,
);

const timelineActivities = computed(() =>
  [...activities.value]
    .filter((item) => item.status !== "cancelled")
    .sort((left, right) =>
      (left.starts_at ?? "9999").localeCompare(right.starts_at ?? "9999"),
    ),
);

const projectNames = computed<Record<string, string>>(() =>
  Object.fromEntries(projects.value.map((item) => [item.id, item.name])),
);

onMounted(async () => {
  await Promise.all([loadProjects(), loadDay()]);
});

watch(
  () => refresh.versions.plans,
  () => {
    void loadDay();
  },
);

async function loadProjects(): Promise<void> {
  try {
    const data = await fetchProjects({page: 1, page_size: 100});
    projects.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function loadDay(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [goals, acts, suggestionData] = await Promise.all([
      fetchDailyGoals({from: date.value, to: date.value}),
      fetchScheduledActivities({from: date.value, to: date.value}),
      fetchScheduleSuggestions(date.value),
    ]);
    goal.value = goals.items.find((item) => item.goal_date === date.value) ?? null;
    activities.value = acts.items;
    suggestions.value = suggestionData;
    await Promise.all([loadUnscheduledTasks(), loadDueReviews()]);
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

async function loadUnscheduledTasks(): Promise<void> {
  const scheduledTaskIds = new Set(
    activities.value.map((item) => item.task_id).filter((id): id is string => id !== null),
  );
  const next: TaskItem[] = [];

  for (const project of projects.value.filter((item) => item.status === "active")) {
    const data = await fetchTasks(project.id, {page: 1, page_size: 100, status: "todo"});
    next.push(...data.items.filter((task) => !scheduledTaskIds.has(task.id)));
  }

  unscheduledTasks.value = next.slice(0, 6);
}

async function loadDueReviews(): Promise<void> {
  const [todayResult, overdueResult] = await Promise.allSettled([
    fetchReviewItems({page: 1, page_size: 100, due: "today", status: "active"}),
    fetchReviewItems({page: 1, page_size: 100, due: "overdue", status: "active"}),
  ]);
  dueReviews.value = [
    ...(todayResult.status === "fulfilled" ? todayResult.value.items : []),
    ...(overdueResult.status === "fulfilled" ? overdueResult.value.items : []),
  ];
}

function openScheduleTask(task: TaskItem): void {
  presetProjectId.value = task.project_id;
  presetTaskId.value = task.id;
  presetReviewItemId.value = "";
  dialogOpen.value = true;
}

function openScheduleReview(review: ReviewItem): void {
  presetProjectId.value = "";
  presetTaskId.value = "";
  presetReviewItemId.value = review.id;
  dialogOpen.value = true;
}

function startActivity(activity: ScheduledActivity): void {
  void router.push(sessionStartPath(activityStartContext(activity)));
}

async function changeStatus(id: string, status: ScheduleActivityStatus): Promise<void> {
  try {
    await updateScheduledActivity(id, {status});
    await loadDay();
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function removeActivity(id: string): Promise<void> {
  if (!await confirmAction({title: "删除确认", message: "删除这条计划活动？", tone: "danger"})) {
    return;
  }
  try {
    await deleteScheduledActivity(id);
    await loadDay();
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

function openCreate(): void {
  editingActivity.value = null;
  presetProjectId.value = "";
  presetTaskId.value = "";
  presetReviewItemId.value = "";
  dialogOpen.value = true;
}

function openEdit(activity: ScheduledActivity): void {
  editingActivity.value = activity;
  dialogOpen.value = true;
}

async function onSaved(): Promise<void> {
  dialogOpen.value = false;
  editingActivity.value = null;
  await loadDay();
}
</script>

<template>
  <main class="plans-page">
    <div class="plans-container">
      <header class="page-header">
        <div>
          <h1>今日计划</h1>
          <p>
            设置每日时间目标，手工安排今天的学习活动。计划与实际学习分开保存，
            完成计划不会自动生成学习记录；时间冲突会提示并可显式覆盖。
          </p>
        </div>
      </header>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>

      <section class="date-bar">
        <label class="date-field">
          <span>日期</span>
          <input v-model="date" class="pf-input" type="date" @change="loadDay">
        </label>
        <span class="date-label">{{ formatDateLabel(date) }}</span>
        <button class="pf-btn pf-btn--ghost" type="button" @click="loadDay">刷新</button>
      </section>

      <section v-if="suggestions" class="suggestion-panel">
        <header>
          <h2>优先级建议</h2>
          <p>按重要程度、截止日期、阶段/任务缺口、近 7 天投入与调度配置生成；仅为推荐，不覆盖你的重要程度设置。</p>
        </header>
        <p v-if="suggestions.over_budget" class="suggestion-warning" role="status">
          当前计划 {{ suggestions.scheduled_minutes }} 分钟，已超出每日目标
          {{ suggestions.scheduled_minutes - suggestions.target_minutes }} 分钟。
        </p>
        <ul v-if="suggestions.advice.length > 0" class="advice-list">
          <li v-for="advice in suggestions.advice" :key="advice">{{ advice }}</li>
        </ul>
        <ol v-if="suggestions.items.length > 0" class="priority-list">
          <li v-for="item in suggestions.items" :key="item.project_id">
            <span class="priority-name">{{ item.project_name }}</span>
            <span class="priority-score">分数 {{ item.priority_score }}</span>
            <span v-if="item.suggested_minutes > 0" class="priority-minutes">
              建议 {{ item.suggested_minutes }} 分钟
            </span>
            <small>{{ item.reason }}</small>
          </li>
        </ol>
      </section>

      <DailyGoalPanel :goal="goal" :date="date" :loading="loading" @saved="loadDay"/>

      <section class="plan-summary" aria-label="今日执行摘要">
        <span>已安排 <strong>{{ plannedMinutes }}</strong> 分钟</span>
        <span>已完成 <strong>{{ completedCount }}</strong> 项</span>
        <span>到期复习 <strong>{{ dueReviewCount }}</strong> 项</span>
        <span>待安排 <strong>{{ unscheduledTasks.length }}</strong> 项</span>
      </section>

      <section v-if="timelineActivities.length > 0" class="timeline-panel">
        <header>
          <h2>今日时间轴</h2>
          <p>按开始时间排序；未填写时间的活动排在最后。</p>
        </header>
        <ol class="timeline">
          <li v-for="item in timelineActivities" :key="item.id">
            <span class="timeline-time">{{ formatTimeRange(item.starts_at, item.ends_at) }}</span>
            <span class="timeline-axis" aria-hidden="true"><span class="timeline-dot"/></span>
            <div class="timeline-body">
              <span class="timeline-title">
                {{ item.title ?? ACTIVITY_TYPE_LABELS[item.activity_type] }}
              </span>
              <span class="timeline-meta">
                {{ item.project_id ? projectNames[item.project_id] ?? "未知项目" : "未归属项目" }}
                · {{ formatMinutes(item.planned_minutes) }}
                · {{ STATUS_LABELS[item.status] }}
              </span>
            </div>
          </li>
        </ol>
      </section>

      <section v-if="hasUnscheduled" class="queue-panel">
        <h2>待安排任务</h2>
        <p>尚未进入计划的待开始任务，可直接安排到所选日期。</p>
        <ul>
          <li v-for="task in unscheduledTasks" :key="task.id">
            <span>{{ task.title }}</span>
            <button class="pf-btn pf-btn--ghost" type="button" @click="openScheduleTask(task)">
              安排到今日
            </button>
          </li>
        </ul>
      </section>

      <section v-if="dueReviews.length > 0" class="queue-panel">
        <h2>到期复习</h2>
        <ul>
          <li v-for="review in dueReviews" :key="review.id">
            <span>{{ review.content_title }}</span>
            <button class="pf-btn pf-btn--ghost" type="button" @click="openScheduleReview(review)">
              安排复习
            </button>
          </li>
        </ul>
      </section>
      <ActivityListPanel
        :items="activities"
        :loading="loading"
        :project-names="projectNames"
        :show-project="true"
        :show-start="true"
        @create="openCreate"
        @start="startActivity"
        @edit="openEdit"
        @status="changeStatus"
        @delete="removeActivity"
      />
    </div>

    <ActivityFormDialog
      :open="dialogOpen"
      :activity="editingActivity"
      :date="date"
      :projects="projects"
      :preset-project-id="presetProjectId"
      :preset-task-id="presetTaskId"
      :preset-review-item-id="presetReviewItemId"
      @close="dialogOpen = false"
      @saved="onSaved"
    />
  </main>
</template>

<style scoped>
.plans-page {
  min-height: 100%;
  color: var(--ink-1);
}

.plans-container {
  display: flex;
  flex-direction: column;
  gap: 16px;

  width: 100%;
  max-width: var(--page-width-m);
  margin: 0 auto;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 28px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.page-header p {
  max-width: 800px;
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

.date-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 12px;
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

.date-label {
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 600;
}

.timeline-panel {
  padding: 20px 22px;

  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
}

.timeline-panel header h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 650;
}

.timeline-panel header p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12px;
}

.timeline {
  margin: 14px 0 0;
  padding: 0;
  list-style: none;
}

.timeline li {
  display: flex;
  gap: 12px;
  padding-bottom: 16px;
}

.timeline li:last-child {
  padding-bottom: 0;
}

.timeline-time {
  width: 120px;
  flex-shrink: 0;
  text-align: right;
  color: var(--ink-3);
  font-size: 11.5px;
}

.timeline-axis {
  position: relative;
  display: flex;
  width: 12px;
  flex-shrink: 0;
  justify-content: center;
}

.timeline-axis::before {
  position: absolute;
  top: 4px;
  bottom: -16px;

  width: 2px;

  background: var(--line);
  content: "";
}

.timeline li:last-child .timeline-axis::before {
  bottom: 4px;
}

.timeline-dot {
  z-index: 1;

  width: 9px;
  height: 9px;
  margin-top: 5px;

  border-radius: 50%;

  background: var(--brand);
}

.timeline-body {
  min-width: 0;
  flex: 1;
}

.timeline-title {
  display: block;
  color: var(--ink-1);
  font-size: 13px;
  font-weight: 600;
}

.timeline-meta {
  display: block;
  margin-top: 3px;
  color: var(--ink-4);
  font-size: 11.5px;
}

@media (max-width: 760px) {
  .timeline-time {
    width: 88px;
  }
}
</style>
