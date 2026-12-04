<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref} from "vue";
import {RouterLink, useRoute, useRouter} from "vue-router";
import {fetchContent, type ContentDetailItem} from "../../api/contents";
import {fetchReviewItem, fetchReviewRecords, submitReview, type ReviewItem, type ReviewRecord} from "../../api/review";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import {businessDateOf, businessDateTimeText} from "../../lib/business-date";
import {CONTENT_TYPE_LABELS} from "../../views/contents/contents-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import {showLrToast} from "../components/lrToast";

const route = useRoute();
const router = useRouter();
const projectId = computed(() => String(route.params.projectId ?? ""));
const reviewId = computed(() => String(route.params.reviewId ?? ""));
const project = ref<ProjectItem | null>(null);
const item = ref<ReviewItem | null>(null);
const content = ref<ContentDetailItem | null>(null);
const records = ref<ReviewRecord[]>([]);
const loading = ref(true);
const error = ref("");
const running = ref(false);
const elapsed = ref(0);
const notes = ref("");
const performance = ref<"again" | "hard" | "good" | "easy">("good");
const saving = ref(false);
const result = ref<ReviewRecord | null>(null);
let timer: number | null = null;

const totalSeconds = computed(() => Math.max(1, Math.floor(elapsed.value)));
const durationText = computed(() => {
  const minutes = Math.floor(elapsed.value / 60);
  const seconds = elapsed.value % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
});
const typeLabel = computed(() => {
  const type = item.value?.content_type ?? content.value?.content_type;
  return type ? CONTENT_TYPE_LABELS[type as keyof typeof CONTENT_TYPE_LABELS] ?? type : "学习内容";
});

const performanceOptions = [
  {value: "again", label: "没想起来", hint: "Again：需要继续学习"},
  {value: "hard", label: "有点难", hint: "Hard：勉强回忆，间隔缩短"},
  {value: "good", label: "正常", hint: "Good：正常回忆，按计划推进"},
  {value: "easy", label: "很容易", hint: "Easy：轻松掌握，间隔延长"},
];

function start(): void {
  if (running.value) return;
  running.value = true;
  timer = window.setInterval(() => { elapsed.value += 1; }, 1000);
}

function pause(): void {
  running.value = false;
  if (timer !== null) {
    window.clearInterval(timer);
    timer = null;
  }
}

