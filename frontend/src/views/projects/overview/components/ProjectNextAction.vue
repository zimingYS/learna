<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {RouterLink} from "vue-router";
import {updateTask, type TaskItem} from "../../../../api/planning";
import {describeError} from "../../../../api/http";
import type {TaskContentItem} from "../../../../api/taskContents";
import {PRIORITY_LABELS, TASK_STATUS_LABELS} from "../../../planning/planning-rules";
import {formatDateTime} from "../../project-rules";
import {sessionStartPath} from "../../../sessions/session-start";

const props = defineProps<{
  projectId: string;
  task: TaskItem | null;
  contents: TaskContentItem[];
  loading: boolean;
}>();

const emit = defineEmits<{ focused: [] }>();

const selectedContentIds = ref<string[]>([]);
const focusing = ref(false);
const focusError = ref("");

watch(
  () => props.contents,
  (contents) => {
    const available = contents.map((item) => item.content_id);
    selectedContentIds.value = selectedContentIds.value.filter((id) => available.includes(id));
    if (selectedContentIds.value.length === 0 && contents[0]) {
      selectedContentIds.value = [contents[0].content_id];
    }
  },
  {immediate: true},
);

const startTo = computed(() => {
  const task = props.task;
  if (!task) return `/projects/${props.projectId}/planning`;

  return sessionStartPath({
    projectId: props.projectId,
    taskId: task.id,
    contentIds: selectedContentIds.value,
    activityType: "mixed",
    title: task.title,
    plannedMinutes: task.estimated_minutes ?? undefined,
  });
});

async function focusTask(): Promise<void> {
  const task = props.task;
  if (!task || task.priority >= 5 || focusing.value) return;

  focusing.value = true;
  focusError.value = "";

  try {
    await updateTask(props.projectId, task.id, {priority: 5});
    emit("focused");
  } catch (cause: unknown) {
    focusError.value = describeError(cause);
  } finally {
    focusing.value = false;
  }
}
</script>

<template>
  <section class="action-card" aria-labelledby="next-action-title">
    <div class="action-head">
      <div>
        <p class="eyebrow">下一步行动</p>
        <h2 id="next-action-title">
          {{ task ? task.title : "还没有可执行的下一步" }}
        </h2>
      </div>
      <span v-if="task" class="task-status">{{ TASK_STATUS_LABELS[task.status] }}</span>
    </div>

    <p v-if="loading" class="state">正在整理下一步…</p>

    <template v-else-if="task">
      <dl class="action-meta">
        <div>
          <dt>优先级</dt>
          <dd>{{ PRIORITY_LABELS[task.priority] ?? `P${task.priority}` }}</dd>
        </div>
        <div>
          <dt>预计时长</dt>
          <dd>{{ task.estimated_minutes ? `${task.estimated_minutes} 分钟` : "未填写" }}</dd>
        </div>
        <div>
          <dt>截止</dt>
          <dd>{{ task.due_at ? formatDateTime(task.due_at) : "无截止" }}</dd>
        </div>
      </dl>

      <div v-if="contents.length > 1" class="content-picker">
        <span class="content-picker-label">
          本次涉及内容
          <small>可多选，已选 {{ selectedContentIds.length }} 项</small>
        </span>
        <div class="content-checklist">
          <label v-for="item in contents" :key="item.project_content_id" class="content-check">
            <input v-model="selectedContentIds" type="checkbox" :value="item.content_id">
            <span>{{ item.title }}</span>
          </label>
        </div>
      </div>
      <div v-else-if="contents.length === 1" class="content-single">
        关联内容：{{ contents[0].title }}
      </div>
      <p v-else class="content-empty">这个任务还没有关联内容，开始学习时仍可手动补关联。</p>

      <div class="action-actions">
        <RouterLink class="pf-btn pf-btn--primary" :to="startTo">开始学习</RouterLink>
        <button
          v-if="task.priority < 5"
          class="pf-btn pf-btn--ghost"
          type="button"
          :disabled="focusing"
          @click="focusTask"
        >
          {{ focusing ? "设置中…" : "设为当前重点" }}
        </button>
        <RouterLink class="pf-btn pf-btn--ghost" :to="`/projects/${projectId}/planning`">
          查看规划
        </RouterLink>
      </div>

      <p v-if="focusError" class="focus-error" role="alert">{{ focusError }}</p>
      <p v-else-if="task.priority >= 5" class="focus-note">该任务已是当前重点（P5）。</p>
    </template>

    <template v-else>
      <p class="state">
        还没有待办任务。先到「规划」添加任务，或到「学习内容」补充知识点。
      </p>
      <div class="action-actions">
        <RouterLink class="pf-btn pf-btn--primary" :to="`/projects/${projectId}/planning`">
          去规划
        </RouterLink>
        <RouterLink class="pf-btn pf-btn--ghost" :to="`/projects/${projectId}/contents`">
          去添加内容
        </RouterLink>
      </div>
    </template>
  </section>
</template>

<style scoped>
.action-card {
  padding: 22px 24px;

  border: 1px solid var(--brand-line);
  border-radius: var(--radius-lg);

  background: linear-gradient(135deg, #f5f9ff 0%, #ffffff 62%);
  box-shadow: var(--shadow-sm);
}

.action-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.eyebrow {
  margin: 0 0 6px;
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 700;
  letter-spacing: 0.4px;
}

.action-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 21px;
  font-weight: 700;
  line-height: 1.4;
  overflow-wrap: anywhere;
}

.task-status {
  flex-shrink: 0;
  padding: 3px 10px;
  border-radius: var(--radius-pill);
  background: var(--brand-soft);
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 650;
}

.action-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 10px 26px;
  margin: 14px 0 0;
}

.action-meta div {
  display: flex;
  align-items: baseline;
  gap: 7px;
}

.action-meta dt {
  color: var(--ink-4);
  font-size: 11.5px;
}

.action-meta dd {
  margin: 0;
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 600;
}

.content-picker {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-top: 13px;
}

.content-picker-label {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 8px;

  color: var(--ink-4);
  font-size: 11.5px;
}

.content-picker-label small {
  color: var(--ink-4);
  font-size: 10.5px;
}

.content-checklist {
  display: flex;
  flex-wrap: wrap;
  gap: 7px 14px;
}

.content-check {
  display: inline-flex;
  align-items: center;
  gap: 6px;

  color: var(--ink-2);
  font-size: 12px;
  cursor: pointer;
}

.content-check input {
  accent-color: var(--brand);
}

.content-single,
.content-empty {
  margin: 13px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.content-empty {
  color: var(--ink-4);
}

.action-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 9px;
  margin-top: 16px;
}

.action-actions .pf-btn {
  text-decoration: none;
}

.state {
  margin: 14px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.focus-note {
  margin: 10px 0 0;
  color: var(--green-ink);
  font-size: 12px;
}

.focus-error {
  margin: 10px 0 0;
  color: var(--rose-ink);
  font-size: 12px;
}
</style>
