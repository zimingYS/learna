<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {fetchReviewItems, submitReview, type ReviewItem, type ReviewItemStatus, type ReviewPerformance} from "../../api/review";
import {describeError} from "../../api/http";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";

const reviews = ref<ReviewItem[]>([]);
const projects = ref<ProjectItem[]>([]);
const projectFilter = ref("");
const statusFilter = ref<ReviewItemStatus | "">("");
const loading = ref(true);
const error = ref("");
const selected = ref<ReviewItem | null>(null);
const dialogOpen = ref(false);
const performance = ref<ReviewPerformance>("good");
const feedback = ref("");
const saving = ref(false);

const projectOptions = computed(() => [
  {value: "", label: "全部项目"},
  ...projects.value.map((project) => ({value: project.id, label: project.name})),
]);
const statusOptions = [
  {value: "", label: "全部状态"},
  {value: "active", label: "进行中"},
  {value: "paused", label: "已暂停"},
  {value: "archived", label: "已归档"},
];
const performanceOptions = [
  {value: "again", label: "没想起来"},
  {value: "hard", label: "有点难"},
  {value: "good", label: "正常"},
  {value: "easy", label: "很容易"},
];

const visibleReviews = computed(() =>
  reviews.value.filter((item) => statusFilter.value === "" || item.status === statusFilter.value),
);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, reviewData] = await Promise.all([
      fetchProjects({page: 1, page_size: 100}),
      fetchReviewItems({
        page: 1,
        page_size: 100,
        project_id: projectFilter.value || undefined,
        status: statusFilter.value || undefined,
      }),
    ]);
    projects.value = projectData.items;
    reviews.value = reviewData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function openReview(item: ReviewItem): void {
  selected.value = item;
  performance.value = "good";
  feedback.value = "";
  dialogOpen.value = true;
}

async function submit(): Promise<void> {
  if (!selected.value || saving.value) return;
  saving.value = true;
  try {
    await submitReview(selected.value.id, {performance: performance.value, user_feedback: feedback.value.trim() || undefined});
    dialogOpen.value = false;
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <LrPageHeader eyebrow="复习" title="复习中心" description="逾期只生成建议，不会自动修改复习时间。">
      <template #actions>
        <div class="filter-row">
          <LrSelect id="review-project" v-model="projectFilter" :options="projectOptions" placeholder="全部项目" @update="load"/>
          <LrSelect id="review-status" v-model="statusFilter" :options="statusOptions" placeholder="全部状态" @update="load"/>
        </div>
      </template>
    </LrPageHeader>

    <LrErrorState v-if="error" :message="error" @retry="load"/>

    <LrCard v-if="loading" padding="lg"><p class="lr-caption">正在读取复习队列…</p></LrCard>
    <LrEmptyState v-else-if="visibleReviews.length === 0" title="当前没有复习项" description="完成学习后可以把学习内容加入复习队列。" />
    <LrCard v-else padding="lg">
      <div class="section-head"><h2>复习队列</h2><span class="lr-caption">{{ visibleReviews.length }} 项</span></div>
      <ul class="review-list">
        <li v-for="item in visibleReviews" :key="item.id">
          <div>
            <strong>{{ item.content_title }}</strong>
            <p>{{ item.status }} · 下次 {{ item.next_review_at ? item.next_review_at.slice(0, 10) : "未排期" }} · 已复习 {{ item.record_count }} 次</p>
          </div>
          <div class="review-actions">
            <LrBadge :tone="item.status === 'active' ? 'info' : 'neutral'">{{ item.algorithm_version }}</LrBadge>
            <LrButton size="sm" variant="primary" :disabled="item.status !== 'active'" @click="openReview(item)">完成复习</LrButton>
          </div>
        </li>
      </ul>
    </LrCard>

    <LrDialog :open="dialogOpen" :title="`完成复习${selected ? `：${selected.content_title}` : ''}`" description="选择本次回忆程度，系统会据此计算下次复习时间。" confirm-label="提交反馈" :prevent-close="saving" @close="dialogOpen = false" @confirm="submit">
      <div class="review-form">
        <label class="lr-field"><span class="lr-field__label">记忆程度</span><select v-model="performance" class="lr-select"><option v-for="option in performanceOptions" :key="option.value" :value="option.value">{{ option.label }}</option></select></label>
        <label class="lr-field"><span class="lr-field__label">备注（可选）</span><textarea v-model="feedback" class="lr-textarea" rows="3" placeholder="记录这次复习的感受或问题"/></label>
      </div>
    </LrDialog>
  </div>
</template>

<style scoped>
.filter-row { display: flex; flex-wrap: wrap; gap: 8px; }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
.section-head h2 { margin: 0; color: var(--lr-ink); font-size: 15px; font-weight: 500; }
.review-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 12px 0 0; list-style: none; }
.review-list li { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 11px 0; border-bottom: 1px solid var(--lr-border-soft); }
.review-list li:last-child { border-bottom: 0; }
.review-list strong { color: var(--lr-ink); font-size: 12.5px; font-weight: 500; }
.review-list p { margin: 3px 0 0; color: var(--lr-ink-tertiary); font-size: 11px; }
.review-actions { display: flex; flex-shrink: 0; align-items: center; gap: 8px; }
.review-form { display: flex; flex-direction: column; gap: 12px; }
.lr-field { display: flex; flex-direction: column; gap: 5px; }
.lr-field__label { color: var(--lr-ink-secondary); font-size: 11.5px; }
.lr-select, .lr-textarea { width: 100%; min-height: 40px; padding: 0 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: 13px; }
.lr-textarea { padding: 9px 10px; }
@media (max-width: 600px) { .review-list li { align-items: flex-start; flex-direction: column; } }
</style>
