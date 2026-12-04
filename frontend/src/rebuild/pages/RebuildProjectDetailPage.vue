<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useRoute, useRouter} from "vue-router";
import {fetchProjectAnalysis, fetchReviewLoad, type ProjectAnalysisData} from "../../api/analytics";
import {fetchProjectContents} from "../../api/contents";
import {

  fetchGoals,
  fetchMilestones,
  fetchRoadmaps,
  fetchStages,
  fetchTaskSummaries,
  fetchTasks,
  type GoalItem,
  type MilestoneItem,
  type RoadmapItem,
  type StageItem,
  type TaskItem,
  type TaskSummaryItem,
} from "../../api/planning";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {fetchProposals} from "../../api/proposals";
import {fetchScheduledActivities, type ScheduledActivity} from "../../api/schedule";
import {fetchProjectSetupProgress} from "../../api/setupProgress";
import {fetchSessions, type SessionItem} from "../../api/sessions";
import {describeError} from "../../api/http";
import {businessToday} from "../../lib/business-date";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import {STAGE_STATUS_LABELS, TASK_STATUS_LABELS} from "../../views/planning/planning-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";

const route = useRoute();
const router = useRouter();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const summary = ref<TaskSummaryItem | null>(null);
const contentsCount = ref(0);
const due = ref(0);
const overdue = ref(0);
const drafts = ref(0);
const todayActivities = ref<ScheduledActivity[]>([]);
const sessions = ref<SessionItem[]>([]);
const roadmaps = ref<RoadmapItem[]>([]);
const stages = ref<StageItem[]>([]);
const goals = ref<GoalItem[]>([]);

const milestones = ref<MilestoneItem[]>([]);
const tasks = ref<TaskItem[]>([]);
const analysis = ref<ProjectAnalysisData | null>(null);
const loading = ref(true);
const error = ref("");

const setupUnfinished = ref(false);

const currentRoadmap = computed(() => roadmaps.value.find((item) => item.status === "active") ?? roadmaps.value[0] ?? null);
const sortedStages = computed(() => [...stages.value].sort((left, right) => left.sequence_no - right.sequence_no));
const currentStage = computed(() =>
  sortedStages.value.find((stage) => stage.status === "active") ??
  sortedStages.value.find((stage) => stage.status === "pending") ??
  sortedStages.value.at(-1) ??
  null,
);
const nextStage = computed(() => {
  if (!currentStage.value) return null;
  return sortedStages.value.find((stage) => stage.sequence_no > currentStage.value!.sequence_no && stage.status === "pending") ?? null;
});
const projectOutcome = computed(() => {
  if (!project.value?.outcome_title) return null;
  return {
    title: project.value.outcome_title,
    description: project.value.outcome_description,
    targetAt: project.value.outcome_target_at,
  };
});
const stageGoals = computed(() => {
  if (!currentStage.value) return [];
  return goals.value.filter(
    (goal) => goal.status === "active" && goal.stage_id === currentStage.value!.id,
  );
});
const stageTasks = computed(() => {
  if (!currentStage.value) return [];
  return tasks.value.filter((task) => task.stage_id === currentStage.value!.id && task.status !== "cancelled");
});
const openStageTasks = computed(() => stageTasks.value.filter((task) => task.status !== "completed"));
const stageMilestones = computed(() => {
  if (!currentStage.value) return [];
  return milestones.value.filter((item) => item.stage_id === currentStage.value!.id);
});
const stageProgress = computed(() => {
  if (stageTasks.value.length === 0) return 0;
  const done = stageTasks.value.filter((task) => task.status === "completed").length;
  return Math.round((done / stageTasks.value.length) * 100);
});
const todayTasks = computed(() => todayActivities.value.filter((activity) => activity.status !== "cancelled"));
const totalMinutes = computed(() => analysis.value?.summary.total_minutes ?? 0);
const pendingMilestones = computed(() => stageMilestones.value.filter((item) => item.status !== "completed" && item.status !== "skipped").length);
const setupChecklist = computed(() => [
  {label: "项目最终成果", done: Boolean(project.value?.outcome_title)},
  {label: "阶段规划", done: Boolean(currentRoadmap.value)},
  {label: "当前阶段目标", done: stageGoals.value.length > 0},
  {label: "学习任务", done: tasks.value.length > 0},
  {label: "学习安排", done: todayActivities.value.length > 0},
]);

