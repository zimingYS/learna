<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRouter} from "vue-router";
import {fetchReviewLoad, type ReviewLoadData} from "../../api/analytics";
import {fetchDailyGoals, fetchScheduledActivities, type DailyGoal, type ScheduledActivity} from "../../api/schedule";
import {fetchReviewItems, fetchReviewRecords, rescheduleReview, type ReviewItem, type ReviewRecord} from "../../api/review";
import {fetchAssessments, type MasteryAssessmentItem} from "../../api/mastery";
import {describeError} from "../../api/http";
import {businessDateOf, businessToday} from "../../lib/business-date";
import {CONTENT_TYPE_LABELS, MASTERY_LEVEL_LABELS} from "../../views/contents/contents-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrDrawer from "../components/LrDrawer.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrStatCard from "../components/LrStatCard.vue";

type QueueTab = "pending" | "upcoming" | "all" | "records";
type RecordRow = {record: ReviewRecord; item: ReviewItem; projectName: string};

const router = useRouter();
const loadData = ref<ReviewLoadData | null>(null);
const items = ref<ReviewItem[]>([]);
const recordsByItem = ref<Record<string, ReviewRecord[]>>({});
const assessments = ref<MasteryAssessmentItem[]>([]);
const activities = ref<ScheduledActivity[]>([]);
const goals = ref<DailyGoal[]>([]);
const loading = ref(true);
const error = ref("");
const tab = ref<QueueTab>("pending");
const search = ref("");
const projectFilter = ref("");
const typeFilter = ref("");
const dateFrom = ref("");
const dateTo = ref("");
const detailOpen = ref(false);
const selectedItem = ref<ReviewItem | null>(null);
const rescheduleOpen = ref(false);
const rescheduleItem = ref<ReviewItem | null>(null);
const rescheduleDate = ref("");
const rescheduleReason = ref("");
const saving = ref(false);
const today = businessToday();

