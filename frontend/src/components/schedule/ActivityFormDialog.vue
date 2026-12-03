<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {fetchContents, type ContentItem} from "../../api/contents";
import {describeError} from "../../api/http";
import {fetchTasks, type TaskItem} from "../../api/planning";
import type {ProjectItem} from "../../api/projects";
import {fetchReviewItems, type ReviewItem} from "../../api/review";
import {
  createScheduledActivity,
  fetchScheduledActivities,
  type CreateScheduledActivityInput,
  type ScheduleActivityType,
  type ScheduledActivity,
  type UpdateScheduledActivityInput,
  updateScheduledActivity,
} from "../../api/schedule";
import ModalDialog from "../ui/ModalDialog.vue";
import {businessDateTimeIso, businessDateTimeInput} from "../../lib/business-date";
import {
  ACTIVITY_TYPE_LABELS,
  ACTIVITY_TYPE_OPTIONS,
  toRfc3339,
  validateActivityDraft,
} from "../../views/schedule/schedule-rules";

const props = defineProps<{
  open: boolean;
  date: string;
  projects: ProjectItem[];
  activity?: ScheduledActivity | null;
  presetProjectId?: string;
  presetTaskId?: string;
  presetReviewItemId?: string;
}>();

const isEditing = computed(() => props.activity != null);

const emit = defineEmits<{close: []; saved: []}>();

const scheduledDate = ref("");
const type = ref<ScheduleActivityType>("free_learning");
const projectId = ref("");
const taskId = ref("");
const contentId = ref("");
const reviewItemId = ref("");
const startsAt = ref("");
const endsAt = ref("");
const minutes = ref(60);
const allowConflict = ref(false);
const tasks = ref<TaskItem[]>([]);
const contents = ref<ContentItem[]>([]);
const reviewItems = ref<ReviewItem[]>([]);
const dayActivities = ref<ScheduledActivity[]>([]);
const loading = ref(false);
const error = ref("");

watch(
  () => props.open,
  async (open) => {
    if (!open) return;
    resetForm();
    await Promise.all([loadContents(), loadReviews(), loadDayActivities()]);
  },
);

watch(scheduledDate, async () => {
  await loadDayActivities();
});

watch(projectId, async (id) => {
  taskId.value = "";
  tasks.value = [];
  if (props.activity) {
    taskId.value = props.activity.task_id ?? "";
    return;
  }
  if (id !== "" && type.value === "task") {
    await loadTasks(id);
  }
});

watch(type, async (next) => {
  if (next !== "task" || props.activity || projectId.value === "") {
    return;
  }
  await loadTasks(projectId.value);
});

function toLocalInput(value: string): string {
  return businessDateTimeInput(value);
}

function resetForm(): void {
  const activity = props.activity;
  scheduledDate.value = activity?.scheduled_date ?? props.date;
  type.value = activity?.activity_type ?? (props.presetReviewItemId ? "review" : props.presetTaskId ? "task" : "free_learning");
  projectId.value = activity
    ? (activity.project_id ?? "")
    : (props.presetProjectId ?? "");
  taskId.value = activity?.task_id ?? props.presetTaskId ?? "";
  contentId.value = activity?.content_id ?? "";
  reviewItemId.value = activity?.review_item_id ?? props.presetReviewItemId ?? "";
  startsAt.value = activity?.starts_at ? toLocalInput(activity.starts_at) : "";
  endsAt.value = activity?.ends_at ? toLocalInput(activity.ends_at) : "";
  minutes.value = activity?.planned_minutes ?? 60;
  allowConflict.value = false;
  error.value = "";
}

