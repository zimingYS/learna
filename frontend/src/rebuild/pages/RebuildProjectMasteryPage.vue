<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRoute} from "vue-router";
import {attachContent, fetchContents, fetchProjectContents, type ContentItem, type ProjectContentItem} from "../../api/contents";
import {createAssessment, fetchAssessments, type MasteryAssessmentItem} from "../../api/mastery";
import {fetchReviewItems, type ReviewItem} from "../../api/review";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import {businessDateOf, businessToday} from "../../lib/business-date";
import {CONTENT_TYPE_LABELS, MASTERY_LEVEL_LABELS} from "../../views/contents/contents-rules";
import {currentRecognition, formatAssessedAt, levelLabel} from "../../views/mastery/mastery-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrDrawer from "../components/LrDrawer.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrStatCard from "../components/LrStatCard.vue";
import LrTimeline from "../components/LrTimeline.vue";
import RebuildMasteryReviewNav from "../components/RebuildMasteryReviewNav.vue";

type Row = {
  link: ProjectContentItem;
  content: ContentItem | null;
  level: number | null;
  target: number | null;
  latest: MasteryAssessmentItem | null;
  assessments: MasteryAssessmentItem[];
  trend: "up" | "down" | "stable";
  review: ReviewItem | null;
};

type Filter = "all" | "knowledge_point" | "skill_point" | "weak" | "assessed" | "unassessed" | "achieved";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const links = ref<ProjectContentItem[]>([]);
const contents = ref<ContentItem[]>([]);
const assessments = ref<MasteryAssessmentItem[]>([]);
const reviews = ref<ReviewItem[]>([]);
const loading = ref(true);
const error = ref("");
const filter = ref<Filter>("all");
const levelFilter = ref<number | null>(null);
const search = ref("");
const selectedId = ref("");
const selectedOpen = ref(false);
const attachOpen = ref(false);
const attachSearch = ref("");
const attaching = ref("");
const selfDialogOpen = ref(false);
const selfLevel = ref("2");
const selfReason = ref("");
const saving = ref(false);

const contentById = computed(() => new Map(contents.value.map((item) => [item.id, item])));
const assessmentByPc = computed(() => {
  const map = new Map<string, MasteryAssessmentItem[]>();
  assessments.value.forEach((item) => {
    const list = map.get(item.project_content_id) ?? [];
    list.push(item);
    map.set(item.project_content_id, list);
  });
  map.forEach((list) => list.sort((left, right) => right.assessed_at.localeCompare(left.assessed_at)));
  return map;
});
const reviewByPc = computed(() => new Map(reviews.value.map((item) => [item.project_content_id ?? "", item])));

const rows = computed<Row[]>(() =>
  links.value.map((link) => {
    const items = assessmentByPc.value.get(link.id) ?? [];
    const confirmed = currentRecognition(items);
    const latest = confirmed ?? items[0] ?? null;
    const level = confirmed?.recognized_level ?? null;
    const previous = items.find((item) => item.id !== latest?.id && item.recognized_level !== null);
    const trend = level !== null && previous?.recognized_level !== null && previous?.recognized_level !== undefined
      ? level > previous.recognized_level ? "up" : level < previous.recognized_level ? "down" : "stable"
      : "stable";
    return {
      link,
      content: contentById.value.get(link.content_id) ?? null,
      level,
      target: link.target_mastery_level,
      latest,
      assessments: items,
      trend,
      review: reviewByPc.value.get(link.id) ?? null,
    };
  }),
);