function taskTone(status: TaskItem["status"]): "neutral" | "info" | "success" | "warning" {
  if (status === "completed") return "success";
  if (status === "in_progress") return "info";
  if (status === "blocked") return "warning";
  return "neutral";
}

function openSchedule(): void {
  void router.push(`/dashboard?schedule=task&project_id=${projectId.value}`);
}

function openExecution(taskId?: string): void {
  const query = taskId ? `?task_id=${taskId}` : "";
  void router.push(`/projects/${projectId.value}/execute${query}`);
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  const today = businessToday();
  const from = new Date(`${today}T00:00:00+08:00`);
  from.setDate(from.getDate() - 29);
  try {
    const [
      projectData,
      contentData,
      sessionData,
      reviewData,
      proposalData,
      summaryData,
      activityData,
      roadmapData,
      analysisData,
      setupProgress,
    ] = await Promise.all([
      fetchProject(projectId.value),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 1}),
      fetchSessions({page: 1, page_size: 5, primary_project_id: projectId.value}),
      fetchReviewLoad(),
      fetchProposals({project_id: projectId.value, status: "pending", page_size: 1}),
      fetchTaskSummaries([projectId.value]),
      fetchScheduledActivities({from: today, to: today, project_id: projectId.value}),
      fetchRoadmaps(projectId.value, 1, 20),
      fetchProjectAnalysis(projectId.value, {from: from.toISOString().slice(0, 10), to: today}),
      fetchProjectSetupProgress(projectId.value).catch(() => null),
    ]);
    project.value = projectData;
    setupUnfinished.value = Boolean(
      setupProgress?.updated_at && setupProgress.current_step !== "completed",
    );
    contentsCount.value = contentData.total;
    sessions.value = sessionData.items;
    due.value = reviewData.items.filter((item) => item.project_id === projectId.value && !item.overdue && item.days_until === 0).length;
    overdue.value = reviewData.items.filter((item) => item.project_id === projectId.value && item.overdue).length;
    drafts.value = proposalData.total;
    summary.value = summaryData.items[0] ?? null;
    todayActivities.value = activityData.items;
    roadmaps.value = roadmapData.items;
    analysis.value = analysisData;

    const roadmap = currentRoadmap.value;
    if (!roadmap) {
      stages.value = [];
      return;
    }
    const [stageData, goalData, milestoneData, taskData] = await Promise.all([
      fetchStages(projectId.value, roadmap.id),
      fetchGoals(projectId.value, 1, 100),
      fetchMilestones(projectId.value, {page: 1, page_size: 200}),
      fetchTasks(projectId.value, {page: 1, page_size: 200}),
    ]);
    stages.value = stageData.items;
    goals.value = goalData.items;
    milestones.value = milestoneData.items;
    tasks.value = taskData.items;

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
      <LrSkeleton :height="28" width="240px"/>
      <LrSkeleton :height="120" width="100%"/>
      <LrSkeleton :height="260" width="100%"/>
    </div>
    <LrErrorState v-else-if="error && !project" :message="error" @retry="load"/>
    <template v-else-if="project">
      <RebuildProjectHeader
        :project="project"
        section="概览"
        description="从项目最终成果出发，推进当前阶段、阶段目标与下一步任务。"
        :current-stage="currentStage?.name"
      >
        <template #actions>
          <LrButton variant="secondary" @click="openSchedule">安排今日</LrButton>
          <LrButton variant="primary" @click="openExecution()">开始学习</LrButton>
        </template>
      </RebuildProjectHeader>

      <LrCard v-if="setupUnfinished" padding="sm" class="setup-banner">
        <span>初始化尚未完成，已确认的内容不会丢失。</span>
        <RouterLink class="lr-link" :to="`/projects/${project.id}/initialize`">继续初始化 →</RouterLink>
      </LrCard>

      <p v-if="error" class="overview-warning" role="alert">部分项目数据暂时不可用，已展示其余内容。</p>

      <LrCard padding="lg" class="outcome-card">
        <p class="outcome-kicker">项目最终成果</p>
        <h2>{{ projectOutcome?.title ?? "还没有定义项目最终成果" }}</h2>
        <p v-if="projectOutcome?.description" class="outcome-note">{{ projectOutcome.description }}</p>
        <p v-if="projectOutcome?.targetAt" class="outcome-note">期望达成：{{ projectOutcome.targetAt.slice(0, 10) }}</p>
        <p class="outcome-meta">
          所有阶段目标都应服务于这个长期成果；阶段目标在「规划」中维护。
          <RouterLink class="lr-link" :to="`/projects/${project.id}/settings#outcome`">去设置 →</RouterLink>
        </p>
      </LrCard>

      <div class="overview-stats">
        <LrCard padding="lg"><span>当前阶段</span><strong>{{ currentStage?.name ?? "未规划" }}</strong><small>{{ currentStage ? STAGE_STATUS_LABELS[currentStage.status] : "先创建阶段" }}</small></LrCard>
        <LrCard padding="lg"><span>未完成任务</span><strong>{{ openStageTasks.length }}</strong><small>当前阶段</small></LrCard>
        <LrCard padding="lg"><span>累计学习</span><strong>{{ formatMinutes(totalMinutes) }}</strong><small>近 30 天</small></LrCard>
        <LrCard padding="lg"><span>待复习</span><strong>{{ due + overdue }}</strong><small>{{ overdue }} 项逾期</small></LrCard>
      </div>

      <LrCard padding="lg" class="setup-completeness">
        <div class="subsection-head">
          <h2>项目规划完善情况</h2>
          <RouterLink class="lr-link" :to="`/projects/${project.id}/initialize`">继续完善项目 →</RouterLink>
        </div>
        <ul class="completeness-list">
          <li v-for="item in setupChecklist" :key="item.label" :class="{done: item.done}">
            <span class="completeness-mark" aria-hidden="true">{{ item.done ? "✓" : "·" }}</span>
            <span>{{ item.label }}</span>
            <em>{{ item.done ? "已设置" : "待完善" }}</em>
          </li>
        </ul>
      </LrCard>

      <div class="overview-columns">
        <section class="overview-main">
          <LrCard padding="lg" class="stage-card">
            <div class="stage-head">
              <div>
                <p class="section-kicker">当前阶段</p>
                <h2>{{ currentStage?.name ?? "还没有阶段" }}</h2>
              </div>
              <LrBadge :tone="currentStage?.status === 'active' ? 'success' : 'neutral'">
                {{ currentStage ? STAGE_STATUS_LABELS[currentStage.status] : "未规划" }}
              </LrBadge>
            </div>

            <div v-if="currentStage" class="stage-progress">
              <div class="stage-progress__bar"><span :style="{width: `${stageProgress}%`}"/></div>
              <span>{{ stageProgress }}% · {{ stageTasks.filter((task) => task.status === 'completed').length }}/{{ stageTasks.length }} 任务</span>
            </div>

            <LrEmptyState v-if="!currentStage" title="还没有阶段规划" description="在「规划」中创建第一个阶段，并把可执行目标放进阶段。">
              <template #actions><LrButton variant="primary" @click="router.push(`/projects/${project.id}/goals`)">去规划</LrButton></template>
            </LrEmptyState>

            <template v-else>
              <div class="subsection">
                <div class="subsection-head"><h3>阶段目标</h3><RouterLink class="lr-link" :to="`/projects/${project.id}/goals`">管理目标 →</RouterLink></div>
                <LrEmptyState v-if="stageGoals.length === 0" title="这个阶段还没有目标" description="阶段目标是这一阶段要取得的能力或结果。" compact/>
                <ul v-else class="goal-list">
                  <li v-for="goal in stageGoals" :key="goal.id">
                    <span class="goal-dot" aria-hidden="true"/>
                    <div><strong>{{ goal.title }}</strong><small v-if="goal.description">{{ goal.description }}</small></div>
                    <LrBadge tone="neutral">{{ goal.status === "active" ? "进行中" : goal.status === "achieved" ? "已完成" : "已取消" }}</LrBadge>
                  </li>
                </ul>
              </div>

              <div class="subsection">
                <div class="subsection-head"><h3>阶段里程碑</h3><span class="lr-caption">{{ pendingMilestones }} 项待完成</span></div>
                <LrEmptyState v-if="stageMilestones.length === 0" title="暂无里程碑" description="里程碑用于标记阶段中的关键检查点。" compact/>
                <ul v-else class="milestone-list">
                  <li v-for="milestone in stageMilestones" :key="milestone.id">
                    <span :class="['milestone-mark', {'is-done': milestone.status === 'completed'}]" aria-hidden="true"/>
                    <strong>{{ milestone.title }}</strong>
                    <span>{{ milestone.status }}</span>
                  </li>
                </ul>
              </div>

              <div class="subsection">
                <div class="subsection-head"><h3>阶段任务</h3><RouterLink class="lr-link" :to="`/projects/${project.id}/tasks`">查看全部任务 →</RouterLink></div>
                <LrEmptyState v-if="openStageTasks.length === 0" title="当前阶段没有待完成任务" description="创建任务并安排到今日计划后开始学习。" compact/>
                <ul v-else class="task-list">
                  <li v-for="task in openStageTasks.slice(0, 5)" :key="task.id">
                    <span class="task-priority">P{{ task.priority }}</span>
                    <div><strong>{{ task.title }}</strong><small>{{ task.due_at ? `截止 ${task.due_at.slice(0, 10)}` : "未设截止时间" }} · {{ task.estimated_minutes ? formatMinutes(task.estimated_minutes) : "未估时" }}</small></div>
                    <LrBadge :tone="taskTone(task.status)">{{ TASK_STATUS_LABELS[task.status] }}</LrBadge>
                    <LrButton size="sm" variant="ghost" @click="openExecution(task.id)">去学习</LrButton>
                  </li>
                </ul>
              </div>
            </template>
          </LrCard>

          <LrCard v-if="nextStage" padding="lg" class="next-stage-card">
            <p class="section-kicker">下一阶段</p>
            <h2>{{ nextStage.name }}</h2>
            <p class="lr-muted">当前阶段完成后进入。阶段目标与里程碑可在规划中提前准备。</p>
            <RouterLink class="lr-link" :to="`/projects/${project.id}/goals`">查看规划 →</RouterLink>
          </LrCard>
        </section>

        <aside class="overview-side">
          <LrCard padding="lg">
            <div class="subsection-head"><h2>今日安排</h2><LrButton size="sm" variant="secondary" @click="openSchedule">+ 安排</LrButton></div>
            <ul v-if="todayTasks.length > 0" class="today-list">
              <li v-for="activity in todayTasks" :key="activity.id">
                <span class="today-dot" aria-hidden="true"/>
                <div><strong>{{ activity.title || "计划任务" }}</strong><small>{{ activity.planned_minutes }} 分钟 · {{ activity.status }}</small></div>
                <RouterLink class="lr-link" :to="`/projects/${project.id}/execute${activity.task_id ? `?task_id=${activity.task_id}` : ''}`">开始</RouterLink>
              </li>
            </ul>
            <p v-else class="side-empty">今天还没有安排任务。安排一项任务后，学习执行会进入今日计划。</p>
          </LrCard>

          <LrCard padding="lg">
            <h2>需要关注</h2>
            <ul class="attention-list">
              <li><strong>{{ overdue }}</strong><span>逾期复习</span><RouterLink class="lr-link" :to="`/projects/${project.id}/mastery`">处理 →</RouterLink></li>
              <li><strong>{{ drafts }}</strong><span>AI 待确认提案</span><RouterLink class="lr-link" :to="`/projects/${project.id}/ai-drafts`">查看 →</RouterLink></li>
              <li><strong>{{ pendingMilestones }}</strong><span>近期里程碑</span><RouterLink class="lr-link" :to="`/projects/${project.id}/goals`">查看 →</RouterLink></li>
            </ul>
          </LrCard>

          <LrCard padding="lg">
            <div class="subsection-head"><h2>最近学习</h2><RouterLink class="lr-link" :to="`/projects/${project.id}/execute`">去学习 →</RouterLink></div>
            <ul v-if="sessions.length > 0" class="session-list">
              <li v-for="session in sessions.slice(0, 3)" :key="session.id">
                <strong>{{ session.title || "学习活动" }}</strong>
                <small>{{ session.started_at.slice(0, 10) }} · {{ formatMinutes(session.duration_minutes) }}</small>
              </li>
            </ul>
            <p v-else class="side-empty">完成一次学习后，这里会出现最近记录。</p>
          </LrCard>
        </aside>
      </div>
    </template>
  </div>
