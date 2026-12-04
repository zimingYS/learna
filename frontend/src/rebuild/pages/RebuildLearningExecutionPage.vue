<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref, watch} from "vue";
import {RouterLink, useRoute, useRouter} from "vue-router";
import {fetchContents, fetchProjectContents, type ContentItem, type ProjectContentItem} from "../../api/contents";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {fetchTasks, type TaskItem} from "../../api/planning";
import {createReviewItem} from "../../api/review";
import {createSession} from "../../api/sessions";
import {fetchTaskContents} from "../../api/taskContents";
import {describeError} from "../../api/http";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import {useUnsavedGuard} from "../composables/useUnsavedGuard";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import {showLrToast} from "../components/lrToast";

const route = useRoute();
const router = useRouter();
const projectId = computed(() => String(route.params.projectId ?? ""));

const project = ref<ProjectItem | null>(null);
const projectContents = ref<ProjectContentItem[]>([]);
const contents = ref<ContentItem[]>([]);
const tasks = ref<TaskItem[]>([]);
const loading = ref(true);
const error = ref("");
const selectedContentId = ref("");
const selectedTaskId = ref("");
const notes = ref("");
const timerRunning = ref(false);
const elapsedSeconds = ref(0);
const startedAt = ref("");
const saving = ref(false);
const savedSessionId = ref("");
const reviewAdded = ref(false);
let timerHandle: number | null = null;

const titleByContentId = computed(
  () => new Map(contents.value.map((item) => [item.id, item.title])),
);
const contentOptions = computed(() =>
  projectContents.value.map((item) => ({
    value: item.content_id,
    label: titleByContentId.value.get(item.content_id) ?? "未命名内容",
  })),
);
const taskOptions = computed(() =>
  tasks.value
    .filter((task) => task.status !== "completed" && task.status !== "cancelled")
    .map((task) => ({value: task.id, label: task.title})),
);
const selectedContent = computed(
  () => contents.value.find((item) => item.id === selectedContentId.value) ?? null,
);

const selectedProjectContentId = computed(
  () => projectContents.value.find((item) => item.content_id === selectedContentId.value)?.id ?? "",
);
const selectedTask = computed(() => tasks.value.find((item) => item.id === selectedTaskId.value) ?? null);
const formattedElapsed = computed(() => {
  const hours = Math.floor(elapsedSeconds.value / 3600);
  const minutes = Math.floor((elapsedSeconds.value % 3600) / 60);
  const seconds = elapsedSeconds.value % 60;
  return [hours, minutes, seconds].map((value) => String(value).padStart(2, "0")).join(":");
});
const dirty = computed(() => timerRunning.value || notes.value.trim() !== "" || elapsedSeconds.value > 0);
const savedDescription = computed(() => {
  const minutes = formatMinutes(Math.max(1, Math.round(elapsedSeconds.value / 60)));
  const content = selectedContent.value ? `，关联「${selectedContent.value.title}」` : "";
  return `已记录 ${minutes} 学习时长${content}。`;
});


useUnsavedGuard(dirty);

watch(
  () => route.query.content_id,
  (value) => {
    if (typeof value === "string" && value !== "") selectedContentId.value = value;
  },
);

function startTimer(): void {
  if (timerRunning.value) return;
  if (startedAt.value === "") startedAt.value = new Date().toISOString();
  timerRunning.value = true;
  timerHandle = window.setInterval(() => {
    elapsedSeconds.value += 1;
  }, 1000);
}

function pauseTimer(): void {
  timerRunning.value = false;
  if (timerHandle !== null) {
    window.clearInterval(timerHandle);
    timerHandle = null;
  }
}

