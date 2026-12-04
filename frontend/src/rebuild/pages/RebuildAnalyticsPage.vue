<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import {fetchDashboard, fetchProjectAnalysis, fetchReviewLoad, type DashboardData, type ProjectAnalysisData, type ReviewLoadData} from "../../api/analytics";
import {fetchLifeRecords, type LifeRecord, type LifeRecordType} from "../../api/life";
import {describeError} from "../../api/http";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {businessToday} from "../../lib/business-date";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrTabs from "../components/LrTabs.vue";

const tab = ref("study");
const tabs = [
  {value: "study", label: "学习数据"},
  {value: "project", label: "项目分析"},
  {value: "life", label: "生活记录"},
];
const dashboard = ref<DashboardData | null>(null);
const reviewLoad = ref<ReviewLoadData | null>(null);
const projects = ref<ProjectItem[]>([]);
const selectedProjectId = ref("");
const projectAnalysis = ref<ProjectAnalysisData | null>(null);
const lifeRecords = ref<LifeRecord[]>([]);
const loading = ref(true);
const error = ref("");

const projectOptions = computed(() =>
  projects.value.map((project) => ({value: project.id, label: project.name})),
);
const maxDailyMinutes = computed(() =>
  Math.max(1, ...(dashboard.value?.daily_series.map((point) => point.minutes) ?? [1])),
);
const lifeTypeLabels: Record<LifeRecordType, string> = {
  sleep: "睡眠",
  exercise: "运动",
  meal: "饮食",
  body: "身体",
};
const groupedLife = computed(() =>
  (["sleep", "exercise", "meal", "body"] as LifeRecordType[])
    .map((type) => ({
      type,
      label: lifeTypeLabels[type],
      items: lifeRecords.value.filter((record) => record.record_type === type),
    }))
    .filter((group) => group.items.length > 0),
);

