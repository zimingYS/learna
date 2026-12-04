<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {fetchProjects} from "../../api/projects";
import {fetchTasks} from "../../api/planning";
import {fetchReviewItems} from "../../api/review";
import {createScheduledActivity} from "../../api/schedule";
import {describeError} from "../../api/http";
import {businessToday} from "../../lib/business-date";
import {formatMinutes, toRfc3339} from "../../views/schedule/schedule-rules";
import LrDialog from "./LrDialog.vue";
import LrEmptyState from "./LrEmptyState.vue";
import LrInput from "./LrInput.vue";
import LrTabs from "./LrTabs.vue";
import {showLrToast} from "./lrToast";

const props = withDefaults(
  defineProps<{
    open: boolean;
    defaultTab?: "task" | "review";
    presetTaskId?: string;
    defaultProjectId?: string;
  }>(),
  {defaultTab: "task", presetTaskId: "", defaultProjectId: ""},
);

const emit = defineEmits<{close: []; scheduled: []}>();

interface Candidate {
  key: string;
  kind: "task" | "review";
  id: string;
  title: string;
  meta: string;
  projectId: string | null;
  minutes: number;
}

const tab = ref<"task" | "review">("task");
const tasks = ref<Candidate[]>([]);
const reviews = ref<Candidate[]>([]);
const selectedKey = ref("");
const date = ref(businessToday());
const time = ref("");
const minutes = ref(30);
const loading = ref(false);
const submitting = ref(false);
const error = ref("");

const tabs = [
  {value: "task", label: "学习任务"},
  {value: "review", label: "复习项"},
];
const candidates = computed(() => (tab.value === "task" ? tasks.value : reviews.value));
const selected = computed(() => candidates.value.find((item) => item.key === selectedKey.value) ?? null);

function formatDue(value: string | null): string {
  if (!value) return "未排期";
  const day = value.slice(0, 10);
  return day < businessToday() ? `${day} · 已逾期` : day;
}

async function loadCandidates(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const projectData = await fetchProjects({page: 1, page_size: 50});
    const sourceProjects = props.defaultProjectId
      ? projectData.items.filter((project) => project.id === props.defaultProjectId)
      : projectData.items;
    const taskGroups = await Promise.all(
      sourceProjects.slice(0, 20).map(async (project) => {
        try {
          const data = await fetchTasks(project.id, {page: 1, page_size: 100});
          return data.items
            .filter((task) => task.status !== "completed" && task.status !== "cancelled")
            .map<Candidate>((task) => ({
              key: `task:${task.id}`,
              kind: "task",
              id: task.id,
              title: task.title,
              meta: `${project.name} · ${task.status === "blocked" ? "阻塞" : task.status === "in_progress" ? "进行中" : "待开始"}`,
              projectId: project.id,
              minutes: task.estimated_minutes ?? 30,
            }));
        } catch {
          return [];
        }
      }),
    );
    tasks.value = taskGroups.flat();

    const reviewData = await fetchReviewItems({page: 1, page_size: 50, status: "active", due: "all"});
    reviews.value = reviewData.items
      .slice()
      .sort((left, right) => (left.next_review_at ?? "9999").localeCompare(right.next_review_at ?? "9999"))
      .map<Candidate>((review) => ({
        key: `review:${review.id}`,
        kind: "review",
        id: review.id,
        title: review.content_title,
        meta: `复习 · ${formatDue(review.next_review_at)}`,
        projectId: null,
        minutes: 20,
      }));

    const preset = props.presetTaskId
      ? tasks.value.find((item) => item.id === props.presetTaskId)
      : undefined;
    if (preset) {
      tab.value = "task";
      selectedKey.value = preset.key;
      minutes.value = preset.minutes;
    } else if (tab.value === "review" && reviews.value[0]) {
      selectedKey.value = reviews.value[0].key;
      minutes.value = reviews.value[0].minutes;
    } else if (tab.value === "task" && tasks.value[0]) {
      selectedKey.value = tasks.value[0].key;
      minutes.value = tasks.value[0].minutes;
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

watch(tab, (value) => {
  const list = value === "task" ? tasks.value : reviews.value;
  const first = list[0];
  selectedKey.value = first?.key ?? "";
  minutes.value = first?.minutes ?? 30;
});

function selectCandidate(candidate: Candidate): void {
  selectedKey.value = candidate.key;
  minutes.value = candidate.minutes;
}

async function submit(): Promise<void> {
  if (submitting.value) return;
  const candidate = selected.value;
  if (!candidate) {
    error.value = "请选择要加入今日计划的任务或复习项";
    return;
  }
  if (!Number.isFinite(minutes.value) || minutes.value < 1 || minutes.value > 1440) {
    error.value = "计划时长需在 1–1440 分钟之间";
    return;
  }
  submitting.value = true;
  error.value = "";
  try {
    await createScheduledActivity({
      scheduled_date: date.value,
      starts_at: time.value ? toRfc3339(`${date.value}T${time.value}`) : undefined,
      planned_minutes: minutes.value,
      activity_type: candidate.kind,
      task_id: candidate.kind === "task" ? candidate.id : undefined,
      review_item_id: candidate.kind === "review" ? candidate.id : undefined,
      project_id: candidate.projectId ?? undefined,
    });
    showLrToast("已加入今日计划");
    emit("scheduled");
    emit("close");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    submitting.value = false;
  }
}

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    tab.value = props.defaultTab;
    date.value = businessToday();
    time.value = "";
    void loadCandidates();
  },
  {immediate: true},
);
</script>

