<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useRoute} from "vue-router";
import {fetchContentAnalysis, fetchProjectAnalysis, fetchProjectPlanAnalysis, type ContentAnalysisData, type PlanAnalysisData, type ProjectAnalysisData} from "../../api/analytics";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import {businessToday} from "../../lib/business-date";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const analysis = ref<ProjectAnalysisData | null>(null);
const contentAnalysis = ref<ContentAnalysisData | null>(null);
const planAnalysis = ref<PlanAnalysisData | null>(null);
const loading = ref(true);
const error = ref("");
const rangeDays = ref(30);

const maxMinutes = computed(() =>
  Math.max(1, ...(analysis.value?.daily_series.map((point) => point.minutes) ?? [1])),
);

function rangeFrom(): string {
  const date = new Date(`${businessToday()}T00:00:00+08:00`);
  date.setDate(date.getDate() - (rangeDays.value - 1));
  return date.toISOString().slice(0, 10);
}

function setRange(days: number): void {
  if (rangeDays.value === days) return;
  rangeDays.value = days;
  void load();
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, analysisData, contentData, planData] = await Promise.all([
      fetchProject(projectId.value),
      fetchProjectAnalysis(projectId.value, {from: rangeFrom(), to: businessToday()}),
      fetchContentAnalysis(projectId.value),
      fetchProjectPlanAnalysis(projectId.value, {from: rangeFrom(), to: businessToday()}),
    ]);
    project.value = projectData;
    analysis.value = analysisData;
    contentAnalysis.value = contentData;
    planAnalysis.value = planData;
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
    <div v-if="loading" class="analysis-loading"><LrSkeleton :height="28" width="240px"/><LrSkeleton :height="200" width="100%"/></div>
    <LrErrorState v-else-if="error && !project" :message="error" @retry="load"/>
    <template v-else-if="project && analysis">
      <RebuildProjectHeader :project="project" section="项目分析" description="学习投入、阶段进度、任务完成和内容掌握情况。"/>

      <div class="analysis-range" role="group" aria-label="分析时间范围">
        <button v-for="option in [{days: 7, label: '近 7 天'}, {days: 30, label: '近 30 天'}, {days: 90, label: '近 90 天'}]" :key="option.days" type="button" :class="{active: rangeDays === option.days}" @click="setRange(option.days)">{{ option.label }}</button>
        <span class="lr-caption">{{ analysis.range.from }} ~ {{ analysis.range.to }}</span>
      </div>

      <div class="analysis-stats">
        <LrCard padding="lg"><span>学习时长</span><strong>{{ formatMinutes(analysis.summary.total_minutes) }}</strong></LrCard>
        <LrCard padding="lg"><span>学习次数</span><strong>{{ analysis.summary.session_count }}</strong></LrCard>
        <LrCard padding="lg"><span>活跃天数</span><strong>{{ analysis.summary.active_days }}</strong></LrCard>
        <LrCard padding="lg"><span>任务完成</span><strong>{{ analysis.task_stats.completed }}/{{ analysis.task_stats.total }}</strong></LrCard>
      </div>

      <LrCard v-if="planAnalysis" padding="lg">
        <div class="section-head"><h2>计划与实际投入</h2><span>完成率 {{ Math.round(planAnalysis.summary.completion_rate * 100) }}%</span></div>
        <div class="plan-compare">
          <div><span>计划时长</span><strong>{{ formatMinutes(planAnalysis.summary.planned_minutes) }}</strong></div>
          <div><span>实际时长</span><strong>{{ formatMinutes(planAnalysis.summary.actual_minutes) }}</strong></div>
          <div><span>差异</span><strong :class="{negative: planAnalysis.summary.variance_minutes < 0}">{{ planAnalysis.summary.variance_minutes >= 0 ? "+" : "" }}{{ formatMinutes(planAnalysis.summary.variance_minutes) }}</strong></div>
          <div><span>计划完成</span><strong>{{ planAnalysis.summary.completed_count }}/{{ planAnalysis.summary.planned_count }}</strong></div>
        </div>
        <p class="lr-caption">仅统计当前项目在所选范围内的学习安排与真实学习记录；任务完成 {{ planAnalysis.summary.task_completed_count }} 个。</p>
      </LrCard>

      <LrCard padding="lg">
        <div class="section-head"><h2>每日学习节奏</h2><span>{{ analysis.range.from }} ~ {{ analysis.range.to }}</span></div>
        <div v-if="analysis.daily_series.length === 0" class="lr-caption">该范围内还没有学习记录。</div>
        <div v-else class="daily-bars">
          <div v-for="point in analysis.daily_series" :key="point.date" class="daily-bar">
            <span :style="{height: `${Math.max(2, Math.round((point.minutes / maxMinutes) * 100))}%`}"/>
            <small>{{ point.date.slice(5) }}</small>
          </div>
        </div>
      </LrCard>

      <div class="analysis-columns">
        <LrCard padding="lg">
          <div class="section-head"><h2>阶段进度</h2><span>{{ analysis.stage_stats.completed }}/{{ analysis.stage_stats.total }} 完成</span></div>
          <div class="stat-list">
            <div><span>待开始</span><strong>{{ analysis.stage_stats.pending }}</strong></div>
            <div><span>进行中</span><strong>{{ analysis.stage_stats.active }}</strong></div>
            <div><span>已完成</span><strong>{{ analysis.stage_stats.completed }}</strong></div>
            <div><span>已跳过</span><strong>{{ analysis.stage_stats.skipped }}</strong></div>
          </div>
        </LrCard>

        <LrCard padding="lg">
          <div class="section-head"><h2>内容掌握</h2><span>{{ contentAnalysis?.summary.assessed_count ?? 0 }}/{{ contentAnalysis?.summary.content_count ?? 0 }} 已评价</span></div>
          <LrEmptyState v-if="!contentAnalysis || contentAnalysis.summary.content_count === 0" title="还没有学习内容" description="在「学习内容」区域添加内容后，这里会展示掌握分布。" compact/>
          <ul v-else class="weak-list">
            <li v-for="item in contentAnalysis.weak_items.slice(0, 6)" :key="item.content_id">
              <strong>{{ item.title }}</strong>
              <span>{{ item.recognized_level === null ? "未评价" : `L${item.recognized_level}` }} · 目标 L{{ item.target_mastery_level ?? "—" }}</span>
            </li>
          </ul>
        </LrCard>
      </div>
    </template>
  </div>