const assessedCount = computed(
  () => rows.value.filter((row) => row.assessments.some((item) => item.confirmed_at !== null)).length,
);
const unassessedCount = computed(() => rows.value.filter((row) => row.level === null).length);
const targetAchieved = computed(
  () => rows.value.filter((row) => row.target !== null && row.level !== null && row.level >= row.target).length,
);
const weakRows = computed(
  () => rows.value.filter((row) => row.target !== null && row.level !== null && row.level < row.target),
);
const distribution = computed(() =>
  [0, 1, 2, 3, 4].map((level) => ({level, count: rows.value.filter((row) => row.level === level).length})),
);
const filteredRows = computed(() => {
  const query = search.value.trim().toLowerCase();
  return rows.value.filter((row) => {
    if (levelFilter.value !== null && row.level !== levelFilter.value) return false;
    if (filter.value === "weak" && !weakRows.value.includes(row)) return false;
    if (filter.value === "assessed" && row.assessments.length === 0) return false;
    if (filter.value === "unassessed" && row.level !== null) return false;
    if (filter.value === "achieved" && !(row.target !== null && row.level !== null && row.level >= row.target)) return false;
    if (filter.value !== "all" && !["weak", "assessed", "unassessed", "achieved"].includes(filter.value) && row.content?.content_type !== filter.value) return false;
    if (query === "") return true;
    return (row.content?.title ?? "").toLowerCase().includes(query) || (row.content?.description ?? "").toLowerCase().includes(query);
  });
});
const groups = computed(() => [
  {key: "knowledge_point", label: "知识点", rows: filteredRows.value.filter((row) => row.content?.content_type === "knowledge_point")},
  {key: "skill_point", label: "技能点", rows: filteredRows.value.filter((row) => row.content?.content_type === "skill_point")},
  {key: "other", label: "其他内容", rows: filteredRows.value.filter((row) => row.content?.content_type !== "knowledge_point" && row.content?.content_type !== "skill_point")},
].filter((group) => group.rows.length > 0));
const selectedRow = computed(() => rows.value.find((row) => row.link.id === selectedId.value) ?? null);
const availableContents = computed(() => {
  const linked = new Set(links.value.map((item) => item.content_id));
  const query = attachSearch.value.trim().toLowerCase();
  return contents.value.filter((item) => !linked.has(item.id) && (query === "" || item.title.toLowerCase().includes(query)));
});
const filterTabs: {value: Filter; label: string}[] = [
  {value: "all", label: "全部"},
  {value: "knowledge_point", label: "知识点"},
  {value: "skill_point", label: "技能点"},
  {value: "weak", label: "薄弱项"},
];
const levelOptions = [0, 1, 2, 3, 4].map((level) => ({value: String(level), label: MASTERY_LEVEL_LABELS[level]}));

function rowTitle(row: Row): string {
  return row.content?.title ?? "未命名内容";
}

function levelTone(level: number | null): "neutral" | "warning" | "info" | "success" {
  if (level === null) return "neutral";
  if (level >= 3) return "success";
  if (level === 2) return "info";
  if (level === 1) return "warning";
  return "neutral";
}

function displayLevel(level: number | null): string {
  return level === null ? "尚未评价" : levelLabel(level);
}

function trendLabel(trend: Row["trend"]): string {
  return trend === "up" ? "↑ 上升" : trend === "down" ? "↓ 下降" : "→ 稳定";
}

function reviewLabel(row: Row): string {
  if (!row.review) return "无待办";
  if (row.review.next_review_at && businessDateOf(row.review.next_review_at) <= businessToday()) return "待复习";
  return "已安排";
}

function openDetail(row: Row): void {
  selectedId.value = row.link.id;
  selectedOpen.value = true;
}

function focusStats(nextFilter: Filter, level: number | null = null): void {
  filter.value = nextFilter;
  levelFilter.value = level;
  search.value = "";
}

function toggleLevel(level: number): void {
  levelFilter.value = levelFilter.value === level ? null : level;
}

function openSelfDialog(row: Row): void {
  selectedId.value = row.link.id;
  selfLevel.value = String(row.level || 0);
  selfReason.value = "";
  selfDialogOpen.value = true;
}

