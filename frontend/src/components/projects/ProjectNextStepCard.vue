<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink} from "vue-router";
import {describeError} from "../../api/http";
import {
  fetchRoadmaps,
  fetchStages,
  fetchTasks,
  type RoadmapItem,
  type StageItem,
  type TaskItem,
} from "../../api/planning";
import {fetchTaskContents, type TaskContentItem} from "../../api/taskContents";
import {
  PRIORITY_LABELS,
  TASK_STATUS_LABELS,
} from "../../views/planning/planning-rules";
import {formatDateTime} from "../../views/projects/project-rules";
import {sessionStartPath} from "../../views/sessions/session-start";

const props = defineProps<{projectId: string}>();

const loading = ref(true);
const error = ref("");
const nextTask = ref<TaskItem | null>(null);
const currentStage = ref<StageItem | null>(null);
const contents = ref<TaskContentItem[]>([]);

function pickTask(items: TaskItem[]): TaskItem | null {
  const sorted = [...items].sort(
    (left, right) =>
      left.priority - right.priority ||
      (left.due_at ?? "").localeCompare(right.due_at ?? "") ||
      left.created_at.localeCompare(right.created_at),
  );
  return sorted[0] ?? null;
}

function activeRoadmap(items: RoadmapItem[]): RoadmapItem | null {
  return items.find((item) => item.status === "active") ?? items[0] ?? null;
}

function activeStage(items: StageItem[], task: TaskItem | null): StageItem | null {
  if (task?.stage_id) {
    const matched = items.find((item) => item.id === task.stage_id);
    if (matched) return matched;
  }
  return items.find((item) => item.status === "active") ?? items.find((item) => item.status === "pending") ?? null;
}

onMounted(async () => {
  try {
    const [inProgress, todo, roadmaps] = await Promise.all([
      fetchTasks(props.projectId, {page: 1, page_size: 100, status: "in_progress"}),
      fetchTasks(props.projectId, {page: 1, page_size: 100, status: "todo"}),
      fetchRoadmaps(props.projectId, 1, 50),
    ]);

    nextTask.value = pickTask(inProgress.items) ?? pickTask(todo.items);

    const roadmap = activeRoadmap(roadmaps.items);
    if (roadmap) {
      const stages = await fetchStages(props.projectId, roadmap.id);
      currentStage.value = activeStage(stages.items, nextTask.value);
    }

    if (nextTask.value) {
      const linked = await fetchTaskContents(props.projectId, nextTask.value.id);
      contents.value = linked.items;
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
});

const startTo = computed(() => {
  const task = nextTask.value;
  if (!task) return `/projects/${props.projectId}/planning`;

  return sessionStartPath({
    projectId: props.projectId,
    taskId: task.id,
    contentId: contents.value[0]?.content_id,
    activityType: "mixed",
    title: task.title,
    plannedMinutes: task.estimated_minutes ?? undefined,
  });
});
</script>

<template>
  <section class="next-step" aria-labelledby="next-step-title">
    <header class="next-head">
      <div>
        <p class="eyebrow">下一步</p>
        <h2 id="next-step-title">
          {{ nextTask ? nextTask.title : "还没有可执行的下一步" }}
        </h2>
        <p v-if="currentStage" class="stage-line">
          当前阶段：{{ currentStage.name }}
          <span aria-hidden="true">·</span>
          {{ currentStage.status === "active" ? "进行中" : "待开始" }}
        </p>
        <p v-else class="stage-line">还没有当前阶段，可在规划推进中建立路线。</p>
      </div>

      <span v-if="nextTask" class="task-status">{{ TASK_STATUS_LABELS[nextTask.status] }}</span>
    </header>

    <p v-if="error" class="state state--error" role="alert">{{ error }}</p>
    <p v-else-if="loading" class="state">正在整理下一步…</p>

    <template v-else-if="nextTask">
      <dl class="task-meta">
        <div>
          <dt>优先级</dt>
          <dd>{{ PRIORITY_LABELS[nextTask.priority] ?? `P${nextTask.priority}` }}</dd>
        </div>
        <div>
          <dt>预计时长</dt>
          <dd>{{ nextTask.estimated_minutes ? `${nextTask.estimated_minutes} 分钟` : "未填写" }}</dd>
        </div>
        <div>
          <dt>截止</dt>
          <dd>{{ nextTask.due_at ? formatDateTime(nextTask.due_at) : "无截止" }}</dd>
        </div>
      </dl>

      <div v-if="contents.length > 0" class="content-block">
        <span class="content-label">关联内容</span>
        <ul class="content-list">
          <li v-for="item in contents.slice(0, 4)" :key="item.project_content_id">
            {{ item.title }}
          </li>
        </ul>
        <span v-if="contents.length > 4" class="content-more">等 {{ contents.length }} 项</span>
      </div>
      <p v-else class="content-empty">这个任务还没有关联内容，开始学习时仍可手动补关联。</p>

      <div class="actions">
        <RouterLink class="pf-btn pf-btn--primary" :to="startTo">开始学习</RouterLink>
        <RouterLink class="pf-btn pf-btn--ghost" :to="`/projects/${projectId}/planning`">
          查看规划
        </RouterLink>
      </div>
    </template>

    <template v-else>
      <p class="state">
        还没有待办任务。先到「规划推进」添加任务，或到「学习内容」补充知识点。
      </p>
      <div class="actions">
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
.next-step {
  padding: 20px 22px;
  margin-bottom: 18px;

  border: 1px solid var(--brand-line);
  border-radius: var(--radius-lg);

  background: linear-gradient(135deg, #f5f9ff 0%, #ffffff 62%);
  box-shadow: var(--shadow-sm);
}

.next-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.eyebrow {
  margin: 0 0 5px;
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 700;
  letter-spacing: 0.4px;
}

.next-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 20px;
  font-weight: 700;
  line-height: 1.4;
  overflow-wrap: anywhere;
}

.stage-line {
  margin: 6px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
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

.state {
  margin: 14px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.state--error {
  color: var(--rose-ink);
}

.task-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 10px 26px;
  margin: 14px 0 0;
}

.task-meta div {
  display: flex;
  align-items: baseline;
  gap: 7px;
}

.task-meta dt {
  color: var(--ink-4);
  font-size: 11.5px;
}

.task-meta dd {
  margin: 0;
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 600;
}

.content-block {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-top: 12px;
}

.content-label {
  color: var(--ink-4);
  font-size: 11.5px;
}

.content-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.content-list li {
  padding: 3px 9px;
  border-radius: var(--radius-pill);
  background: var(--surface-sunken);
  color: var(--ink-2);
  font-size: 11.5px;
}

.content-more,
.content-empty {
  margin: 0;
  color: var(--ink-4);
  font-size: 11.5px;
}

.content-empty {
  margin-top: 12px;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 9px;
  margin-top: 16px;
}

.actions .pf-btn {
  text-decoration: none;
}

@media (max-width: 760px) {
  .next-step {
    padding: 18px 16px;
  }

  .next-head {
    flex-direction: column;
    gap: 8px;
  }
}
</style>
