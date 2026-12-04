<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRoute, useRouter} from "vue-router";
import {fetchContents, type ContentItem} from "../../api/contents";
import {fetchDailyGoals, fetchScheduledActivities, type DailyGoal, type ScheduledActivity} from "../../api/schedule";
import {fetchReviewItems, fetchReviewRecords, rescheduleReview, type ReviewItem, type ReviewRecord} from "../../api/review";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import {businessDateOf, businessToday} from "../../lib/business-date";
import {CONTENT_TYPE_LABELS} from "../../views/contents/contents-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrDrawer from "../components/LrDrawer.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrStatCard from "../components/LrStatCard.vue";
import RebuildMasteryReviewNav from "../components/RebuildMasteryReviewNav.vue";

type QueueTab = "pending" | "upcoming" | "records";
type RecordRow = {record: ReviewRecord; item: ReviewItem};

const route = useRoute();
const router = useRouter();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const items = ref<ReviewItem[]>([]);
const contents = ref<ContentItem[]>([]);
const recordsByItem = ref<Record<string, ReviewRecord[]>>({});
const activities = ref<ScheduledActivity[]>([]);
const goals = ref<DailyGoal[]>([]);
const loading = ref(true);
const error = ref("");
const tab = ref<QueueTab>("pending");
const detailOpen = ref(false);
const selectedItem = ref<ReviewItem | null>(null);
const rescheduleOpen = ref(false);
const rescheduleItem = ref<ReviewItem | null>(null);
const rescheduleDate = ref("");
const rescheduleReason = ref("");
const saving = ref(false);
const today = businessToday();

