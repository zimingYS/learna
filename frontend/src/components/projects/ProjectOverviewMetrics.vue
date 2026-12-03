<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {
  fetchContentAnalysis,
  fetchProjectAnalysis,
  type ContentAnalysisData,
  type ProjectAnalysisData,
} from "../../api/analytics";
import {fetchArtifacts} from "../../api/artifact";
import {fetchProjectContents, type ProjectContentItem} from "../../api/contents";
import {describeError} from "../../api/http";
import {fetchReviewItems, type ReviewItem} from "../../api/review";
import {fetchSessions, type SessionItem} from "../../api/sessions";

const props = defineProps<{projectId: string}>();

const loading = ref(true);
const error = ref("");
const analysis = ref<ProjectAnalysisData | null>(null);
const contentAnalysis = ref<ContentAnalysisData | null>(null);
const links = ref<ProjectContentItem[]>([]);
const sessions = ref<SessionItem[]>([]);
const reviews = ref<ReviewItem[]>([]);
const artifactTotal = ref(0);

function dateString(offsetDays: number): string {
  const date = new Date();
  date.setDate(date.getDate() - offsetDays);
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

onMounted(async () => {
  const results = await Promise.allSettled([
    fetchProjectAnalysis(props.projectId, {from: dateString(29), to: dateString(0)}),
    fetchContentAnalysis(props.projectId),
    fetchProjectContents({project_id: props.projectId, page: 1, page_size: 100}),
    fetchSessions({page: 1, page_size: 5, primary_project_id: props.projectId}),
    fetchReviewItems({page: 1, page_size: 100, project_id: props.projectId, status: "active"}),
    fetchArtifacts({page: 1, page_size: 1, project_id: props.projectId}),
  ]);

  if (results[0]?.status === "fulfilled") analysis.value = results[0].value;
  if (results[1]?.status === "fulfilled") contentAnalysis.value = results[1].value;
  if (results[2]?.status === "fulfilled") links.value = results[2].value.items;
  if (results[3]?.status === "fulfilled") sessions.value = results[3].value.items;
  if (results[4]?.status === "fulfilled") reviews.value = results[4].value.items;
  if (results[5]?.status === "fulfilled") artifactTotal.value = results[5].value.total;

  const failed = results.find((result) => result.status === "rejected");
  if (failed?.status === "rejected") {
    error.value = describeError(failed.reason);
  }
  loading.value = false;
});

const taskTotal = computed(() => {
  const stats = analysis.value?.task_stats;
  return stats ? stats.todo + stats.in_progress + stats.blocked + stats.completed : 0;
});
const taskDone = computed(() => analysis.value?.task_stats.completed ?? 0);
const taskRate = computed(() =>
  taskTotal.value > 0 ? Math.round((taskDone.value / taskTotal.value) * 100) : 0,
);

const contentTotal = computed(() => contentAnalysis.value?.summary.content_count ?? links.value.length);
const assessed = computed(() => contentAnalysis.value?.summary.assessed_count ?? 0);
const weak = computed(() => contentAnalysis.value?.summary.weak_count ?? 0);

const dueReviews = computed(() => {
  const endOfToday = new Date();
  endOfToday.setHours(23, 59, 59, 999);

  return reviews.value.filter((item) => {
    if (item.next_review_at === null) return false;
    return new Date(item.next_review_at).getTime() <= endOfToday.getTime();
  }).length;
});

function formatMinutes(minutes: number): string {
  if (minutes < 60) return `${minutes} 分钟`;
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  return rest === 0 ? `${hours} 小时` : `${hours} 小时 ${rest} 分钟`;
}
</script>

<template>
  <section class="overview-metrics">
    <div class="section-head">
      <h2>学习概览</h2>
      <span>近 30 天 · 只读聚合</span>
    </div>

    <p v-if="error" class="error" role="alert">{{ error }}</p>
    <p v-if="loading" class="state">正在整理项目数据…</p>

    <div v-else class="metric-grid">
      <article class="metric-card">
        <span class="metric-label">真实学习投入</span>
        <strong>{{ analysis ? formatMinutes(analysis.summary.total_minutes) : "—" }}</strong>
        <p>{{ analysis?.summary.session_count ?? 0 }} 次活动 · 活跃 {{ analysis?.summary.active_days ?? 0 }} 天</p>
      </article>

      <article class="metric-card">
        <span class="metric-label">规划推进</span>
        <strong>{{ taskTotal > 0 ? `${taskRate}%` : "—" }}</strong>
        <p>{{ taskDone }} / {{ taskTotal }} 个任务 · 阶段 {{ analysis?.stage_stats.completed ?? 0 }} / {{ analysis?.stage_stats.total ?? 0 }}</p>
        <span class="progress"><span :style="{width: `${taskRate}%`}"/></span>
      </article>

      <article class="metric-card">
        <span class="metric-label">内容与掌握</span>
        <strong>{{ assessed }} / {{ contentTotal }}</strong>
        <p>已评估内容 · 薄弱 {{ weak }} 项</p>
        <span class="progress progress--green">
          <span :style="{width: `${contentTotal > 0 ? Math.round((assessed / contentTotal) * 100) : 0}%`}"/>
        </span>
      </article>

      <article class="metric-card">
        <span class="metric-label">复习与成果</span>
        <strong>{{ dueReviews }}</strong>
        <p>今日到期 · {{ artifactTotal }} 项成果</p>
      </article>
    </div>

    <section class="recent-block">
      <h3>近期学习</h3>
      <p v-if="sessions.length === 0" class="state">本项目还没有学习记录。</p>
      <ul v-else>
        <li v-for="session in sessions" :key="session.id">
          <span>{{ session.title?.trim() || "学习活动" }}</span>
          <span>{{ session.duration_minutes }} 分钟</span>
        </li>
      </ul>
    </section>
  </section>
</template>

<style scoped>
.overview-metrics {
  padding: 18px 20px;
  margin-bottom: 18px;
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 12px;
}

.section-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 680;
}

.section-head span {
  color: var(--ink-4);
  font-size: 11.5px;
}

.metric-grid {
  display: grid;
  gap: 12px;
  grid-template-columns: repeat(4, minmax(0, 1fr));
}

.metric-card {
  padding: 14px;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.metric-label {
  color: var(--ink-4);
  font-size: 11.5px;
}

.metric-card strong {
  display: block;
  margin: 7px 0 5px;
  color: var(--ink-1);
  font-size: 24px;
  font-weight: 720;
  letter-spacing: -0.5px;
}

.metric-card p {
  margin: 0;
  color: var(--ink-3);
  font-size: 11px;
  line-height: 1.5;
}

.progress {
  display: block;
  overflow: hidden;
  height: 5px;
  margin-top: 9px;
  border-radius: var(--radius-pill);
  background: #e9eef7;
}

.progress span {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--brand-grad);
}

.progress--green span {
  background: linear-gradient(90deg, #7ce0a8, #22a95a);
}

.recent-block {
  padding-top: 14px;
  margin-top: 14px;
  border-top: 1px solid var(--line);
}

.recent-block h3 {
  margin: 0 0 8px;
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 650;
}

.recent-block ul {
  display: grid;
  gap: 6px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.recent-block li {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  color: var(--ink-3);
  font-size: 12px;
}

.state,
.error {
  margin: 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.error {
  color: var(--rose);
}

@media (max-width: 900px) {
  .metric-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