</template>

<style scoped>
.analysis-loading { display: flex; flex-direction: column; gap: 14px; }
.analysis-range { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.analysis-range button { min-height: 34px; padding: 0 12px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-pill); background: var(--lr-surface); color: var(--lr-ink-secondary); font: inherit; font-size: var(--lr-text-xs); cursor: pointer; }
.analysis-range button.active { border-color: var(--lr-brand); background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 700; }
.analysis-stats { display: grid; gap: 12px; grid-template-columns: repeat(4, minmax(0, 1fr)); }
.analysis-stats .lr-card { display: flex; flex-direction: column; gap: 4px; }
.analysis-stats span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.analysis-stats strong { color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-2xl); font-weight: 800; line-height: 1.1; }
.plan-compare { display: grid; gap: 10px; grid-template-columns: repeat(4, minmax(0, 1fr)); margin: 14px 0 8px; }
.plan-compare div { display: flex; flex-direction: column; gap: 4px; padding: 12px; border-radius: var(--lr-radius-md); background: var(--lr-surface-muted); }
.plan-compare span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.plan-compare strong { color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; }
.plan-compare strong.negative { color: var(--lr-warning); }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding-bottom: 8px; border-bottom: 1px solid var(--lr-border-soft); }
.section-head h2 { margin: 0; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; }
.section-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.daily-bars { display: flex; height: 150px; align-items: flex-end; gap: 3px; padding-top: 10px; }
.daily-bar { display: flex; min-width: 0; flex: 1; flex-direction: column; align-items: center; justify-content: flex-end; gap: 4px; height: 100%; }
.daily-bar span { width: 100%; max-width: 18px; border-radius: 6px 6px 0 0; background: var(--lr-brand); }
.daily-bar small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-2xs); white-space: nowrap; transform: rotate(-45deg); }
.analysis-columns { display: grid; gap: 16px; grid-template-columns: repeat(2, minmax(0, 1fr)); }
.stat-list { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-top: 12px; }
.stat-list div { display: flex; align-items: baseline; justify-content: space-between; padding: 10px; border-radius: 14px; background: var(--lr-surface-muted); }
.stat-list span { color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.stat-list strong { color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; }
.weak-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 8px 0 0; list-style: none; }
.weak-list li { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding: 9px 2px; border-bottom: 1px solid var(--lr-border-soft); }
.weak-list strong { color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.weak-list span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
@media (max-width: 760px) { .analysis-stats { grid-template-columns: repeat(2, minmax(0, 1fr)); } .analysis-columns { grid-template-columns: 1fr; } }
</style>