</template>

<style scoped>
.project-loading { display: flex; flex-direction: column; gap: 14px; }
.overview-warning { margin: 0; color: var(--lr-warning); font-size: var(--lr-text-sm); }
.setup-banner { display: flex; align-items: center; justify-content: space-between; gap: 12px; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.completeness-list { display: grid; gap: 6px 18px; padding: 0; margin: 10px 0 0; list-style: none; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); }
.completeness-list li { display: flex; align-items: center; gap: 7px; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.completeness-list li em { margin-left: auto; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); font-style: normal; }
.completeness-list li.done .completeness-mark { background: var(--lr-brand); color: var(--lr-on-accent); border-color: var(--lr-brand); }
.completeness-mark { display: inline-flex; width: 20px; height: 20px; align-items: center; justify-content: center; border: 1px solid var(--lr-border); border-radius: 50%; font-size: var(--lr-text-xs); }
.outcome-card { border-color: transparent; background: var(--lr-brand-soft); }
.outcome-kicker { margin: 0 0 4px; color: var(--lr-brand-strong); font-size: var(--lr-text-xs); font-weight: 800; letter-spacing: 0.1em; text-transform: uppercase; }
.outcome-card h2 { margin: 0; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-2xl); font-weight: 800; line-height: 1.2; }
.outcome-note { margin: 6px 0 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.outcome-meta { margin: 10px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.overview-stats { display: grid; gap: 12px; grid-template-columns: repeat(4, minmax(0, 1fr)); }
.overview-stats .lr-card { display: flex; flex-direction: column; gap: 3px; }
.overview-stats span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.overview-stats strong { overflow: hidden; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; line-height: 1.15; text-overflow: ellipsis; white-space: nowrap; }
.overview-stats small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.is-danger { color: var(--lr-danger) !important; }
.overview-columns { display: grid; align-items: start; gap: 16px; grid-template-columns: minmax(0, 1.55fr) minmax(300px, 0.8fr); }
.overview-main, .overview-side { display: flex; flex-direction: column; gap: 16px; }
.stage-head, .subsection-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; }
.section-kicker { margin: 0 0 3px; color: var(--lr-brand-strong); font-size: var(--lr-text-xs); font-weight: 800; letter-spacing: 0.09em; text-transform: uppercase; }
.stage-card h2, .next-stage-card h2, .overview-side h2 { margin: 0; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; }
.stage-progress { display: flex; align-items: center; gap: 10px; margin: 14px 0; }
.stage-progress__bar { height: 9px; flex: 1; overflow: hidden; border-radius: 999px; background: var(--lr-surface-muted); }
.stage-progress__bar span { display: block; height: 100%; border-radius: 999px; background: var(--lr-brand); }
.stage-progress > span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); white-space: nowrap; }
.subsection { margin-top: 20px; }
.subsection-head h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 800; }
.goal-list, .milestone-list, .task-list, .today-list, .attention-list, .session-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 10px 0 0; list-style: none; }
.goal-list li, .milestone-list li, .task-list li, .today-list li, .attention-list li, .session-list li { display: flex; align-items: flex-start; gap: 9px; padding: 9px 2px; border-bottom: 1px solid var(--lr-border-soft); }
.goal-list li:last-child, .milestone-list li:last-child, .task-list li:last-child, .today-list li:last-child, .attention-list li:last-child, .session-list li:last-child { border-bottom: 0; }
.goal-dot, .today-dot { width: 8px; height: 8px; flex-shrink: 0; margin-top: 5px; border-radius: 50%; background: var(--lr-brand); }
.goal-list li > div, .today-list li > div { min-width: 0; flex: 1; }
.goal-list strong, .task-list strong, .today-list strong, .session-list strong { display: block; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.goal-list small, .task-list small, .today-list small, .session-list small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.milestone-mark { width: 9px; height: 9px; flex-shrink: 0; margin-top: 4px; border: 2px solid var(--lr-brand); border-radius: 50%; }
.milestone-mark.is-done { background: var(--lr-brand); }
.milestone-list strong { flex: 1; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 600; }
.milestone-list span:last-child { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.task-priority { padding: 2px 7px; border-radius: 999px; background: var(--lr-accent-soft); color: var(--lr-accent-strong); font-size: var(--lr-text-xs); font-weight: 800; }
.task-list li > div { min-width: 0; flex: 1; }
.next-stage-card { background: var(--lr-surface-muted); }
.next-stage-card p { margin: 4px 0 8px; }
.attention-list li { align-items: center; }
.attention-list strong { width: 28px; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; }
.attention-list span { flex: 1; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.side-empty { margin: 10px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); line-height: 1.65; }
@media (max-width: 1040px) { .overview-stats { grid-template-columns: repeat(2, minmax(0, 1fr)); } .overview-columns { grid-template-columns: 1fr; } }
@media (max-width: 560px) { .overview-stats { grid-template-columns: 1fr; } }
</style>