const contentById = computed(() => new Map(contents.value.map((item) => [item.id, item])));
const todayGoal = computed(() => goals.value[0]?.target_minutes ?? null);
const todayReviewMinutes = computed(() =>
  activities.value.filter((item) => item.activity_type === "review").reduce((sum, item) => sum + item.planned_minutes, 0),
);
const activeItems = computed(() => items.value.filter((item) => item.status === "active" && item.next_review_at !== null));
const dueDate = (item: ReviewItem): string => item.next_review_at ? businessDateOf(item.next_review_at) : "";
const overdueItems = computed(() => activeItems.value.filter((item) => dueDate(item) < today));
const todayItems = computed(() => activeItems.value.filter((item) => dueDate(item) === today));
const futureItems = computed(() => {
  const end = new Date(`${today}T00:00:00+08:00`);
  end.setDate(end.getDate() + 7);
  const endDate = end.toISOString().slice(0, 10);
  return activeItems.value.filter((item) => dueDate(item) > today && dueDate(item) <= endDate);
});
const pendingItems = computed(() => [...overdueItems.value, ...todayItems.value]);
const allRecordRows = computed<RecordRow[]>(() =>
  Object.entries(recordsByItem.value).flatMap(([itemId, records]) => {
    const item = items.value.find((entry) => entry.id === itemId);
    return item ? records.map((record) => ({record, item})) : [];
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
const progressTotal = computed(() => Math.max(todayItems.value.length + overdueItems.value.length, 1));
const progressDone = computed(() => Math.min(todayRecords.value.length, progressTotal.value));
const progressPercent = computed(() => Math.round((progressDone.value / progressTotal.value) * 100));
const queueItems = computed(() => tab.value === "pending" ? pendingItems.value : tab.value === "upcoming" ? futureItems.value : []);
const plannedMinutesByReview = computed(() => {
  const map = new Map<string, number>();
  activities.value.forEach((activity) => {
    if (activity.activity_type === "review" && activity.review_item_id) {
      map.set(activity.review_item_id, (map.get(activity.review_item_id) ?? 0) + activity.planned_minutes);
    }
  });
  return map;
});

function titleOf(item: ReviewItem): string {
  return item.content_title || contentById.value.get(item.content_id)?.title || "未命名内容";
}

function typeLabel(item: ReviewItem): string {
  const type = item.content_type ?? contentById.value.get(item.content_id)?.content_type;
  return type ? CONTENT_TYPE_LABELS[type as keyof typeof CONTENT_TYPE_LABELS] ?? type : "学习内容";
}

function dueLabel(item: ReviewItem): string {
  if (!item.next_review_at) return "未排期";
  const date = dueDate(item);
  if (date < today) {
    const days = Math.round((new Date(`${today}T00:00:00+08:00`).getTime() - new Date(`${date}T00:00:00+08:00`).getTime()) / 86400000);
    return `逾期 ${days} 天`;
  }
  if (date === today) return "今日到期";
  return date.slice(5).replace("-", " 月 ") + " 日";
}

function sourceLabel(item: ReviewItem): string {
  return item.review_type === "wrong_question" ? "错题复习" : item.review_type === "manual" ? "手动添加" : "定期复习";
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
  rescheduleDate.value = item.next_review_at ? item.next_review_at.slice(0, 10) : today;
  rescheduleReason.value = "";
  rescheduleOpen.value = true;
}

async function submitReschedule(): Promise<void> {
  if (!rescheduleItem.value || saving.value) return;
  saving.value = true;
  try {
    await rescheduleReview(rescheduleItem.value.id, {
      new_next_review_at: `${rescheduleDate.value}T23:59:00+08:00`,
      reason: rescheduleReason.value.trim() || undefined,
    });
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
    const [projectData, reviewData, activityData, goalData, contentData] = await Promise.all([
      fetchProject(projectId.value),
      fetchReviewItems({page: 1, page_size: 100, project_id: projectId.value}),
      fetchScheduledActivities({from: today, to: today, project_id: projectId.value}),
      fetchDailyGoals({from: today, to: today}),
      fetchContents({page: 1, page_size: 100, status: "all"}),
    ]);
    project.value = projectData;
    items.value = reviewData.items;
    activities.value = activityData.items;
    goals.value = goalData.items;
    contents.value = contentData.items;
    const recordResults = await Promise.all(
      reviewData.items.map((item) => fetchReviewRecords(item.id, 1, 50).catch(() => ({items: []}))),
    );
    recordsByItem.value = Object.fromEntries(
      reviewData.items.map((item, index) => [item.id, recordResults[index].items]),
    );
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function startReview(item: ReviewItem): void {
  void router.push(`/projects/${projectId.value}/reviews/${item.id}/execute`);
}

onMounted(load);
</script>

<template>
  <div class="lr-page review-page">
    <div v-if="loading" class="review-loading"><LrSkeleton :height="22" width="200px"/><LrSkeleton :height="100" width="100%"/><LrSkeleton :height="280" width="100%"/></div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else-if="project">
      <RebuildProjectHeader :project="project" section="掌握与复习 · 复习" description="管理当前项目的复习队列与学习巩固。">
        <template #actions>
          <RouterLink class="review-header-link" to="/reviews">全局复习中心</RouterLink>
          <RouterLink class="review-header-link" :to="`/projects/${projectId}/settings#review`">复习设置</RouterLink>
          <LrButton variant="secondary" @click="tab = 'records'">复习记录</LrButton>
        </template>
      </RebuildProjectHeader>
      <RebuildMasteryReviewNav :project-id="project.id"/>

      <div class="review-stats">
        <LrStatCard label="今日待复习" :value="todayItems.length" hint="计划日期为今天"/>
        <LrStatCard label="已逾期" :value="overdueItems.length" hint="仅提示，不自动改期" :tone="overdueItems.length > 0 ? 'danger' : 'neutral'"/>
        <LrStatCard label="未来 7 天" :value="futureItems.length" hint="未来七天计划"/>
        <LrStatCard label="本周已完成" :value="weekRecords.length" hint="实际复习次数" tone="success"/>
      </div>

      <LrCard padding="lg" class="today-card">
        <div class="section-head"><div><h2>今日复习安排</h2><p>复习负荷以今日学习时间预算为参考。</p></div><LrBadge tone="neutral">均衡模式 · 默认</LrBadge></div>
        <div class="today-arrangement">
          <div class="today-number"><strong>{{ todayReviewMinutes || "—" }}</strong><span>分钟 · 今日复习计划</span></div>
          <div class="today-number"><strong>{{ todayGoal ?? "—" }}</strong><span>分钟 · 今日学习预算</span></div>
          <div class="today-progress">
            <div class="today-progress-head"><span>今日复习进度</span><strong>{{ progressDone }} / {{ progressTotal }}</strong></div>
            <div class="progress-track"><span :style="{width: `${progressPercent}%`}"/></div>
            <p>{{ progressDone < progressTotal ? `今日预计还需复习 ${progressTotal - progressDone} 项，可以根据实际情况调整计划。` : "今日复习计划已完成。" }}</p>
          </div>
        </div>
      </LrCard>

      <LrCard padding="lg">
        <div class="section-head"><div><h2>复习队列</h2><p>逾期只提示和建议，不自动修改原定日期。</p></div><span class="lr-caption">共 {{ activeItems.length }} 项</span></div>
        <div class="queue-tabs" role="tablist" aria-label="复习队列视图">
          <button :class="{'queue-tab--active': tab === 'pending'}" type="button" @click="tab = 'pending'">待复习 <span>{{ pendingItems.length }}</span></button>
          <button :class="{'queue-tab--active': tab === 'upcoming'}" type="button" @click="tab = 'upcoming'">即将到期 <span>{{ futureItems.length }}</span></button>
          <button :class="{'queue-tab--active': tab === 'records'}" type="button" @click="tab = 'records'">复习记录 <span>{{ allRecordRows.length }}</span></button>
        </div>

        <LrEmptyState v-if="tab !== 'records' && queueItems.length === 0" :title="tab === 'pending' ? '今天没有待复习内容' : '未来七天没有复习安排'" description="复习计划会按掌握度与遗忘情况自动生成。" compact/>

        <div v-else-if="tab === 'records'" class="record-list">
          <LrEmptyState v-if="allRecordRows.length === 0" title="还没有复习记录" description="完成一次复习后，记录会保留在这里。" compact/>
          <article v-for="row in allRecordRows" :key="row.record.id" class="record-row">
            <span class="record-dot" aria-hidden="true"/>
            <div><strong>{{ titleOf(row.item) }}</strong><p>{{ row.record.reviewed_at.slice(0, 10) }} · {{ row.record.performance }} · {{ row.record.duration_minutes ?? "—" }} 分钟</p></div>
            <LrBadge :tone="row.record.performance === 'again' ? 'danger' : row.record.performance === 'hard' ? 'warning' : 'success'">{{ row.record.performance }}</LrBadge>
          </article>
        </div>

        <div v-else class="queue-list">
          <article v-for="item in queueItems" :key="item.id" class="queue-card">
            <div class="queue-main">
              <div class="queue-title-row"><strong>{{ titleOf(item) }}</strong><LrBadge :tone="dueDate(item) < today ? 'danger' : 'info'">{{ dueLabel(item) }}</LrBadge></div>
              <p>{{ typeLabel(item) }} · {{ sourceLabel(item) }}<template v-if="item.record_count"> · 已复习 {{ item.record_count }} 次</template></p>
              <small v-if="plannedMinutesByReview.get(item.id)">预计 {{ plannedMinutesByReview.get(item.id) }} 分钟</small>
              <small v-else>预计时长未设置</small>
            </div>
            <div class="queue-actions">
              <LrButton size="sm" variant="primary" @click="startReview(item)">开始复习</LrButton>
              <LrButton size="sm" variant="ghost" @click="openDetail(item)">查看详情</LrButton>
              <LrButton size="sm" variant="ghost" @click="openReschedule(item)">调整日期</LrButton>
            </div>
          </article>
        </div>
      </LrCard>
    </template>

    <LrDrawer :open="detailOpen && selectedItem !== null" :title="selectedItem ? titleOf(selectedItem) : ''" :description="selectedItem ? `${typeLabel(selectedItem)} · ${project?.name ?? ''}` : ''" @close="detailOpen = false">
      <template v-if="selectedItem">
        <section class="drawer-section"><div class="drawer-grid"><div><span class="lr-caption">计划日期</span><strong>{{ dueLabel(selectedItem) }}</strong></div><div><span class="lr-caption">复习来源</span><strong>{{ sourceLabel(selectedItem) }}</strong></div><div><span class="lr-caption">已复习次数</span><strong>{{ selectedItem.record_count }} 次</strong></div><div><span class="lr-caption">下次复习</span><strong>{{ selectedItem.next_review_at?.slice(0, 10) ?? "未排期" }}</strong></div></div></section>
        <section class="drawer-section"><div class="section-head"><h3>复习记录</h3><span class="lr-caption">只追加不覆盖</span></div><LrEmptyState v-if="!recordsByItem[selectedItem.id]?.length" title="还没有复习记录" description="完成一次复习后会保留实际结果。" compact/><div v-else class="record-list"><article v-for="record in recordsByItem[selectedItem.id]" :key="record.id" class="record-row"><span class="record-dot" aria-hidden="true"/><div><strong>{{ record.reviewed_at.slice(0, 10) }}</strong><p>{{ record.performance }} · {{ record.duration_minutes ?? "—" }} 分钟 · {{ record.user_feedback || "无备注" }}</p></div></article></div></section>
      </template>
      <template #footer><LrButton variant="ghost" @click="detailOpen = false">关闭</LrButton><LrButton v-if="selectedItem" variant="primary" @click="startReview(selectedItem)">开始复习</LrButton></template>
    </LrDrawer>

    <LrDialog :open="rescheduleOpen" title="调整复习日期" description="调整会保留原计划日期记录；这不等同于完成复习。" confirm-label="确认调整" :prevent-close="saving" @close="rescheduleOpen = false" @confirm="submitReschedule">
      <div class="reschedule-form"><LrInput id="reschedule-date" v-model="rescheduleDate" label="新的计划日期" type="date"/><label class="lr-field"><span class="lr-field__label">调整原因（可选）</span><textarea v-model="rescheduleReason" class="review-textarea" rows="3" placeholder="例如：本周时间不足"/></label></div>
    </LrDialog>
  </div>
</template>

<style scoped>
.review-loading { display: flex; flex-direction: column; gap: 14px; }
.review-header-link { align-self: center; color: var(--lr-brand-strong); font-size: var(--lr-text-sm); text-decoration: none; }
.review-stats { display: grid; gap: 12px; grid-template-columns: repeat(4, minmax(0, 1fr)); }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
.section-head h2, .section-head h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-head p { margin: 4px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.today-arrangement { display: grid; align-items: center; gap: 26px; grid-template-columns: 150px 150px minmax(0, 1fr); margin-top: 16px; }
.today-number strong { display: block; color: var(--lr-ink); font-size: var(--lr-text-2xl); font-weight: 500; line-height: 1.1; }
.today-number span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.today-progress-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.today-progress-head strong { color: var(--lr-ink); font-weight: 500; }
.progress-track { overflow: hidden; height: 8px; margin-top: 8px; border-radius: 99px; background: var(--lr-surface-muted); }
.progress-track span { display: block; height: 100%; border-radius: inherit; background: var(--lr-brand); }
.today-progress p { margin: 8px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.queue-tabs { display: flex; flex-wrap: wrap; gap: 2px; padding: 4px; margin-top: 14px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); }
.queue-tabs button { min-height: 31px; padding: 0 11px; border: 0; border-radius: 6px; background: transparent; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); cursor: pointer; }
.queue-tabs button span { margin-left: 4px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.queue-tabs .queue-tab--active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 500; }
.queue-list, .record-list { display: flex; flex-direction: column; gap: 0; margin-top: 12px; }
.queue-card { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 13px 4px; border-bottom: 1px solid var(--lr-border-soft); }
.queue-card:last-child { border-bottom: 0; }
.queue-main { min-width: 0; flex: 1; }
.queue-title-row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.queue-title-row strong { color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 500; }
.queue-main p { margin: 4px 0 2px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.queue-main small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.queue-actions { display: flex; flex-shrink: 0; flex-wrap: wrap; gap: 6px; }
.record-row { display: flex; align-items: flex-start; gap: 9px; padding: 9px 4px; border-bottom: 1px solid var(--lr-border-soft); }
.record-row:last-child { border-bottom: 0; }
.record-dot { width: 7px; height: 7px; flex-shrink: 0; margin-top: 6px; border-radius: 50%; background: var(--lr-brand); }
.record-row > div { min-width: 0; flex: 1; }
.record-row strong { color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.record-row p { margin: 2px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.drawer-section { padding-bottom: 18px; margin-bottom: 18px; border-bottom: 1px solid var(--lr-border-soft); }
.drawer-section:last-child { border-bottom: 0; }
.drawer-grid { display: grid; gap: 10px; grid-template-columns: repeat(2, minmax(0, 1fr)); }
.drawer-grid div { display: flex; flex-direction: column; gap: 3px; padding: 10px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); }
.drawer-grid strong { color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 500; }
.reschedule-form { display: flex; flex-direction: column; gap: 12px; }
.lr-field { display: flex; flex-direction: column; gap: 5px; }
.lr-field__label { color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.review-textarea { width: 100%; padding: 9px 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-base); resize: vertical; }
@media (max-width: 1000px) { .review-stats { grid-template-columns: repeat(2, minmax(0, 1fr)); } .today-arrangement { grid-template-columns: 1fr 1fr; } .today-progress { grid-column: 1 / -1; } }
@media (max-width: 650px) { .today-arrangement { grid-template-columns: 1fr; } .today-progress { grid-column: auto; } .queue-card { align-items: flex-start; flex-direction: column; } .queue-actions { width: 100%; } }
</style>