async function submit(): Promise<void> {
  if (!item.value || saving.value) return;
  if (elapsed.value === 0 && notes.value.trim() === "") {
    error.value = "请先开始复习或记录本次复习情况。";
    return;
  }
  pause();
  saving.value = true;
  try {
    result.value = await submitReview(item.value.id, {
      performance: performance.value,
      user_feedback: notes.value.trim() || undefined,
      duration_minutes: Math.max(1, Math.round(totalSeconds.value / 60)),
    });
    item.value = await fetchReviewItem(reviewId.value);
    showLrToast("复习记录已保存");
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
    const [projectData, reviewData, recordsData] = await Promise.all([
      fetchProject(projectId.value),
      fetchReviewItem(reviewId.value),
      fetchReviewRecords(reviewId.value, 1, 20),
    ]);
    project.value = projectData;
    item.value = reviewData;
    records.value = recordsData.items;
    if (reviewData.content_id) {
      content.value = await fetchContent(reviewData.content_id);
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
onBeforeUnmount(pause);
</script>

<template>
  <div class="lr-page review-execute">
    <div v-if="loading" class="execute-loading"><LrSkeleton :height="24" width="260px"/><LrSkeleton :height="180" width="100%"/></div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else-if="item && project">
      <header class="execute-header">
        <RouterLink class="execute-back" :to="`/projects/${projectId}/reviews`">← 退出复习</RouterLink>
        <div class="execute-title"><span class="lr-caption">复习执行 · {{ project.name }}</span><strong>{{ item.content_title }}</strong></div>
        <LrBadge :tone="result ? 'success' : 'info'">{{ result ? "已完成" : running ? "进行中" : "待开始" }}</LrBadge>
      </header>

      <template v-if="result">
        <LrEmptyState title="本次复习已记录" :description="`本次评价：${performanceOptions.find((option) => option.value === performance)?.label}，实际用时 ${Math.max(1, Math.round(totalSeconds / 60))} 分钟。`">
          <template #actions>
            <LrButton variant="primary" @click="router.push(`/projects/${projectId}/reviews`)">返回复习队列</LrButton>
            <LrButton variant="secondary" @click="router.push(`/projects/${projectId}/mastery/${item.project_content_id ?? ''}`)">查看掌握度</LrButton>
          </template>
        </LrEmptyState>
      </template>

      <template v-else>
        <div class="execute-grid">
          <LrCard padding="lg" class="execute-main">
            <div class="execute-meta"><span>{{ typeLabel }} · {{ item.review_type === "wrong_question" ? "错题复习" : item.review_type === "manual" ? "手动复习" : "定期复习" }}</span><span>下次计划：{{ item.next_review_at ? businessDateOf(item.next_review_at) : "未排期" }}</span></div>
            <h2>本次复习目标</h2>
            <p class="execute-description">{{ content?.description || "重新梳理该内容的核心概念，并完成一次独立回忆或实践。" }}</p>
            <div class="related-links">
              <RouterLink v-if="item.project_content_id" class="lr-link" :to="`/projects/${projectId}/mastery/${item.project_content_id}`">查看掌握度详情 →</RouterLink>
              <RouterLink class="lr-link" :to="`/projects/${projectId}/reviews`">查看相关资料 →</RouterLink>
            </div>
            <div class="execute-facts"><span>预计用时：未设置（后端无预计时长字段）</span><span>上次复习：{{ records[0] ? businessDateTimeText(records[0].reviewed_at).slice(0, 10) : "尚未复习" }}</span></div>

            <label class="execute-notes"><span class="lr-caption">本次复习记录</span><textarea v-model="notes" rows="8" placeholder="记录回忆、练习、代码实践或仍然存在的问题…"/></label>
          </LrCard>

          <aside class="execute-side">
            <LrCard padding="lg">
              <span class="lr-caption">复习计时</span>
              <strong class="execute-timer">{{ durationText }}</strong>
              <div class="execute-timer-actions">
                <LrButton v-if="!running" variant="primary" block @click="start">开始本次复习</LrButton>
                <LrButton v-else variant="secondary" block @click="pause">暂停计时</LrButton>
              </div>
              <p class="lr-caption">复习结果会保存为独立复习记录，不覆盖历史。</p>
            </LrCard>
          </aside>
        </div>

        <LrCard padding="lg">
          <div class="section-head"><div><h2>本次复习评价</h2><p>完成一次复习不代表一定提高掌握度，按真实情况记录。</p></div></div>
          <div class="performance-options">
            <button v-for="option in performanceOptions" :key="option.value" :class="['performance-option', {'performance-option--active': performance === option.value}]" type="button" @click="performance = option.value as typeof performance">
              <strong>{{ option.label }}</strong>
              <span>{{ option.hint }}</span>
            </button>
          </div>
          <div class="execute-submit"><LrButton variant="primary" :loading="saving" @click="submit">提交复习评价</LrButton></div>
        </LrCard>
      </template>
    </template>
  </div>
</template>

<style scoped>
.execute-loading { display: flex; flex-direction: column; gap: 14px; }
.execute-header { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding-bottom: 14px; border-bottom: 1px solid var(--lr-border-soft); }
.execute-back { color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); text-decoration: none; }
.execute-title { display: flex; min-width: 0; flex: 1; flex-direction: column; gap: 2px; }
.execute-title strong { overflow: hidden; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 500; text-overflow: ellipsis; white-space: nowrap; }
.execute-grid { display: grid; align-items: start; gap: 16px; grid-template-columns: minmax(0, 1.4fr) minmax(260px, 0.7fr); }
.execute-meta { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 10px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.execute-main h2 { margin: 20px 0 7px; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.execute-description { margin: 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-base); line-height: 1.75; }
.related-links { display: flex; flex-wrap: wrap; gap: 14px; margin-top: 16px; }
.execute-facts { display: flex; flex-wrap: wrap; gap: 12px 24px; padding: 12px 0; margin-top: 16px; border-top: 1px solid var(--lr-border-soft); border-bottom: 1px solid var(--lr-border-soft); color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.execute-notes { display: flex; flex-direction: column; gap: 6px; margin-top: 16px; }
.execute-notes textarea { width: 100%; padding: 11px 12px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-base); line-height: 1.7; resize: vertical; }
.execute-notes textarea:focus { border-color: var(--lr-brand); outline: none; box-shadow: 0 0 0 3px var(--lr-focus); }
.execute-side { display: flex; flex-direction: column; gap: 16px; }
.execute-timer { display: block; margin: 10px 0 14px; color: var(--lr-ink); font-size: var(--lr-text-display); font-variant-numeric: tabular-nums; font-weight: 500; }
.execute-timer-actions { display: flex; flex-direction: column; gap: 8px; }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
.section-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-head p { margin: 4px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.performance-options { display: grid; gap: 8px; grid-template-columns: repeat(2, minmax(0, 1fr)); margin-top: 14px; }
.performance-option { display: flex; flex-direction: column; gap: 4px; padding: 11px 12px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); text-align: left; cursor: pointer; }
.performance-option strong { color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 500; }
.performance-option span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); line-height: 1.5; }
.performance-option--active { border-color: var(--lr-brand); background: var(--lr-brand-soft); }
.performance-option--active strong { color: var(--lr-brand-strong); }
.execute-submit { display: flex; justify-content: flex-end; margin-top: 16px; }
@media (max-width: 900px) { .execute-grid { grid-template-columns: 1fr; } }
@media (max-width: 600px) { .execute-header { align-items: flex-start; flex-wrap: wrap; } .execute-title { order: 3; flex-basis: 100%; } .performance-options { grid-template-columns: 1fr; } }
</style>