function rangeFrom(): string {
  const date = new Date(`${businessToday()}T00:00:00+08:00`);
  date.setDate(date.getDate() - 29);
  return date.toISOString().slice(0, 10);
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const from = rangeFrom();
    const to = businessToday();
    const [dashboardData, reviewData, projectData, sleep, exercise, meal, body] = await Promise.all([
      fetchDashboard({from, to}),
      fetchReviewLoad(),
      fetchProjects({page: 1, page_size: 100}),
      fetchLifeRecords({type: "sleep", from, to, page: 1, page_size: 100}),
      fetchLifeRecords({type: "exercise", from, to, page: 1, page_size: 100}),
      fetchLifeRecords({type: "meal", from, to, page: 1, page_size: 100}),
      fetchLifeRecords({type: "body", from, to, page: 1, page_size: 100}),
    ]);
    dashboard.value = dashboardData;
    reviewLoad.value = reviewData;
    projects.value = projectData.items;
    if (!selectedProjectId.value) selectedProjectId.value = projectData.items[0]?.id ?? "";
    if (selectedProjectId.value) {
      projectAnalysis.value = await fetchProjectAnalysis(selectedProjectId.value, {from, to});
    }
    lifeRecords.value = [...sleep.items, ...exercise.items, ...meal.items, ...body.items].sort((left, right) =>
      (right.record_date ?? "").localeCompare(left.record_date ?? ""),
    );
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

watch(selectedProjectId, async (projectId) => {
  if (!projectId) return;
  try {
    projectAnalysis.value = await fetchProjectAnalysis(projectId, {from: rangeFrom(), to: businessToday()});
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
});

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <LrPageHeader eyebrow="数据分析" title="数据分析" description="近 30 天学习投入与生活记录，帮助你判断节奏是否可持续。"/>
    <LrErrorState v-if="error" :message="error" @retry="load"/>
    <LrCard v-if="!loading" padding="lg">
      <LrTabs :tabs="tabs" :model-value="tab" aria-label="数据分析分区" @update="tab = $event"/>
    </LrCard>

    <div v-if="loading" class="analytics-loading"><LrSkeleton :height="90" width="100%"/><LrSkeleton :height="220" width="100%"/></div>

    <template v-else-if="tab === 'study' && dashboard">
      <div class="analytics-stats">
        <LrCard padding="lg"><span>总学习时长</span><strong>{{ formatMinutes(dashboard.summary.total_minutes) }}</strong></LrCard>
        <LrCard padding="lg"><span>学习次数</span><strong>{{ dashboard.summary.session_count }}</strong></LrCard>
        <LrCard padding="lg"><span>活跃天数</span><strong>{{ dashboard.summary.active_days }}</strong></LrCard>
        <LrCard padding="lg"><span>活跃项目</span><strong>{{ dashboard.summary.active_project_count }}</strong></LrCard>
      </div>

      <LrCard padding="lg">
        <div class="group-head"><h2>每日学习节奏</h2><span>{{ dashboard.range.from }} ~ {{ dashboard.range.to }}</span></div>
        <div v-if="dashboard.daily_series.length === 0" class="lr-caption">该范围内还没有学习记录。</div>
        <div v-else class="daily-bars">
          <div v-for="point in dashboard.daily_series" :key="point.date" class="daily-bar">
            <span class="daily-fill" :style="{height: `${Math.max(2, Math.round((point.minutes / maxDailyMinutes) * 100))}%`}"/>
            <small>{{ point.date.slice(5) }}</small>
          </div>
        </div>
      </LrCard>

      <LrCard padding="lg">
        <div class="group-head"><h2>活跃项目</h2><span>{{ dashboard.active_projects.length }} 个</span></div>
        <LrEmptyState v-if="dashboard.active_projects.length === 0" title="暂无活跃项目" description="开始一次项目学习后会在这里统计。" compact/>
        <ul v-else class="project-list">
          <li v-for="project in dashboard.active_projects" :key="project.project_id">
            <strong>{{ project.name }}</strong>
            <span>{{ formatMinutes(project.minutes) }} · {{ project.session_count }} 次</span>
          </li>
        </ul>
      </LrCard>

      <LrCard v-if="reviewLoad" padding="lg">
        <div class="group-head"><h2>复习负荷</h2><span>当前</span></div>
        <div class="review-load">
          <div><strong>{{ reviewLoad.summary.overdue }}</strong><span>逾期</span></div>
          <div><strong>{{ reviewLoad.summary.due_today }}</strong><span>今日到期</span></div>
          <div><strong>{{ reviewLoad.summary.next_7_days }}</strong><span>未来 7 天</span></div>
          <div><strong>{{ reviewLoad.summary.active_total }}</strong><span>活跃复习项</span></div>
        </div>
      </LrCard>
    </template>

    <template v-else-if="tab === 'project'">
      <LrCard padding="lg">
        <div class="project-picker">
          <LrSelect id="analytics-project" v-model="selectedProjectId" :options="projectOptions" placeholder="选择项目"/>
        </div>
      </LrCard>
      <template v-if="projectAnalysis">
        <div class="analytics-stats">
          <LrCard padding="lg"><span>学习时长</span><strong>{{ formatMinutes(projectAnalysis.summary.total_minutes) }}</strong></LrCard>
          <LrCard padding="lg"><span>学习次数</span><strong>{{ projectAnalysis.summary.session_count }}</strong></LrCard>
          <LrCard padding="lg"><span>任务完成</span><strong>{{ projectAnalysis.task_stats.completed }}/{{ projectAnalysis.task_stats.total }}</strong></LrCard>
          <LrCard padding="lg"><span>阶段完成</span><strong>{{ projectAnalysis.stage_stats.completed }}/{{ projectAnalysis.stage_stats.total }}</strong></LrCard>
        </div>
        <LrCard padding="lg">
          <div class="group-head"><h2>任务状态</h2><span>{{ projectAnalysis.project.name }}</span></div>
          <div class="review-load">
            <div><strong>{{ projectAnalysis.task_stats.todo }}</strong><span>待开始</span></div>
            <div><strong>{{ projectAnalysis.task_stats.in_progress }}</strong><span>进行中</span></div>
            <div><strong>{{ projectAnalysis.task_stats.blocked }}</strong><span>阻塞</span></div>
            <div><strong>{{ projectAnalysis.task_stats.completed }}</strong><span>已完成</span></div>
          </div>
        </LrCard>
      </template>
      <LrEmptyState v-else title="选择项目查看分析" description="选择项目后展示学习时长、任务与阶段统计。"/>
    </template>

    <template v-else-if="tab === 'life'">
      <LrEmptyState v-if="groupedLife.length === 0" title="近 30 天没有生活记录" description="记录睡眠、运动、饮食或身体数据后会在这里汇总。" />
      <LrCard v-for="group in groupedLife" v-else :key="group.type" padding="lg">
        <div class="group-head"><h2>{{ group.label }}</h2><span>{{ group.items.length }} 条</span></div>
        <ul class="life-list">
          <li v-for="record in group.items" :key="record.id">
            <strong>{{ record.record_date ?? record.measured_at?.slice(0, 10) ?? "未标日期" }}</strong>
            <span v-if="record.duration_minutes">{{ formatMinutes(record.duration_minutes) }}</span>
            <span v-if="record.exercise_type">{{ record.exercise_type }}</span>
            <span v-if="record.weight_kg">{{ record.weight_kg }} kg</span>
            <span v-if="record.content">{{ record.content }}</span>
          </li>
        </ul>
      </LrCard>
    </template>
  </div>
</template>

<style scoped>
.analytics-loading { display: flex; flex-direction: column; gap: 12px; margin-top: 14px; }
.analytics-stats { display: grid; gap: 12px; grid-template-columns: repeat(4, minmax(0, 1fr)); }
.analytics-stats .lr-card { display: flex; flex-direction: column; gap: 4px; }
.analytics-stats span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.analytics-stats strong { color: var(--lr-ink); font-size: var(--lr-text-xl); font-weight: 500; }
.group-head { display: flex; align-items: baseline; justify-content: space-between; padding-bottom: 6px; border-bottom: 1px solid var(--lr-border-soft); }
.group-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 700; }
.group-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.daily-bars { display: flex; height: 150px; align-items: flex-end; gap: 3px; padding-top: 10px; }
.daily-bar { display: flex; min-width: 0; flex: 1; flex-direction: column; align-items: center; justify-content: flex-end; gap: 4px; height: 100%; }
.daily-fill { width: 100%; max-width: 18px; border-radius: 3px 3px 0 0; background: var(--lr-brand); }
.daily-bar small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-2xs); white-space: nowrap; transform: rotate(-45deg); }
.project-list, .life-list { display: flex; flex-direction: column; gap: 2px; padding: 0; margin: 8px 0 0; list-style: none; }
.project-list li, .life-list li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; padding: 8px 4px; border-bottom: 1px solid var(--lr-border-soft); }
.project-list strong, .life-list strong { color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.project-list span, .life-list span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.review-load { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 8px; padding-top: 10px; }
.review-load div { display: flex; flex-direction: column; gap: 2px; }
.review-load strong { color: var(--lr-ink); font-size: var(--lr-text-lg); font-weight: 500; }
.review-load span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.project-picker { max-width: 320px; }
@media (max-width: 760px) { .analytics-stats { grid-template-columns: repeat(2, minmax(0, 1fr)); } .review-load { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
</style>
