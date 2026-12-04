<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRoute} from "vue-router";
import {createAnalysis, fetchAiStatus, type AiAnalysisResult, type AiStatus} from "../../api/ai";
import {fetchContents, fetchProjectContents, type ContentItem, type ProjectContentItem} from "../../api/contents";
import {fetchAssessments, confirmAssessment, rejectAssessment, type MasteryAssessmentItem} from "../../api/mastery";
import {fetchTaskSummaries, type TaskSummaryItem} from "../../api/planning";
import {acceptProposal, fetchProposals, rejectProposal, type ProposalItem} from "../../api/proposals";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {fetchReviewLoad, type ReviewLoadItem} from "../../api/analytics";
import {fetchSessions, type SessionItem} from "../../api/sessions";
import {describeError} from "../../api/http";
import {businessDate, businessToday} from "../../lib/business-date";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDrawer from "../components/LrDrawer.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import RebuildProjectTabs from "../components/RebuildProjectTabs.vue";

type RecStatus = "pending" | "adopted" | "ignored";
type Recommendation = {
  id: string;
  kind: "proposal" | "mastery";
  title: string;
  category: string;
  description: string;
  status: RecStatus;
  priority: "high" | "medium" | "low";
  impact: string;
  proposal?: ProposalItem;
  assessment?: MasteryAssessmentItem;
};

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const aiStatus = ref<AiStatus | null>(null);
const analysis = ref<AiAnalysisResult | null>(null);
const proposals = ref<ProposalItem[]>([]);
const assessments = ref<MasteryAssessmentItem[]>([]);
const projectContents = ref<ProjectContentItem[]>([]);
const contents = ref<ContentItem[]>([]);
const reviews = ref<ReviewLoadItem[]>([]);
const sessions = ref<SessionItem[]>([]);
const taskSummary = ref<TaskSummaryItem | null>(null);
const loading = ref(true);
const analyzing = ref(false);
const error = ref("");
const tab = ref<"all" | RecStatus>("all");
const selected = ref<Recommendation | null>(null);
const detailOpen = ref(false);
const actionId = ref("");

const contentById = computed(() => new Map(contents.value.map((item) => [item.id, item])));
const projectContentById = computed(() => new Map(projectContents.value.map((item) => [item.id, item])));
const aiAssessments = computed(() => assessments.value.filter((item) => item.assessment_method.startsWith("ai:") && !item.confirmed_at && !item.rejected_at));
const activeReviews = computed(() => reviews.value.filter((item) => item.overdue || item.days_until <= 7));
const recentSessions = computed(() => sessions.value.filter((item) => item.started_at.slice(0, 10) >= businessDate(-7)));

const recommendations = computed<Recommendation[]>(() => {
  const proposalRecs = proposals.value.map((item) => {
    const title = item.payload.action === "create_task"
      ? (item.payload.title ?? "新增学习任务")
      : item.payload.action === "cancel"
        ? "取消一项学习安排"
        : "调整学习安排";
    return {
      id: `proposal:${item.id}`,
      kind: "proposal" as const,
      title,
      category: item.proposal_type === "roadmap_change" ? "计划调整" : "学习计划",
      description: item.reason,
      status: item.status === "pending" && !item.is_expired ? "pending" as const : item.status === "rejected" || item.status === "expired" ? "ignored" as const : "adopted" as const,
      priority: item.proposal_type === "roadmap_change" ? "high" as const : "medium" as const,
      impact: item.target_type,
      proposal: item,
    };
  });
  const masteryRecs = aiAssessments.value.map((item) => {
    const content = projectContentById.value.get(item.project_content_id);
    const title = content ? contentById.value.get(content.content_id)?.title : "学习内容";
    return {
      id: `mastery:${item.id}`,
      kind: "mastery" as const,
      title: `掌握度建议：${title ?? "学习内容"}`,
      category: "薄弱项诊断",
      description: item.assessment_reason || "AI 根据近期学习证据提出掌握度评价建议。",
      status: "pending" as const,
      priority: item.evidence_adequacy === "insufficient" ? "medium" as const : "high" as const,
      impact: "掌握度评价",
      assessment: item,
    };
  });
  return [...proposalRecs, ...masteryRecs].sort((left, right) => left.status.localeCompare(right.status));
});
const pendingRecommendations = computed(() => recommendations.value.filter((item) => item.status === "pending"));
const visibleRecommendations = computed(() => recommendations.value.filter((item) => tab.value === "all" || item.status === tab.value));
const planAdjustments = computed(() => pendingRecommendations.value.filter((item) => item.category.includes("计划")).length);