const metaById = computed(() => new Map((loadData.value?.items ?? []).map((item) => [item.review_item_id, item])));
const assessmentByPc = computed(() => {
  const map = new Map<string, MasteryAssessmentItem>();
  [...assessments.value]
    .filter((item) => item.confirmed_at !== null && item.recognized_level !== null)
    .sort((left, right) => right.assessed_at.localeCompare(left.assessed_at))
    .forEach((item) => {
      if (!map.has(item.project_content_id)) map.set(item.project_content_id, item);
    });
  return map;
});
const allRecordRows = computed<RecordRow[]>(() =>
  Object.entries(recordsByItem.value).flatMap(([itemId, records]) => {
    const item = items.value.find((entry) => entry.id === itemId);
    if (!item) return [];
    const meta = metaById.value.get(itemId);
    return records.map((record) => ({record, item, projectName: meta?.project_name ?? "未知项目"}));
  }).sort((left, right) => right.record.reviewed_at.localeCompare(left.record.reviewed_at)),
);
const weekRecords = computed(() => {
  const now = new Date(`${today}T00:00:00+08:00`);
  const monday = new Date(now);
  monday.setDate(now.getDate() - ((now.getDay() + 6) % 7));
  const start = monday.toISOString().slice(0, 10);
  return allRecordRows.value.filter((row) => businessDateOf(row.record.reviewed_at) >= start && businessDateOf(row.record.reviewed_at) <= today);
});
const todayRecords = computed(() => allRecordRows.value.filter((row) => businessDateOf(row.record.reviewed_at) === today));
const todayGoal = computed(() => goals.value[0]?.target_minutes ?? null);
const todayReviewMinutes = computed(() =>
  activities.value.filter((item) => item.activity_type === "review").reduce((sum, item) => sum + item.planned_minutes, 0),
);
const pendingItems = computed(() =>
  items.value.filter((item) => {
    const meta = metaById.value.get(item.id);
    return item.status === "active" && (meta?.overdue || meta?.days_until === 0);
  }),
);
const overdueItems = computed(() => pendingItems.value.filter((item) => metaById.value.get(item.id)?.overdue));
const todayItems = computed(() => pendingItems.value.filter((item) => metaById.value.get(item.id)?.days_until === 0));
const upcomingItems = computed(() =>
  items.value.filter((item) => {
    const days = metaById.value.get(item.id)?.days_until;
    return item.status === "active" && days !== undefined && days > 0 && days <= 7;
  }),
);
const allActiveItems = computed(() => items.value.filter((item) => item.status === "active"));
const projectOptions = computed(() => {
  const names = new Set((loadData.value?.items ?? []).map((item) => item.project_name).filter((name): name is string => Boolean(name)));
  return [{value: "", label: "全部项目"}, ...Array.from(names).map((name) => ({value: name, label: name}))];
});
const typeOptions = [
  {value: "", label: "全部类型"},
  {value: "knowledge_point", label: "知识点"},
  {value: "skill_point", label: "技能点"},
];
const visibleItems = computed(() => {
  const query = search.value.trim().toLowerCase();
  return (tab.value === "pending" ? pendingItems.value : tab.value === "upcoming" ? upcomingItems.value : allActiveItems.value)
    .filter((item) => {
      const meta = metaById.value.get(item.id);
      if (projectFilter.value && meta?.project_name !== projectFilter.value) return false;
      if (typeFilter.value && item.content_type !== typeFilter.value) return false;
      const due = item.next_review_at ? businessDateOf(item.next_review_at) : "";
      if (dateFrom.value && due < dateFrom.value) return false;
      if (dateTo.value && due > dateTo.value) return false;
      if (query !== "" && !item.content_title.toLowerCase().includes(query)) return false;
      return true;
    })
    .sort((left, right) => (left.next_review_at ?? "").localeCompare(right.next_review_at ?? ""));
});
const visibleRecords = computed(() => {
  const query = search.value.trim().toLowerCase();
  return allRecordRows.value.filter((row) => {
    if (query !== "" && !row.item.content_title.toLowerCase().includes(query)) return false;
    if (projectFilter.value && row.projectName !== projectFilter.value) return false;
    if (typeFilter.value && row.item.content_type !== typeFilter.value) return false;
    const date = businessDateOf(row.record.reviewed_at);
    if (dateFrom.value && date < dateFrom.value) return false;
    if (dateTo.value && date > dateTo.value) return false;
    return true;
  });
});
const pendingCount = computed(() => pendingItems.value.length);
const todayRecordedItemIds = computed(() => new Set(todayRecords.value.map((row) => row.item.id)));
const progressDone = computed(() => todayRecordedItemIds.value.size);
// 原始今日计划 = 当前仍待办 + 今天已完成（可能已被重新调度到未来）的复习项，避免完成后分母消失。
const progressTotal = computed(() => Math.max(pendingItems.value.length + progressDone.value, 1));
const progressPercent = computed(() => Math.min(100, Math.round((progressDone.value / progressTotal.value) * 100)));
const projectDistribution = computed(() => {
  const map = new Map<string, number>();
  allActiveItems.value.forEach((item) => {
    const name = metaById.value.get(item.id)?.project_name ?? "未知项目";
    map.set(name, (map.get(name) ?? 0) + 1);
  });
  return Array.from(map.entries()).sort((left, right) => right[1] - left[1]);
});
const futureDays = computed(() => {
  const counts = new Map<string, number>();
  upcomingItems.value.forEach((item) => {
    const date = item.next_review_at ? businessDateOf(item.next_review_at) : "";
    if (date) counts.set(date, (counts.get(date) ?? 0) + 1);
  });
  return Array.from(counts.entries()).sort(([left], [right]) => left.localeCompare(right)).slice(0, 7);
});
const trendDays = computed(() => {
  const counts = new Map<string, number>();
  const start = new Date(`${today}T00:00:00+08:00`);
  for (let index = 6; index >= 0; index -= 1) {
    const date = new Date(start);
    date.setDate(start.getDate() - index);
    counts.set(date.toISOString().slice(0, 10), 0);
  }
  allRecordRows.value.forEach((row) => {
    const date = businessDateOf(row.record.reviewed_at);
    if (counts.has(date)) counts.set(date, (counts.get(date) ?? 0) + 1);
  });
  return Array.from(counts.entries());
});

function projectNameOf(item: ReviewItem): string {
  return metaById.value.get(item.id)?.project_name ?? "未知项目";
}

function typeLabel(item: ReviewItem): string {
  return item.content_type ? CONTENT_TYPE_LABELS[item.content_type as keyof typeof CONTENT_TYPE_LABELS] ?? item.content_type : "学习内容";
}

function levelOf(item: ReviewItem): number | null {
  const meta = metaById.value.get(item.id);
  return meta?.project_content_id ? assessmentByPc.value.get(meta.project_content_id)?.recognized_level ?? null : null;
}