async function submitSelf(): Promise<void> {
  if (!selectedRow.value || saving.value) return;
  saving.value = true;
  try {
    await createAssessment({
      project_content_id: selectedRow.value.link.id,
      self_level: Number(selfLevel.value),
      assessment_reason: selfReason.value.trim() || null,
    });
    selfDialogOpen.value = false;
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function attach(item: ContentItem): Promise<void> {
  if (attaching.value !== "") return;
  attaching.value = item.id;
  try {
    await attachContent({project_id: projectId.value, content_id: item.id, priority: 3});
    attachOpen.value = false;
    attachSearch.value = "";
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    attaching.value = "";
  }
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, linkData, contentData, assessmentData, reviewData] = await Promise.all([
      fetchProject(projectId.value),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 100}),
      fetchContents({page: 1, page_size: 100, status: "all"}),
      fetchAssessments({project_id: projectId.value, page: 1, page_size: 100}),
      fetchReviewItems({page: 1, page_size: 100, project_id: projectId.value}),
    ]);
    project.value = projectData;
    links.value = linkData.items;
    contents.value = contentData.items;
    assessments.value = assessmentData.items;
    reviews.value = reviewData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page mastery-page">
    <div v-if="loading" class="mastery-loading">
      <LrSkeleton :height="22" width="220px"/>
      <LrSkeleton :height="100" width="100%"/>
      <LrSkeleton :height="300" width="100%"/>
    </div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else-if="project">
      <RebuildProjectHeader :project="project" section="掌握与复习" description="掌握度是实际掌握情况的分析记录，不是任务完成率。">
        <template #actions>
          <LrButton variant="secondary" @click="attachOpen = true">+ 添加内容</LrButton>
        </template>
      </RebuildProjectHeader>
      <RebuildMasteryReviewNav :project-id="project.id"/>

      <div class="mastery-stats">
        <LrStatCard label="学习内容" :value="rows.length" hint="点击查看全部内容" class="mastery-stat-click" @click="focusStats('all')"/>
        <LrStatCard label="已评估" :value="assessedCount" hint="点击查看已评估内容" tone="info" class="mastery-stat-click" @click="focusStats('assessed')"/>
        <LrStatCard label="达到目标等级" :value="targetAchieved" hint="点击查看达标内容" tone="success" class="mastery-stat-click" @click="focusStats('achieved')"/>
        <LrStatCard label="待巩固" :value="weakRows.length" hint="点击查看薄弱项" :tone="weakRows.length > 0 ? 'warning' : 'neutral'" class="mastery-stat-click" @click="focusStats('weak')"/>
      </div>

      <LrCard padding="lg">
        <div class="section-head"><div><h2>掌握度等级分布</h2><p>L0 独立统计；尚未评价的内容不进入等级分布。</p></div><span class="lr-caption">尚未评价 {{ unassessedCount }} 项 · 评价覆盖率 {{ rows.length ? Math.round((assessedCount / rows.length) * 100) : 0 }}%</span></div>
        <div class="distribution">
          <button v-for="item in distribution" :key="item.level" type="button" :class="['distribution-row', {active: levelFilter === item.level}]" @click="toggleLevel(item.level)">
            <span class="distribution-label">{{ MASTERY_LEVEL_LABELS[item.level] }}</span>
            <span class="distribution-track"><span :class="['distribution-fill', `distribution-fill--${item.level}`]" :style="{width: `${rows.length ? (item.count / rows.length) * 100 : 0}%`}"/></span>
            <strong>{{ item.count }}</strong>
          </button>
        </div>
      </LrCard>

      <LrCard padding="lg">
        <div class="section-head"><div><h2>学习内容</h2><p>按知识点 / 技能点分类查看当前掌握情况。</p></div><span class="lr-caption">全部 {{ rows.length }}</span></div>
        <div class="mastery-toolbar">
          <div class="filter-tabs" role="tablist" aria-label="掌握度内容筛选">
            <button v-for="tab in filterTabs" :key="tab.value" :class="['filter-tab', {'filter-tab--active': filter === tab.value}]" type="button" role="tab" :aria-selected="filter === tab.value" @click="filter = tab.value">{{ tab.label }}<span v-if="tab.value === 'weak'">{{ weakRows.length }}</span></button>
          </div>
          <input v-model="search" class="mastery-search" type="search" placeholder="搜索知识点或技能点" aria-label="搜索学习内容">
        </div>

        <LrEmptyState v-if="rows.length === 0" title="还没有学习内容" description="把项目内容加入掌握度管理后，才能记录评价和发现薄弱项。">
          <template #actions><LrButton variant="primary" @click="attachOpen = true">添加学习内容</LrButton></template>
        </LrEmptyState>
        <LrEmptyState v-else-if="filteredRows.length === 0" title="当前筛选下没有内容" description="换个分类或清除搜索条件。" compact/>
        <div v-else class="mastery-groups">
          <section v-for="group in groups" :key="group.key" class="mastery-group">
            <div class="mastery-group-head"><h3>{{ group.label }}</h3><span>{{ group.rows.length }} 个内容</span></div>
            <button v-for="row in group.rows" :key="row.link.id" class="mastery-row" type="button" @click="openDetail(row)">
              <span class="mastery-row-main">
                <strong>{{ rowTitle(row) }}</strong>
                <small>{{ row.content?.description || "暂无内容说明" }}<template v-if="row.latest"> · 最近评价 {{ formatAssessedAt(row.latest.assessed_at).slice(0, 10) }}</template></small>
              </span>
              <span class="mastery-row-meta">
                <LrBadge :tone="levelTone(row.level)">{{ displayLevel(row.level) }}</LrBadge>
                <span class="lr-caption">目标 {{ row.target === null ? "未设置" : levelLabel(row.target) }}</span>
                <span :class="['trend', `trend--${row.trend}`]">{{ trendLabel(row.trend) }}</span>
                <span class="lr-caption">{{ reviewLabel(row) }}</span>
              </span>
              <span class="mastery-row-arrow" aria-hidden="true">›</span>
            </button>
          </section>
        </div>
      </LrCard>
    </template>

    <LrDrawer :open="selectedOpen && selectedRow !== null" :title="selectedRow ? rowTitle(selectedRow) : ''" :description="selectedRow?.content ? `${CONTENT_TYPE_LABELS[selectedRow.content.content_type]} · ${project?.name ?? ''}` : ''" @close="selectedOpen = false">
      <template v-if="selectedRow">
        <section class="detail-section">
          <div class="detail-basic">
            <div><span class="lr-caption">当前等级</span><strong>{{ displayLevel(selectedRow.level) }}</strong></div>
            <div><span class="lr-caption">目标等级</span><strong>{{ selectedRow.target === null ? "未设置" : levelLabel(selectedRow.target) }}</strong></div>
            <div><span class="lr-caption">累计评价</span><strong>{{ selectedRow.assessments.length }} 次</strong></div>
            <div><span class="lr-caption">最近评价</span><strong>{{ selectedRow.latest ? formatAssessedAt(selectedRow.latest.assessed_at) : "暂无" }}</strong></div>
          </div>
        </section>
        <section class="detail-section">
          <div class="section-head"><h3>掌握度评价</h3><LrButton size="sm" variant="primary" @click="openSelfDialog(selectedRow)">新增自评</LrButton></div>
          <div class="evaluation-grid">
            <div><span class="lr-caption">自我评价</span><strong>{{ selectedRow.latest?.self_level !== null && selectedRow.latest?.self_level !== undefined ? levelLabel(selectedRow.latest.self_level) : "暂无" }}</strong></div>
            <div><span class="lr-caption">系统评价</span><strong>{{ selectedRow.latest?.system_level !== null && selectedRow.latest?.system_level !== undefined ? levelLabel(selectedRow.latest.system_level) : "暂无" }}</strong></div>
            <div><span class="lr-caption">当前认定</span><strong>{{ displayLevel(selectedRow.level) }}</strong></div>
          </div>
          <p class="lr-caption">自我评价只是最终评价的输入之一，不会直接覆盖当前认定。</p>
        </section>
        <section class="detail-section">
          <div class="section-head"><h3>学习证据</h3><span class="lr-caption">{{ selectedRow.latest?.evidence_adequacy ? `证据充分度：${selectedRow.latest.evidence_adequacy}` : "暂无证据分析" }}</span></div>
          <p class="detail-evidence">{{ selectedRow.latest?.evidence_summary || selectedRow.content?.description || "暂无学习证据摘要。" }}</p>
          <ul v-if="selectedRow.latest?.evidence?.length" class="evidence-list"><li v-for="evidence in selectedRow.latest.evidence" :key="evidence.id">{{ evidence.title || evidence.evidence_type }}<span>{{ evidence.description }}</span></li></ul>
        </section>
        <section class="detail-section">
          <div class="section-head"><h3>评价历史</h3><span class="lr-caption">只追加不覆盖</span></div>
          <LrTimeline :items="selectedRow.assessments.map((item) => ({id: item.id, time: formatAssessedAt(item.assessed_at), title: item.assessment_method, description: item.assessment_reason || `自评 ${item.self_level ?? '—'} / 系统 ${item.system_level ?? '—'} / 认定 ${item.recognized_level ?? '—'}`, tone: item.confirmed_at ? 'success' : item.rejected_at ? 'danger' : 'warning'}))" empty-text="还没有评价记录。"/>
        </section>
        <section class="detail-section detail-review">
          <div><h3>复习与后续</h3><p class="lr-muted">{{ selectedRow.review ? `下次复习：${selectedRow.review.next_review_at ? selectedRow.review.next_review_at.slice(0, 10) : "未排期"} · 已完成 ${selectedRow.review.record_count} 次` : "尚未加入复习队列" }}</p></div>
          <RouterLink class="lr-link" :to="`/projects/${projectId}/reviews`">去复习中心 →</RouterLink>
        </section>
      </template>
      <template #footer><LrButton variant="ghost" @click="selectedOpen = false">关闭</LrButton><LrButton v-if="selectedRow" variant="primary" @click="openSelfDialog(selectedRow)">新增自评</LrButton></template>
    </LrDrawer>

    <LrDialog :open="attachOpen" title="添加学习内容" description="从知识库选择内容加入当前项目，加入后即可参与掌握度评价。" confirm-label="完成" @close="attachOpen = false" @confirm="attachOpen = false">
      <div class="attach-form">
        <input v-model="attachSearch" class="mastery-search" type="search" placeholder="搜索可添加的内容" aria-label="搜索可添加内容">
        <p v-if="availableContents.length === 0" class="lr-caption">没有可添加的内容。</p>
        <ul v-else class="attach-list">
          <li v-for="item in availableContents" :key="item.id"><div><strong>{{ item.title }}</strong><span>{{ CONTENT_TYPE_LABELS[item.content_type] }}</span></div><LrButton size="sm" variant="primary" :disabled="attaching !== ''" @click="attach(item)">{{ attaching === item.id ? "添加中…" : "添加" }}</LrButton></li>
        </ul>
      </div>
    </LrDialog>

    <LrDialog :open="selfDialogOpen" title="新增自我评价" description="自评是最终掌握度评价的输入之一，不会直接覆盖当前认定。" confirm-label="记录自评" :prevent-close="saving" @close="selfDialogOpen = false" @confirm="submitSelf">
      <div class="self-form"><label class="lr-field"><span class="lr-field__label">掌握程度</span><select v-model="selfLevel" class="self-select"><option v-for="option in levelOptions" :key="option.value" :value="option.value">{{ option.label }}</option></select></label><label class="lr-field"><span class="lr-field__label">理由（可选）</span><textarea v-model="selfReason" class="self-textarea" rows="3" placeholder="你根据什么判断自己达到这个等级？"/></label></div>
    </LrDialog>
  </div>