const analysisDimensions = computed(() => [
  {
    key: "trend",
    title: "学习趋势",
    detail: recentSessions.value.length > 0 ? `近 7 天 ${recentSessions.value.length} 次学习 · ${formatMinutes(recentSessions.value.reduce((sum, item) => sum + item.duration_minutes, 0))}` : "近 7 天暂无学习记录",
    status: recentSessions.value.length > 0 ? "基本稳定" : "暂无数据",
    tone: "neutral" as const,
  },
  {
    key: "mastery",
    title: "掌握度分析",
    detail: aiAssessments.value.length > 0 ? `${aiAssessments.value.length} 条 AI 掌握度草案待确认` : "暂无 AI 掌握度草案，继续积累学习证据",
    status: aiAssessments.value.length > 0 ? "存在薄弱项" : "持续观察",
    tone: aiAssessments.value.length > 0 ? "warning" as const : "neutral" as const,
  },
  {
    key: "plan",
    title: "计划执行",
    detail: taskSummary.value ? `任务完成 ${taskSummary.value.done}/${taskSummary.value.total}` : "暂无任务数据",
    status: taskSummary.value && taskSummary.value.done < taskSummary.value.total ? "需要关注" : "按计划推进",
    tone: taskSummary.value && taskSummary.value.done < taskSummary.value.total ? "warning" as const : "success" as const,
  },
  {
    key: "review",
    title: "复习效果",
    detail: activeReviews.value.length > 0 ? `${activeReviews.value.length} 项复习在近期需要处理` : "近期没有待处理复习",
    status: activeReviews.value.length > 0 ? "持续观察" : "正常",
    tone: "neutral" as const,
  },
]);
const aiAvailable = computed(() => aiStatus.value?.available === true);

function statusLabel(status: RecStatus): string {
  return status === "pending" ? "待处理" : status === "adopted" ? "已采纳" : "已忽略";
}

function statusTone(status: RecStatus): "warning" | "success" | "neutral" {
  return status === "pending" ? "warning" : status === "adopted" ? "success" : "neutral";
}

function openDetail(item: Recommendation): void {
  selected.value = item;
  detailOpen.value = true;
}