async function finish(): Promise<void> {
  if (saving.value) return;
  if (!project.value) return;
  if (elapsedSeconds.value === 0 && notes.value.trim() === "") {
    error.value = "请先开始计时或记录学习内容。";
    return;
  }

  pauseTimer();
  saving.value = true;
  error.value = "";
  const endedAt = new Date();
  // 最少按 1 分钟上报；起止时间同步按上报分钟数回推，避免“上报 1 分钟但区间 0 分钟”被后端拒绝
  const durationMinutes = Math.max(1, Math.round(elapsedSeconds.value / 60));
  const start = new Date(endedAt.getTime() - durationMinutes * 60 * 1000);

  try {
    const session = await createSession({
      title: selectedTask.value?.title ?? selectedContent.value?.title ?? `${project.value.name}学习`,
      activity_type: "mixed",
      started_at: start.toISOString(),
      ended_at: endedAt.toISOString(),
      duration_minutes: durationMinutes,
      primary_project_id: project.value.id,
      contents: selectedContentId.value
        ? [{content_id: selectedContentId.value, contribution_type: "primary", note: null}]
        : [],
      tasks: selectedTaskId.value
        ? [{task_id: selectedTaskId.value, contribution_minutes: Math.max(1, Math.round(elapsedSeconds.value / 60)), note: null}]
        : [],
      what_done: notes.value.trim() || null,
      summary: notes.value.trim() || null,
    });
    savedSessionId.value = session.id;
    showLrToast("学习记录已保存");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function addToReview(): Promise<void> {
  if (selectedProjectContentId.value === "" || reviewAdded.value) return;
  try {
    await createReviewItem({project_content_id: selectedProjectContentId.value, review_type: "spaced_repetition"});
    reviewAdded.value = true;
    showLrToast("已加入复习队列");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, projectContentData, contentData, taskData] = await Promise.all([
      fetchProject(projectId.value),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 100}),
      fetchContents({page: 1, page_size: 100}),
      fetchTasks(projectId.value, {page: 1, page_size: 100}),
    ]);
    project.value = projectData;
    projectContents.value = projectContentData.items;
    contents.value = contentData.items;
    tasks.value = taskData.items;
    const queryContent = typeof route.query.content_id === "string" ? route.query.content_id : "";
    selectedContentId.value = queryContent || projectContentData.items[0]?.content_id || "";
    const queryTask = typeof route.query.task_id === "string" ? route.query.task_id : "";
    selectedTaskId.value = queryTask || tasks.value.find((item) => item.status !== "completed")?.id || "";
    // 从任务卡片进入时优先带入任务关联的学习内容，避免“在学习任务 A，却记录内容 B”
    if (queryContent === "" && selectedTaskId.value !== "") {
      try {
        const taskContents = await fetchTaskContents(projectId.value, selectedTaskId.value);
        const linkedContentId = taskContents.items[0]?.content_id;
        if (linkedContentId) selectedContentId.value = linkedContentId;
      } catch {
        // 任务没有关联内容或读取失败时保留默认内容
      }
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
onBeforeUnmount(pauseTimer);
</script>

<template>
  <div class="lr-page focus-page">
    <header class="focus-header">
      <RouterLink class="focus-exit" :to="`/projects/${projectId}`">← 退出专注</RouterLink>
      <div class="focus-header__title">
        <span class="lr-caption">{{ project?.name ?? "学习执行" }}</span>
        <strong>{{ selectedTask?.title ?? selectedContent?.title ?? "专注学习" }}</strong>
      </div>
      <span :class="['focus-timer', {'focus-timer--running': timerRunning}]">{{ formattedElapsed }}</span>
    </header>

    <LrErrorState v-if="error" :message="error" @retry="load"/>

    <div v-if="loading" class="focus-loading">
      <LrCard padding="lg"><p class="lr-caption">正在准备学习项…</p></LrCard>
    </div>

    <LrEmptyState
      v-else-if="savedSessionId"
      title="这次学习已完成"
      :description="savedDescription"
    >
      <template #actions>
        <LrButton v-if="selectedProjectContentId && !reviewAdded" variant="primary" @click="addToReview">加入复习队列</LrButton>
        <LrButton variant="secondary" @click="router.push(`/projects/${projectId}`)">返回项目</LrButton>
      </template>
    </LrEmptyState>

    <template v-else>
      <div class="focus-grid">
        <LrCard padding="lg" class="focus-main">
          <LrPageHeader
            eyebrow="当前学习"
            :title="selectedContent?.title ?? '选择本次学习内容'"
            :description="selectedContent?.description ?? '可以从项目内容中选择本次学习的具体内容。'"
          />

          <div class="focus-fields">
            <LrSelect id="focus-content" v-model="selectedContentId" label="本次学习内容" :options="contentOptions" placeholder="选择内容"/>
            <LrSelect id="focus-task" v-model="selectedTaskId" label="关联任务（可选）" :options="taskOptions" placeholder="不关联任务"/>
          </div>

          <label class="focus-notes">
            <span class="lr-caption">学习笔记 / 完成情况</span>
            <textarea v-model="notes" rows="10" placeholder="记录本次学习做了什么、遇到什么问题、下一步是什么…"/>
          </label>
        </LrCard>

        <aside class="focus-side">
          <LrCard padding="lg">
            <span class="lr-caption">计时器</span>
            <strong class="focus-timer-large">{{ formattedElapsed }}</strong>
            <div class="focus-timer-actions">
              <LrButton v-if="!timerRunning" variant="primary" block @click="startTimer">开始计时</LrButton>
              <LrButton v-else variant="secondary" block @click="pauseTimer">暂停计时</LrButton>
              <LrButton variant="primary" block :loading="saving" @click="finish">完成学习</LrButton>
            </div>
            <p class="lr-caption">完成后生成学习记录；计划与学习记录保持独立。</p>
          </LrCard>

          <LrCard padding="lg">
            <span class="lr-caption">学习提示</span>
            <ul class="focus-hints">
              <li>只记录真实发生的学习，不把计划直接标成完成。</li>
              <li>完成后可选择加入复习队列。</li>
              <li>笔记会作为本次学习记录的一部分保存。</li>
            </ul>
          </LrCard>
        </aside>
      </div>
    </template>
  </div>
</template>

<style scoped>
.focus-page {
  max-width: 1060px;
}

.focus-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.focus-exit {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  text-decoration: none;
}

.focus-header__title {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 2px;
}

.focus-header__title strong {
  overflow: hidden;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.focus-timer {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-lg);
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.focus-timer--running {
  color: var(--lr-brand);
}

.focus-grid {
  display: grid;
  align-items: start;
  gap: 16px;
  grid-template-columns: minmax(0, 1.4fr) minmax(260px, 0.8fr);
}

.focus-fields {
  display: grid;
  gap: 12px;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  margin-top: 18px;
}

.focus-notes {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 16px;
}

.focus-notes textarea {
  width: 100%;
  padding: 11px 12px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-base);
  line-height: 1.7;
  resize: vertical;
}

.focus-notes textarea:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.focus-side {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.focus-timer-large {
  display: block;
  margin: 10px 0 14px;
  color: var(--lr-ink);
  font-size: var(--lr-text-3xl);
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.focus-timer-actions {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.focus-hints {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding-left: 16px;
  margin: 8px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
  line-height: 1.6;
}

.focus-loading {
  padding: 40px 0;
}

@media (max-width: 900px) {
  .focus-grid {
    grid-template-columns: 1fr;
  }

  .focus-fields {
    grid-template-columns: 1fr;
  }
}
</style>