function dueText(item: ReviewItem): string {
  if (!item.next_review_at) return "未排期";
  const date = businessDateOf(item.next_review_at);
  if (date < today) {
    const days = Math.round((new Date(`${today}T00:00:00+08:00`).getTime() - new Date(`${date}T00:00:00+08:00`).getTime()) / 86400000);
    return `逾期 ${days} 天`;
  }
  return date === today ? "今日到期" : date;
}

function sourceLabel(item: ReviewItem): string {
  return item.review_type === "wrong_question" ? "错题复习" : item.review_type === "manual" ? "手动添加" : "定期复习";
}

function startReview(item: ReviewItem): void {
  const projectId = metaById.value.get(item.id)?.project_id;
  if (projectId) void router.push(`/projects/${projectId}/reviews/${item.id}/execute`);
}

async function openDetail(item: ReviewItem): Promise<void> {
  selectedItem.value = item;
  detailOpen.value = true;
  if (!recordsByItem.value[item.id]) {
    try {
      const data = await fetchReviewRecords(item.id, 1, 50);
      recordsByItem.value = {...recordsByItem.value, [item.id]: data.items};
    } catch (cause: unknown) {
      error.value = describeError(cause);
    }
  }
}

function openReschedule(item: ReviewItem): void {
  rescheduleItem.value = item;
  rescheduleDate.value = item.next_review_at ? businessDateOf(item.next_review_at) : today;
  rescheduleReason.value = "";
  rescheduleOpen.value = true;
}