<template>
  <LrDialog
    :open="open"
    title="安排今日"
    description="选择一项任务或复习，放进今天。开始学习时会自动计时并沉淀记录。"
    confirm-label="加入今日计划"
    :prevent-close="submitting"
    @close="emit('close')"
    @confirm="submit"
  >
    <div class="schedule-dialog">
      <LrTabs :tabs="tabs" :model-value="tab" aria-label="安排类型" @update="tab = $event as 'task' | 'review'"/>

      <p v-if="loading" class="lr-caption">正在读取可安排内容…</p>
      <LrEmptyState
        v-else-if="candidates.length === 0"
        :title="tab === 'task' ? '没有待安排的任务' : '没有待复习内容'"
        :description="tab === 'task' ? '先在项目中创建一个未完成任务。' : '复习项会在学习完成后加入队列。'"
        compact
      />
      <div v-else class="candidate-list" role="radiogroup" aria-label="选择安排对象">
        <label
          v-for="candidate in candidates"
          :key="candidate.key"
          :class="['candidate', {'is-selected': selectedKey === candidate.key}]"
        >
          <input
            type="radio"
            name="schedule-candidate"
            :value="candidate.key"
            :checked="selectedKey === candidate.key"
            @change="selectCandidate(candidate)"
          />
          <span class="candidate__copy">
            <strong>{{ candidate.title }}</strong>
            <small>{{ candidate.meta }} · 预计 {{ formatMinutes(candidate.minutes) }}</small>
          </span>
        </label>
      </div>

      <div class="schedule-fields">
        <LrInput id="schedule-date" v-model="date" label="安排日期" type="date" required/>
        <LrInput id="schedule-time" v-model="time" label="开始时间（可选）" type="time"/>
        <LrInput
          id="schedule-minutes"
          :model-value="String(minutes)"
          label="计划时长（分钟）"
          type="number"
          required
          @update="minutes = Number($event) || 0"
        />
      </div>
      <p class="lr-caption">不设开始时间也可以安排，稍后从工作台直接开始。冲突会由后端提示。</p>
      <p v-if="error" class="schedule-error" role="alert">{{ error }}</p>
    </div>
  </LrDialog>
</template>

<style scoped>
.schedule-dialog { display: flex; flex-direction: column; gap: 14px; }
.candidate-list { display: flex; max-height: 260px; flex-direction: column; gap: 6px; overflow-y: auto; padding-right: 2px; }
.candidate { display: flex; align-items: flex-start; gap: 10px; padding: 10px 12px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); cursor: pointer; transition: border-color 0.16s ease, background-color 0.16s ease; }
.candidate:hover { border-color: var(--lr-brand); background: var(--lr-brand-soft); }
.candidate.is-selected { border-color: var(--lr-accent); background: var(--lr-accent-soft); }
.candidate input { margin-top: 3px; accent-color: var(--lr-accent); }
.candidate__copy { display: flex; min-width: 0; flex-direction: column; gap: 2px; }
.candidate__copy strong { overflow: hidden; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; text-overflow: ellipsis; white-space: nowrap; }
.candidate__copy small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.schedule-fields { display: grid; gap: 12px; grid-template-columns: repeat(3, minmax(0, 1fr)); }
.schedule-error { margin: 0; color: var(--lr-danger); font-size: var(--lr-text-sm); }
@media (max-width: 640px) { .schedule-fields { grid-template-columns: 1fr; } }
</style>