async function acceptRec(item: Recommendation): Promise<void> {
  if (actionId.value !== "") return;
  actionId.value = item.id;
  try {
    if (item.proposal) await acceptProposal(item.proposal.id);
    else if (item.assessment) await confirmAssessment(item.assessment.id);
    detailOpen.value = false;
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function ignoreRec(item: Recommendation): Promise<void> {
  if (actionId.value !== "") return;
  actionId.value = item.id;
  try {
    if (item.proposal) await rejectProposal(item.proposal.id);
    else if (item.assessment) await rejectAssessment(item.assessment.id, "用户忽略 AI 建议");
    detailOpen.value = false;
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function analyze(): Promise<void> {
  if (analyzing.value) return;
  analyzing.value = true;
  error.value = "";
  try {
    analysis.value = await createAnalysis({analysis_type: "problem_analysis", project_id: projectId.value, period_days: 14});
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    analyzing.value = false;
  }
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const today = businessToday();
    const [projectData, statusData, proposalData, assessmentData, linkData, contentData, reviewData, sessionData, summaryData] = await Promise.all([
      fetchProject(projectId.value),
      fetchAiStatus(),
      fetchProposals({page: 1, page_size: 100, project_id: projectId.value}),
      fetchAssessments({project_id: projectId.value, page: 1, page_size: 100}),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 100}),
      fetchContents({page: 1, page_size: 100, status: "all"}),
      fetchReviewLoad(),
      fetchSessions({page: 1, page_size: 100, primary_project_id: projectId.value}),
      fetchTaskSummaries([projectId.value]),
    ]);
    project.value = projectData;
    aiStatus.value = statusData;
    proposals.value = proposalData.items;
    assessments.value = assessmentData.items;
    projectContents.value = linkData.items;
    contents.value = contentData.items;
    reviews.value = reviewData.items.filter((item) => item.project_id === projectId.value);
    sessions.value = sessionData.items.filter((item) => item.started_at.slice(0, 10) <= today);
    taskSummary.value = summaryData.items[0] ?? null;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page ai-page">
    <div v-if="loading" class="ai-loading"><LrSkeleton :height="22" width="180px"/><LrSkeleton :height="130" width="100%"/><LrSkeleton :height="260" width="100%"/></div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else-if="project">
      <LrPageHeader eyebrow="项目 AI" title="AI 建议" description="分析当前项目的学习情况，发现问题并优化学习计划。">
        <template #actions>
          <RouterLink class="lr-link" :to="`/assistant?project_id=${project.id}`">打开 AI 助手</RouterLink>
          <RouterLink class="lr-link" to="/settings/ai">分析设置</RouterLink>
          <LrButton variant="primary" :loading="analyzing" :disabled="!aiAvailable" @click="analyze">重新分析</LrButton>
        </template>
      </LrPageHeader>

      <RebuildProjectTabs :project-id="project.id"/>

      <LrCard padding="lg" class="ai-overview">
        <div class="overview-head"><div><span class="lr-caption">项目 AI 分析概览</span><h2>{{ analysis?.headline ?? "基于当前项目数据，先查看待处理建议与风险。" }}</h2><p>{{ analysis ? `模型 ${analysis.model} · ${analysis.generated_at.slice(0, 10)} · ${analysis.context.period_days} 天数据范围` : "AI 尚未生成新的分析报告；点击「重新分析」基于真实学习数据生成。" }}</p></div><LrBadge :tone="aiAvailable ? 'success' : 'warning'">{{ aiAvailable ? "AI 已连接" : "AI 离线 / 不可用" }}</LrBadge></div>
        <div class="overview-stats">
          <div><strong>{{ pendingRecommendations.length }}</strong><span>待处理建议</span></div>
          <div><strong>{{ aiAssessments.length + activeReviews.length }}</strong><span>关注事项</span></div>
          <div><strong>{{ planAdjustments }}</strong><span>计划调整</span></div>
        </div>
        <p v-if="!aiAvailable" class="ai-offline">AI 暂不可用。手动任务、掌握度评价、复习和记录仍然可以正常使用。</p>
      </LrCard>

      <LrCard padding="lg">
        <div class="section-head"><div><h2>项目分析</h2><p>学习趋势、掌握度、计划执行与复习效果分别展示。</p></div></div>
        <div class="analysis-grid">
          <div v-for="item in analysisDimensions" :key="item.key" class="analysis-card">
            <span class="lr-caption">{{ item.title }}</span>
            <strong>{{ item.status }}</strong>
            <p>{{ item.detail }}</p>
          </div>
        </div>
        <div v-if="analysis && (analysis.findings.length || analysis.problems.length)" class="analysis-findings">
          <div v-for="finding in analysis.findings" :key="finding.title" class="finding-row"><LrBadge tone="info">洞察</LrBadge><div><strong>{{ finding.title }}</strong><p>{{ finding.detail }}</p></div></div>
          <div v-for="problem in analysis.problems" :key="problem.title" class="finding-row"><LrBadge :tone="problem.severity === 'high' ? 'danger' : 'warning'">问题</LrBadge><div><strong>{{ problem.title }}</strong><p>{{ problem.detail }}</p></div></div>
        </div>
      </LrCard>

      <LrCard padding="lg">
        <div class="section-head"><div><h2>建议中心</h2><p>AI 洞察与需要审核的建议分开处理。</p></div><span class="lr-caption">{{ pendingRecommendations.length }} 条待处理</span></div>
        <div class="rec-tabs" role="tablist" aria-label="AI 建议筛选">
          <button v-for="option in [{value:'all',label:'全部'},{value:'pending',label:'待处理'},{value:'adopted',label:'已采纳'},{value:'ignored',label:'已忽略'}]" :key="option.value" :class="{'rec-tab--active': tab === option.value}" type="button" @click="tab = option.value as typeof tab">{{ option.label }}</button>
        </div>
        <LrEmptyState v-if="visibleRecommendations.length === 0" title="当前没有建议" description="重新分析后，AI 会基于项目数据提出可追溯的建议。" compact/>
        <div v-else class="rec-list">
          <article v-for="item in visibleRecommendations" :key="item.id" class="rec-card">
            <div class="rec-main">
              <div class="rec-title"><LrBadge :tone="item.priority === 'high' ? 'danger' : 'neutral'">{{ item.priority === 'high' ? '高优先级' : '普通' }}</LrBadge><strong>{{ item.title }}</strong></div>
              <p>{{ item.description }}</p>
              <span class="lr-caption">{{ item.category }} · 涉及：{{ item.impact }}</span>
            </div>
            <div class="rec-actions"><LrBadge :tone="statusTone(item.status)">{{ statusLabel(item.status) }}</LrBadge><LrButton size="sm" variant="ghost" @click="openDetail(item)">查看详情</LrButton></div>
          </article>
        </div>
      </LrCard>
    </template>

    <LrDrawer :open="detailOpen && selected !== null" :title="selected?.title ?? ''" :description="selected?.category ?? ''" @close="detailOpen = false">
      <template v-if="selected">
        <section class="detail-section"><h3>发现的问题</h3><p>{{ selected.description }}</p></section>
        <section class="detail-section"><h3>分析依据</h3><p v-if="selected.kind === 'mastery'">{{ selected.assessment?.evidence_summary || "AI 掌握度草案，依据来自项目学习证据。" }}</p><p v-else>来源：{{ selected.impact }} · 生成于 {{ selected.proposal?.created_at.slice(0, 10) }} · {{ selected.proposal?.reason }}</p></section>
        <section class="detail-section"><h3>建议方案</h3><p v-if="selected.kind === 'proposal'">执行 AI 生成的项目计划调整。确认后会写入业务事实并记录应用时间。</p><p v-else>确认后追加一条掌握度评价记录；当前认定仍由统一评价规则投影。</p></section>
        <section class="detail-section"><h3>影响范围</h3><div class="impact-row"><span>{{ selected.impact }}</span><LrBadge :tone="statusTone(selected.status)">{{ statusLabel(selected.status) }}</LrBadge></div></section>
        <p class="detail-note">建议由 AI 基于生成时的项目数据分析，执行前请确认当前数据未发生重大变化。</p>
      </template>
      <template #footer><LrButton variant="ghost" @click="detailOpen = false">关闭</LrButton><LrButton v-if="selected?.status === 'pending'" variant="ghost" :disabled="actionId === selected?.id" @click="selected && ignoreRec(selected)">忽略</LrButton><LrButton v-if="selected?.status === 'pending'" variant="primary" :disabled="actionId === selected?.id" @click="selected && acceptRec(selected)">确认执行</LrButton></template>
    </LrDrawer>
  </div>
</template>

<style scoped>
.ai-loading { display: flex; flex-direction: column; gap: 14px; }
.ai-overview { background: linear-gradient(120deg, var(--lr-brand-soft), var(--lr-surface) 72%); }
.overview-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; }
.overview-head h2 { margin: 5px 0 0; color: var(--lr-ink); font-size: var(--lr-text-lg); font-weight: 700; line-height: 1.4; }
.overview-head p { margin: 5px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.overview-stats { display: flex; gap: 42px; margin-top: 18px; }
.overview-stats div { display: flex; flex-direction: column; gap: 2px; }
.overview-stats strong { color: var(--lr-ink); font-size: var(--lr-text-2xl); font-weight: 500; line-height: 1; }
.overview-stats span { color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.ai-offline { margin: 14px 0 0; padding: 10px 12px; border-radius: var(--lr-radius-sm); background: var(--lr-warning-soft); color: var(--lr-warning); font-size: var(--lr-text-xs); }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
.section-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-head p { margin: 4px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.analysis-grid { display: grid; gap: 10px; grid-template-columns: repeat(4, minmax(0, 1fr)); margin-top: 14px; }
.analysis-card { padding: 12px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); }
.analysis-card strong { display: block; margin-top: 5px; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 500; }
.analysis-card p { margin: 4px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); line-height: 1.55; }
.analysis-findings { display: flex; flex-direction: column; gap: 0; margin-top: 16px; border-top: 1px solid var(--lr-border-soft); }
.finding-row { display: flex; align-items: flex-start; gap: 9px; padding: 10px 0; border-bottom: 1px solid var(--lr-border-soft); }
.finding-row:last-child { border-bottom: 0; }
.finding-row strong { display: block; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.finding-row p { margin: 2px 0 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.rec-tabs { display: flex; flex-wrap: wrap; gap: 2px; padding: 4px; margin-top: 14px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); }
.rec-tabs button { min-height: 31px; padding: 0 11px; border: 0; border-radius: 6px; background: transparent; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); cursor: pointer; }
.rec-tabs .rec-tab--active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 500; }
.rec-list { display: flex; flex-direction: column; gap: 0; margin-top: 12px; }
.rec-card { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; padding: 13px 4px; border-bottom: 1px solid var(--lr-border-soft); }
.rec-card:last-child { border-bottom: 0; }
.rec-main { min-width: 0; flex: 1; }
.rec-title { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.rec-title strong { color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 500; }
.rec-main > p { max-width: 72ch; margin: 5px 0 5px; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); line-height: 1.6; }
.rec-actions { display: flex; flex-shrink: 0; align-items: center; gap: 7px; }
.detail-section { padding-bottom: 16px; margin-bottom: 16px; border-bottom: 1px solid var(--lr-border-soft); }
.detail-section:last-of-type { border-bottom: 0; }
.detail-section h3 { margin: 0 0 8px; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 700; }
.detail-section p { margin: 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); line-height: 1.7; }
.impact-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; color: var(--lr-ink); font-size: var(--lr-text-base); }
.detail-note { margin: 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); line-height: 1.6; }
@media (max-width: 1000px) { .analysis-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
@media (max-width: 650px) { .overview-head, .rec-card { flex-direction: column; } .overview-stats { gap: 24px; } .rec-actions { width: 100%; justify-content: flex-start; } .analysis-grid { grid-template-columns: 1fr; } }
</style>