async function submitReschedule(): Promise<void> {
  if (!rescheduleItem.value || saving.value) return;
  saving.value = true;
  try {
    await rescheduleReview(rescheduleItem.value.id, {new_next_review_at: `${rescheduleDate.value}T23:59:00+08:00`, reason: rescheduleReason.value.trim() || undefined});
    rescheduleOpen.value = false;
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [loadResult, itemResult, assessmentResult, activityResult, goalResult] = await Promise.all([
      fetchReviewLoad(),
      fetchReviewItems({page: 1, page_size: 100}),
      fetchAssessments({page: 1, page_size: 100}),
      fetchScheduledActivities({from: today, to: today}),
      fetchDailyGoals({from: today, to: today}),
    ]);
    loadData.value = loadResult;
    items.value = itemResult.items;
    assessments.value = assessmentResult.items;
    activities.value = activityResult.items;
    goals.value = goalResult.items;
    const recordResults = await Promise.all(itemResult.items.map((item) => fetchReviewRecords(item.id, 1, 50).catch(() => ({items: []}))));
    recordsByItem.value = Object.fromEntries(itemResult.items.map((item, index) => [item.id, recordResults[index].items]));
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function clearFilters(): void {
  search.value = "";
  projectFilter.value = "";
  typeFilter.value = "";
  dateFrom.value = "";
  dateTo.value = "";
}

onMounted(load);
</script>

<template>
  <div class="lr-page review-center">
    <div v-if="loading" class="center-loading"><LrSkeleton :height="24" width="220px"/><LrSkeleton :height="120" width="100%"/><LrSkeleton :height="300" width="100%"/></div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else>
      <LrPageHeader eyebrow="全局复习" title="复习中心" description="跨项目管理复习计划，巩固已经学习的知识与技能。">
        <template #actions>
          <RouterLink v-if="projectFilter" class="lr-link" :to="`/projects/${projectFilter}/reviews`">查看项目复习 →</RouterLink>
          <RouterLink class="lr-link" to="/projects">按项目设置</RouterLink>
          <LrButton variant="secondary" @click="tab = 'records'">复习记录</LrButton>
        </template>
      </LrPageHeader>

      <div class="review-center-stats">
        <LrStatCard label="今日待复习" :value="loadData?.summary.due_today ?? 0" :hint="`来自 ${projectDistribution.length} 个项目`"/>
        <LrStatCard label="已逾期" :value="loadData?.summary.overdue ?? 0" hint="需要关注" :tone="(loadData?.summary.overdue ?? 0) > 0 ? 'danger' : 'neutral'"/>
        <LrStatCard label="未来 7 天" :value="loadData?.summary.next_7_days ?? 0" hint="计划复习" tone="info"/>
        <LrStatCard label="本周已完成" :value="weekRecords.length" hint="实际复习次数" tone="success"/>
      </div>

      <LrCard padding="lg">
        <div class="section-head"><div><h2>今日复习安排</h2><p>全局统一安排复习与学习时间。</p></div><LrBadge tone="neutral">均衡模式 · 默认</LrBadge></div>
        <div class="today-grid">
          <div class="today-stat"><strong>{{ todayReviewMinutes || "—" }}</strong><span>分钟 · 今日复习计划</span></div>
          <div class="today-stat"><strong>{{ todayGoal ?? "—" }}</strong><span>分钟 · 今日学习预算</span></div>
          <div class="today-progress"><div><span>今日完成进度</span><strong>{{ progressDone }} / {{ progressTotal }}</strong></div><div class="progress-track"><span :style="{width: `${progressPercent}%`}"/></div><p>复习 {{ todayReviewMinutes || 0 }} 分钟 · 其他学习 {{ todayGoal ? Math.max(todayGoal - todayReviewMinutes, 0) : "—" }} 分钟</p></div>
          <RouterLink class="lr-link" to="/dashboard?schedule=review">调整今日安排 →</RouterLink>
        </div>
      </LrCard>

      <div class="center-columns">
        <LrCard padding="lg" class="queue-panel">
          <div class="section-head"><div><h2>复习队列</h2><p>逾期只提示和建议，不自动修改原计划日期。</p></div><span class="lr-caption">{{ allActiveItems.length }} 项</span></div>
          <div class="queue-tabs" role="tablist" aria-label="复习队列">
            <button :class="{'queue-tab--active': tab === 'pending'}" type="button" @click="tab = 'pending'">待复习 <span>{{ pendingCount }}</span></button>
            <button :class="{'queue-tab--active': tab === 'upcoming'}" type="button" @click="tab = 'upcoming'">即将到期 <span>{{ upcomingItems.length }}</span></button>
            <button :class="{'queue-tab--active': tab === 'all'}" type="button" @click="tab = 'all'">全部计划 <span>{{ allActiveItems.length }}</span></button>
            <button :class="{'queue-tab--active': tab === 'records'}" type="button" @click="tab = 'records'">复习记录 <span>{{ allRecordRows.length }}</span></button>
          </div>
          <div class="filter-row">
            <input v-model="search" class="center-search" type="search" placeholder="搜索复习内容" aria-label="搜索复习内容">
            <select v-model="projectFilter" class="center-select" aria-label="项目筛选"><option v-for="option in projectOptions" :key="option.value" :value="option.value">{{ option.label }}</option></select>
            <select v-model="typeFilter" class="center-select" aria-label="类型筛选"><option v-for="option in typeOptions" :key="option.value" :value="option.value">{{ option.label }}</option></select>
            <LrInput id="review-date-from" v-model="dateFrom" type="date" aria-label="开始日期"/>
            <LrInput id="review-date-to" v-model="dateTo" type="date" aria-label="结束日期"/>
            <button v-if="search || projectFilter || typeFilter || dateFrom || dateTo" class="clear-filter" type="button" @click="clearFilters">清除筛选</button>
          </div>

          <template v-if="tab === 'records'">
            <LrEmptyState v-if="allRecordRows.length === 0" title="还没有复习记录" description="完成复习后，跨项目历史记录会保留在这里。" compact/>
            <LrEmptyState v-else-if="visibleRecords.length === 0" title="当前筛选条件下没有复习记录" description="调整项目、类型或日期范围后重试。" compact/>
            <div v-else class="record-list"><article v-for="row in visibleRecords" :key="row.record.id" class="record-row"><span class="record-dot"/><div><strong>{{ row.item.content_title }}</strong><p>{{ row.projectName }} · {{ businessDateOf(row.record.reviewed_at) }} · {{ row.record.performance }} · {{ row.record.duration_minutes ?? "—" }} 分钟</p></div><LrBadge :tone="row.record.performance === 'again' ? 'danger' : row.record.performance === 'hard' ? 'warning' : 'success'">{{ row.record.performance }}</LrBadge></article></div>
          </template>
          <template v-else>
            <LrEmptyState v-if="allActiveItems.length === 0" title="暂时没有复习计划" description="当学习内容符合复习条件后，系统会自动生成复习计划；也可以从项目掌握度页面手动安排。"><template #actions><RouterLink class="lr-link" to="/projects">前往项目 →</RouterLink></template></LrEmptyState>
            <LrEmptyState v-else-if="tab === 'pending' && pendingItems.length === 0 && upcomingItems.length > 0" title="今天没有待复习内容" :description="`下一次复习：${upcomingItems[0]?.next_review_at?.slice(0, 10) ?? '未来计划中'}`" compact/>
            <LrEmptyState v-else-if="visibleItems.length === 0" title="当前筛选条件下没有复习内容" description="调整筛选条件或清除筛选后查看复习队列。" compact><template #actions><button class="clear-filter" type="button" @click="clearFilters">清除筛选</button></template></LrEmptyState>
            <div v-else class="queue-list">
              <section v-if="tab === 'pending' && overdueItems.length" class="queue-group"><h3>已逾期 · {{ overdueItems.length }} 项 <span>优先关注</span></h3><article v-for="item in visibleItems.filter((entry) => metaById.get(entry.id)?.overdue)" :key="item.id" class="queue-card"><div class="queue-main"><div class="queue-title"><strong>{{ item.content_title }}</strong><LrBadge tone="danger">{{ dueText(item) }}</LrBadge></div><p>{{ projectNameOf(item) }} · {{ typeLabel(item) }} · {{ sourceLabel(item) }} · 当前 {{ levelOf(item) === null ? "未认定" : MASTERY_LEVEL_LABELS[levelOf(item) ?? 0] }}</p><small>原计划 {{ item.next_review_at?.slice(0, 10) }}</small></div><div class="queue-actions"><LrButton size="sm" variant="ghost" @click="openDetail(item)">查看详情</LrButton><LrButton size="sm" variant="ghost" @click="openReschedule(item)">调整日期</LrButton><LrButton size="sm" variant="primary" @click="startReview(item)">开始复习</LrButton></div></article></section>
              <section v-if="tab === 'pending' && todayItems.length" class="queue-group"><h3>今日到期 · {{ todayItems.length }} 项</h3><article v-for="item in visibleItems.filter((entry) => metaById.get(entry.id)?.days_until === 0)" :key="item.id" class="queue-card"><div class="queue-main"><div class="queue-title"><strong>{{ item.content_title }}</strong><LrBadge tone="info">今日到期</LrBadge></div><p>{{ projectNameOf(item) }} · {{ typeLabel(item) }} · {{ sourceLabel(item) }} · 当前 {{ levelOf(item) === null ? "未认定" : MASTERY_LEVEL_LABELS[levelOf(item) ?? 0] }}</p></div><div class="queue-actions"><LrButton size="sm" variant="ghost" @click="openDetail(item)">查看详情</LrButton><LrButton size="sm" variant="ghost" @click="openReschedule(item)">调整日期</LrButton><LrButton size="sm" variant="primary" @click="startReview(item)">开始复习</LrButton></div></article></section>
              <section v-if="tab !== 'pending'" class="queue-group"><h3>{{ tab === 'upcoming' ? "即将到期" : "全部计划" }} · {{ visibleItems.length }} 项</h3><article v-for="item in visibleItems" :key="item.id" class="queue-card"><div class="queue-main"><div class="queue-title"><strong>{{ item.content_title }}</strong><LrBadge :tone="metaById.get(item.id)?.overdue ? 'danger' : 'neutral'">{{ dueText(item) }}</LrBadge></div><p>{{ projectNameOf(item) }} · {{ typeLabel(item) }} · {{ sourceLabel(item) }}</p></div><div class="queue-actions"><LrButton size="sm" variant="ghost" @click="openDetail(item)">查看详情</LrButton><LrButton size="sm" variant="ghost" @click="openReschedule(item)">调整日期</LrButton><LrButton size="sm" variant="primary" @click="startReview(item)">开始复习</LrButton></div></article></section>
            </div>
          </template>
        </LrCard>

        <aside class="review-assist">
          <LrCard padding="lg"><div class="section-head"><h2>未来 7 天</h2><span class="lr-caption">每日复习负荷</span></div><div class="mini-bars"><div v-for="[date, count] in futureDays" :key="date" class="mini-bar"><span>{{ date.slice(5) }}</span><span class="mini-track"><span :style="{width: `${Math.min(100, count * 20)}%`}"/></span><strong>{{ count }}</strong></div><p v-if="futureDays.length === 0" class="lr-caption">未来七天没有复习计划。</p></div></LrCard>
          <LrCard padding="lg"><div class="section-head"><h2>项目分布</h2><span class="lr-caption">待复习项目</span></div><ul class="distribution-list"><li v-for="[name, count] in projectDistribution" :key="name"><span>{{ name }}</span><strong>{{ count }}</strong></li><li v-if="projectDistribution.length === 0" class="lr-caption">暂无项目复习计划。</li></ul></LrCard>
          <LrCard padding="lg"><div class="section-head"><h2>复习趋势</h2><span class="lr-caption">近 7 天完成</span></div><div class="trend-bars"><span v-for="[date, count] in trendDays" :key="date" :style="{height: `${Math.max(4, count * 18)}px`}" :title="`${date}: ${count} 次`"/></div><p class="lr-caption">共 {{ weekRecords.length }} 次复习记录</p></LrCard>
        </aside>
      </div>
    </template>

    <LrDrawer :open="detailOpen && selectedItem !== null" :title="selectedItem?.content_title ?? ''" :description="selectedItem ? `${projectNameOf(selectedItem)} · ${typeLabel(selectedItem)}` : ''" @close="detailOpen = false">
      <template v-if="selectedItem"><section class="detail-section"><div class="detail-grid"><div><span class="lr-caption">复习来源</span><strong>{{ sourceLabel(selectedItem) }}</strong></div><div><span class="lr-caption">计划日期</span><strong>{{ selectedItem.next_review_at?.slice(0, 10) ?? "未排期" }}</strong></div><div><span class="lr-caption">已复习次数</span><strong>{{ selectedItem.record_count }} 次</strong></div><div><span class="lr-caption">当前掌握</span><strong>{{ levelOf(selectedItem) === null ? "未认定" : MASTERY_LEVEL_LABELS[levelOf(selectedItem) ?? 0] }}</strong></div></div></section><section class="detail-section"><h3>复习记录</h3><LrEmptyState v-if="!recordsByItem[selectedItem.id]?.length" title="暂无复习记录" description="完成复习后会保留实际结果。" compact/><div v-else class="record-list"><article v-for="record in recordsByItem[selectedItem.id]" :key="record.id" class="record-row"><span class="record-dot"/><div><strong>{{ record.reviewed_at.slice(0, 10) }}</strong><p>{{ record.performance }} · {{ record.duration_minutes ?? "—" }} 分钟 · {{ record.user_feedback || "无备注" }}</p></div></article></div></section></template>
      <template #footer><LrButton variant="ghost" @click="detailOpen = false">关闭</LrButton><LrButton v-if="selectedItem" variant="primary" @click="startReview(selectedItem)">开始复习</LrButton></template>
    </LrDrawer>

    <LrDialog :open="rescheduleOpen" title="调整复习日期" description="调整会保留原计划日期记录；这不等同于完成复习。" confirm-label="确认调整" :prevent-close="saving" @close="rescheduleOpen = false" @confirm="submitReschedule"><div class="reschedule-form"><LrInput id="center-reschedule-date" v-model="rescheduleDate" label="新的计划日期" type="date"/><label class="lr-field"><span class="lr-field__label">调整原因（可选）</span><textarea v-model="rescheduleReason" class="center-textarea" rows="3" placeholder="例如：本周时间不足"/></label></div></LrDialog>
  </div>
</template>

<style scoped>
.center-loading { display: flex; flex-direction: column; gap: 14px; }
.review-center-stats { display: grid; gap: 12px; grid-template-columns: repeat(4, minmax(0, 1fr)); }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
.section-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-head p { margin: 4px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.today-grid { display: grid; align-items: center; gap: 24px; grid-template-columns: 140px 140px minmax(0, 1fr) auto; margin-top: 16px; }
.today-stat strong { display: block; color: var(--lr-ink); font-size: var(--lr-text-2xl); font-weight: 500; line-height: 1.1; }
.today-stat span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.today-progress > div:first-child { display: flex; justify-content: space-between; gap: 10px; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.today-progress > div:first-child strong { color: var(--lr-ink); font-weight: 500; }
.progress-track { overflow: hidden; height: 8px; margin-top: 8px; border-radius: 99px; background: var(--lr-surface-muted); }
.progress-track span { display: block; height: 100%; border-radius: inherit; background: var(--lr-brand); }
.today-progress p { margin: 7px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.center-columns { display: grid; align-items: start; gap: 16px; grid-template-columns: minmax(0, 1.65fr) minmax(280px, 0.8fr); }
.queue-tabs { display: flex; flex-wrap: wrap; gap: 2px; padding: 4px; margin-top: 14px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); }
.queue-tabs button { min-height: 31px; padding: 0 10px; border: 0; border-radius: 6px; background: transparent; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); cursor: pointer; }
.queue-tabs button span { margin-left: 4px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.queue-tabs .queue-tab--active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 500; }
.filter-row { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; padding: 10px 0; }
.center-search { width: 180px; min-height: 38px; padding: 0 11px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font-size: var(--lr-text-sm); }
.center-select { min-height: 38px; padding: 0 7px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.clear-filter { padding: 0; border: 0; background: transparent; color: var(--lr-brand-strong); font-size: var(--lr-text-xs); cursor: pointer; }
.queue-list { display: flex; flex-direction: column; gap: 16px; margin-top: 4px; }
.queue-group h3 { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; padding-bottom: 7px; margin: 0; border-bottom: 1px solid var(--lr-border-soft); color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.queue-group h3 span { color: var(--lr-danger); font-size: var(--lr-text-xs); font-weight: 400; }
.queue-card { display: flex; align-items: center; justify-content: space-between; gap: 14px; padding: 12px 3px; border-bottom: 1px solid var(--lr-border-soft); }
.queue-card:last-child { border-bottom: 0; }
.queue-main { min-width: 0; flex: 1; }
.queue-title { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; }
.queue-title strong { color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.queue-main p { margin: 4px 0 2px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.queue-main small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.queue-actions { display: flex; flex-shrink: 0; flex-wrap: wrap; gap: 5px; }
.record-list { display: flex; flex-direction: column; gap: 0; }
.record-row { display: flex; align-items: flex-start; gap: 8px; padding: 9px 3px; border-bottom: 1px solid var(--lr-border-soft); }
.record-row:last-child { border-bottom: 0; }
.record-dot { width: 7px; height: 7px; flex-shrink: 0; margin-top: 6px; border-radius: 50%; background: var(--lr-brand); }
.record-row > div { min-width: 0; flex: 1; }
.record-row strong { color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.record-row p { margin: 2px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.review-assist { display: flex; flex-direction: column; gap: 16px; }
.mini-bars { display: flex; flex-direction: column; gap: 8px; margin-top: 14px; }
.mini-bar { display: flex; align-items: center; gap: 7px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.mini-bar > span:first-child { width: 34px; }
.mini-track { overflow: hidden; height: 6px; flex: 1; border-radius: 99px; background: var(--lr-surface-muted); }
.mini-track span { display: block; height: 100%; border-radius: inherit; background: var(--lr-brand); }
.mini-bar strong { width: 18px; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); text-align: right; }
.distribution-list { display: flex; flex-direction: column; gap: 8px; padding: 0; margin: 12px 0 0; list-style: none; }
.distribution-list li { display: flex; justify-content: space-between; gap: 10px; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.distribution-list strong { color: var(--lr-ink); font-weight: 500; }
.trend-bars { display: flex; align-items: flex-end; gap: 6px; height: 60px; margin-top: 14px; }
.trend-bars span { flex: 1; min-width: 8px; border-radius: 3px 3px 0 0; background: var(--lr-brand); }
.detail-section { padding-bottom: 16px; margin-bottom: 16px; border-bottom: 1px solid var(--lr-border-soft); }
.detail-section:last-child { border-bottom: 0; }
.detail-grid { display: grid; gap: 10px; grid-template-columns: repeat(2, minmax(0, 1fr)); }
.detail-grid div { display: flex; flex-direction: column; gap: 3px; padding: 10px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); }
.detail-grid strong { color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 500; }
.detail-section h3 { margin: 0 0 8px; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 700; }
.reschedule-form { display: flex; flex-direction: column; gap: 12px; }
.lr-field { display: flex; flex-direction: column; gap: 5px; }
.lr-field__label { color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.center-textarea { width: 100%; padding: 9px 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-base); resize: vertical; }
@media (max-width: 1100px) { .review-center-stats { grid-template-columns: repeat(2, minmax(0, 1fr)); } .center-columns { grid-template-columns: 1fr; } .review-assist { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); } }
@media (max-width: 700px) { .today-grid { grid-template-columns: 1fr 1fr; } .today-progress { grid-column: 1 / -1; } .review-assist { grid-template-columns: 1fr; } .queue-card { align-items: flex-start; flex-direction: column; } .queue-actions { width: 100%; } .filter-row { align-items: stretch; flex-direction: column; } .center-search, .center-select { width: 100%; } }
</style>