</template>

<style scoped>
.mastery-loading { display: flex; flex-direction: column; gap: 14px; }
.mastery-stats { display: grid; gap: 12px; grid-template-columns: repeat(4, minmax(0, 1fr)); }
.mastery-stat-click { cursor: pointer; }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
.section-head h2, .section-head h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-head p { margin: 4px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.distribution { display: flex; flex-direction: column; gap: 9px; margin-top: 16px; }
.distribution-row { display: flex; align-items: center; gap: 10px; width: 100%; padding: 4px 6px; border: 0; border-radius: var(--lr-radius-sm); background: transparent; color: inherit; font: inherit; text-align: left; cursor: pointer; }
.distribution-row:hover, .distribution-row.active { background: var(--lr-brand-soft); }
.distribution-label { width: 120px; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.distribution-track { overflow: hidden; height: 12px; flex: 1; border-radius: 99px; background: var(--lr-surface-muted); }
.distribution-fill { display: block; height: 100%; border-radius: inherit; background: var(--lr-ink-tertiary); transition: width 0.3s ease; }
.distribution-fill--1 { background: var(--lr-warning); }
.distribution-fill--2 { background: var(--lr-info); }
.distribution-fill--3 { background: var(--lr-brand); }
.distribution-fill--4 { background: var(--lr-success); }
.distribution-row strong { width: 26px; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; text-align: right; }
.mastery-toolbar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; margin-top: 14px; }
.filter-tabs { display: flex; flex-wrap: wrap; gap: 2px; padding: 4px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); }
.filter-tab { min-height: 31px; padding: 0 10px; border: 0; border-radius: 6px; background: transparent; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); cursor: pointer; }
.filter-tab span { margin-left: 4px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.filter-tab--active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 500; }
.mastery-search { width: 220px; min-height: 38px; padding: 0 11px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font-size: var(--lr-text-sm); }
.mastery-search:focus { border-color: var(--lr-brand); outline: none; box-shadow: 0 0 0 3px var(--lr-focus); }
.mastery-groups { display: flex; flex-direction: column; gap: 18px; margin-top: 16px; }
.mastery-group-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding-bottom: 5px; border-bottom: 1px solid var(--lr-border-soft); }
.mastery-group-head h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.mastery-group-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.mastery-row { display: flex; width: 100%; align-items: center; gap: 12px; padding: 11px 4px; border: 0; border-bottom: 1px solid var(--lr-border-soft); background: transparent; text-align: left; cursor: pointer; }
.mastery-row:last-child { border-bottom: 0; }
.mastery-row:hover { background: var(--lr-surface-muted); }
.mastery-row-main { min-width: 0; flex: 1; }
.mastery-row-main strong { display: block; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 500; }
.mastery-row-main small { display: block; overflow: hidden; margin-top: 3px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); text-overflow: ellipsis; white-space: nowrap; }
.mastery-row-meta { display: flex; flex-shrink: 0; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 7px; }
.trend { font-size: var(--lr-text-xs); }
.trend--up { color: var(--lr-success); }
.trend--down { color: var(--lr-danger); }
.trend--stable { color: var(--lr-ink-tertiary); }
.mastery-row-arrow { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xl); line-height: 1; }
.detail-section { padding: 0 0 18px; margin-bottom: 18px; border-bottom: 1px solid var(--lr-border-soft); }
.detail-section:last-child { border-bottom: 0; }
.detail-basic, .evaluation-grid { display: grid; gap: 12px; grid-template-columns: repeat(2, minmax(0, 1fr)); margin-top: 12px; }
.detail-basic div, .evaluation-grid div { display: flex; flex-direction: column; gap: 3px; padding: 10px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); }
.detail-basic strong, .evaluation-grid strong { color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 500; }
.detail-evidence { margin: 10px 0 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); line-height: 1.65; }
.evidence-list { display: flex; flex-direction: column; gap: 6px; padding: 0; margin: 10px 0 0; list-style: none; }
.evidence-list li { color: var(--lr-ink); font-size: var(--lr-text-xs); }
.evidence-list span { display: block; margin-top: 2px; color: var(--lr-ink-tertiary); }
.detail-review { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
.detail-review h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.detail-review p { margin: 5px 0 0; font-size: var(--lr-text-sm); }
.attach-form { display: flex; flex-direction: column; gap: 10px; }
.attach-list { display: flex; max-height: 360px; flex-direction: column; gap: 2px; padding: 0; margin: 0; overflow-y: auto; list-style: none; }
.attach-list li { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 4px; border-bottom: 1px solid var(--lr-border-soft); }
.attach-list strong { display: block; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.attach-list span { display: block; margin-top: 2px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.self-form, .lr-field { display: flex; flex-direction: column; gap: 10px; }
.lr-field { gap: 5px; }
.lr-field__label { color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.self-select, .self-textarea { width: 100%; min-height: 40px; padding: 0 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-base); }
.self-textarea { padding: 9px 10px; resize: vertical; }
@media (max-width: 1000px) { .mastery-stats { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
@media (max-width: 700px) { .mastery-toolbar { align-items: stretch; flex-direction: column; } .mastery-search { width: 100%; } .mastery-row { align-items: flex-start; flex-wrap: wrap; } .mastery-row-meta { justify-content: flex-start; padding-left: 2px; } .detail-basic, .evaluation-grid { grid-template-columns: 1fr; } .distribution-label { width: 92px; font-size: var(--lr-text-xs); } }
</style>