async function loadContents(): Promise<void> {
  try {
    const data = await fetchContents({page: 1, page_size: 100, status: "active"});
    contents.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function loadReviews(): Promise<void> {
  try {
    const data = await fetchReviewItems({page: 1, page_size: 100, status: "active"});
    reviewItems.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function loadDayActivities(): Promise<void> {
  if (scheduledDate.value === "") {
    dayActivities.value = [];
    return;
  }
  try {
    const data = await fetchScheduledActivities({
      from: scheduledDate.value,
      to: scheduledDate.value,
    });
    dayActivities.value = data.items;
  } catch {
    dayActivities.value = [];
  }
}

const conflictText = computed(() => {
  if (startsAt.value === "" || endsAt.value === "") return "";

  const start = new Date(businessDateTimeIso(startsAt.value)).getTime();
  const end = new Date(businessDateTimeIso(endsAt.value)).getTime();
  if (Number.isNaN(start) || Number.isNaN(end) || end <= start) return "";

  const conflict = dayActivities.value.find((item) => {
    if (item.id === props.activity?.id || item.starts_at === null || item.ends_at === null) {
      return false;
    }
    const otherStart = new Date(item.starts_at).getTime();
    const otherEnd = new Date(item.ends_at).getTime();
    return start < otherEnd && end > otherStart;
  });

  return conflict
    ? `该时段与「${conflict.title ?? ACTIVITY_TYPE_LABELS[conflict.activity_type]}」重叠；如确需同时安排，请勾选允许冲突。`
    : "";
});

async function loadTasks(id: string): Promise<void> {
  try {
    const data = await fetchTasks(id, {page: 1, page_size: 100});
    tasks.value = data.items;
    taskId.value = props.presetTaskId
      ? (data.items.find((item) => item.id === props.presetTaskId)?.id ?? "")
      : (data.items[0]?.id ?? "");
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function submit(): Promise<void> {
  error.value = "";
  const invalid = validateActivityDraft(
    scheduledDate.value,
    startsAt.value,
    endsAt.value,
    minutes.value,
    type.value,
    type.value === "task" ? taskId.value : "",
    type.value === "review" ? reviewItemId.value : "",
  );
  if (invalid !== null) {
    error.value = invalid;
    return;
  }

  const input: CreateScheduledActivityInput = {
    scheduled_date: scheduledDate.value,
    planned_minutes: minutes.value,
    activity_type: type.value,
    allow_conflict: allowConflict.value,
  };
  if (startsAt.value !== "") {
    input.starts_at = toRfc3339(startsAt.value);
  }
  if (endsAt.value !== "") {
    input.ends_at = toRfc3339(endsAt.value);
  }
  if (type.value === "task") {
    input.task_id = taskId.value;
  } else if (type.value === "review") {
    input.review_item_id = reviewItemId.value;
  }
  if (type.value === "free_learning" && contentId.value !== "") {
    input.content_id = contentId.value;
  }
  if (projectId.value !== "") {
    input.project_id = projectId.value;
  }

  loading.value = true;
  try {
    if (isEditing.value && props.activity) {
      const update: UpdateScheduledActivityInput = {
        scheduled_date: scheduledDate.value,
        planned_minutes: minutes.value,
        allow_conflict: allowConflict.value,
        starts_at: startsAt.value === "" ? null : toRfc3339(startsAt.value),
        ends_at: endsAt.value === "" ? null : toRfc3339(endsAt.value),
      };
      await updateScheduledActivity(props.activity.id, update);
    } else {
      await createScheduledActivity(input);
    }
    emit("saved");
    emit("close");
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <ModalDialog
    :open="open"
    :title="isEditing ? '编辑计划活动' : '添加计划活动'"
    :description="isEditing ? '修改日期、时间或分钟数；关联对象与计划类型保持不变。' : '计划与实际学习分开保存；完成计划不会自动生成学习记录。'"
    :prevent-close="loading"
    @close="emit('close')"
  >
    <form class="pf-form" @submit.prevent="submit">
      <div class="pf-row">
        <label class="pf-group">
          <span class="pf-label">日期<span class="pf-required">*</span></span>
          <input v-model="scheduledDate" class="pf-input" type="date">
        </label>
        <label v-if="!isEditing" class="pf-group">
          <span class="pf-label">计划类型</span>
          <select v-model="type" class="pf-input">
            <option v-for="item in ACTIVITY_TYPE_OPTIONS" :key="item.value" :value="item.value">
              {{ item.label }}
            </option>
          </select>
        </label>
        <div v-else class="pf-group">
          <span class="pf-label">计划类型</span>
          <span class="readonly-value">{{ ACTIVITY_TYPE_LABELS[type] }}</span>
        </div>
      </div>

      <template v-if="!isEditing">
      <div v-if="type === 'task'" class="pf-row">
        <label class="pf-group">
          <span class="pf-label">项目</span>
          <select v-model="projectId" class="pf-input">
            <option value="">请选择项目</option>
            <option v-for="project in projects" :key="project.id" :value="project.id">
              {{ project.name }}
            </option>
          </select>
        </label>
        <label class="pf-group">
          <span class="pf-label">任务</span>
          <select v-model="taskId" class="pf-input" :disabled="projectId === ''">
            <option value="">请选择任务</option>
            <option v-for="task in tasks" :key="task.id" :value="task.id">
              {{ task.title }}
            </option>
          </select>
        </label>
      </div>

      <label v-else-if="type === 'review'" class="pf-group">
        <span class="pf-label">复习项</span>
        <select v-model="reviewItemId" class="pf-input">
          <option value="">请选择复习项</option>
          <option v-for="item in reviewItems" :key="item.id" :value="item.id">
            {{ item.content_title }}
          </option>
        </select>
      </label>

      <label v-else class="pf-group">
        <span class="pf-label">内容（可选）</span>
        <select v-model="contentId" class="pf-input">
          <option value="">不指定内容</option>
          <option v-for="content in contents" :key="content.id" :value="content.id">
            {{ content.title }}
          </option>
        </select>
      </label>
      </template>

      <div class="pf-row">
        <label class="pf-group">
          <span class="pf-label">开始时间（可选）</span>
          <input v-model="startsAt" class="pf-input" type="datetime-local">
        </label>
        <label class="pf-group">
          <span class="pf-label">结束时间（可选）</span>
          <input v-model="endsAt" class="pf-input" type="datetime-local">
        </label>
        <label class="pf-group minutes-field">
          <span class="pf-label">计划分钟数</span>
          <input v-model.number="minutes" class="pf-input" type="number" min="0" max="1440">
        </label>
      </div>

      <p v-if="conflictText" class="conflict-hint" role="status">{{ conflictText }}</p>

      <label class="inline-option">
        <input v-model="allowConflict" type="checkbox">
        允许与已有计划时间冲突
      </label>

      <p v-if="error" class="pf-error" role="alert">{{ error }}</p>

      <div class="pf-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="emit('close')">取消</button>
        <button class="pf-btn pf-btn--primary" type="submit" :disabled="loading">
          {{ loading ? "保存中…" : "保存计划" }}
        </button>
      </div>
    </form>
  </ModalDialog>
</template>

<style scoped>
.minutes-field {
  width: 140px;
  flex-shrink: 0;
}

.readonly-value {
  display: flex;
  min-height: 42px;
  align-items: center;

  color: var(--ink-2);
  font-size: 13.5px;
}

.inline-option {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: var(--ink-3);
  font-size: 12.5px;
}

.conflict-hint {
  padding: 9px 12px;
  margin: 0;

  border: 1px solid var(--amber-line);
  border-radius: var(--radius-control);

  background: var(--amber-soft);
  color: var(--amber-ink);

  font-size: 12px;
  line-height: 1.6;
}
</style>
