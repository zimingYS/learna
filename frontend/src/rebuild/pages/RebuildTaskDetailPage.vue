<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRoute} from "vue-router";
import {fetchTask, type TaskItem} from "../../api/planning";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {fetchTaskContents, type TaskContentItem} from "../../api/taskContents";
import {describeError} from "../../api/http";
import {PRIORITY_LABELS, TASK_STATUS_LABELS, dueLabel} from "../../views/planning/planning-rules";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import LrBadge from "../components/LrBadge.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import RebuildProjectTabs from "../components/RebuildProjectTabs.vue";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const taskId = computed(() => String(route.params.taskId ?? ""));
const project = ref<ProjectItem | null>(null);
const task = ref<TaskItem | null>(null);
const contents = ref<TaskContentItem[]>([]);
const loading = ref(true);
const error = ref("");

const due = computed(() => (task.value ? dueLabel(task.value.due_at) : null));
const statusTone = computed(() => {
  if (task.value?.status === "completed") return "success" as const;
  if (task.value?.status === "in_progress") return "info" as const;
  if (task.value?.status === "blocked") return "warning" as const;
  return "neutral" as const;
});

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, taskData, contentData] = await Promise.all([
      fetchProject(projectId.value),
      fetchTask(projectId.value, taskId.value),
      fetchTaskContents(projectId.value, taskId.value),
    ]);
    project.value = projectData;
    task.value = taskData;
    contents.value = contentData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <div v-if="loading" class="task-detail-loading">
      <LrSkeleton :height="22" width="260px"/>
      <LrSkeleton :height="160" width="100%"/>
    </div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else-if="task && project">
      <LrPageHeader
        :eyebrow="`${project.name} · 任务详情`"
        :title="task.title"
        :description="task.description || '暂无任务描述。'"
      >
        <template #actions>
          <RouterLink class="lr-link" :to="`/projects/${project.id}/tasks`">← 返回任务列表</RouterLink>
          <RouterLink class="lr-btn lr-btn--primary" :to="`/projects/${project.id}/execute?task_id=${task.id}`">
            去学习
          </RouterLink>
        </template>
      </LrPageHeader>

      <RebuildProjectTabs :project-id="project.id"/>

      <div class="lr-grid-2">
        <LrCard padding="lg">
          <h2>任务信息</h2>
          <dl class="task-meta">
            <div><dt>状态</dt><dd><LrBadge :tone="statusTone">{{ TASK_STATUS_LABELS[task.status] }}</LrBadge></dd></div>
            <div><dt>优先级</dt><dd>{{ PRIORITY_LABELS[task.priority] ?? `P${task.priority}` }}</dd></div>
            <div><dt>截止日期</dt><dd>{{ task.due_at ? due?.text ?? task.due_at.slice(0, 10) : "未设置" }}</dd></div>
            <div><dt>预计耗时</dt><dd>{{ task.estimated_minutes ? formatMinutes(task.estimated_minutes) : "未估时" }}</dd></div>
            <div><dt>创建时间</dt><dd>{{ task.created_at.slice(0, 10) }}</dd></div>
          </dl>
        </LrCard>

        <LrCard padding="lg">
          <div class="section-head"><h2>关联学习内容</h2><span class="lr-caption">{{ contents.length }} 项</span></div>
          <LrEmptyState v-if="contents.length === 0" title="未关联学习内容" description="可在任务编辑中关联项目内容。" compact/>
          <ul v-else class="content-list">
            <li v-for="item in contents" :key="item.project_content_id">
              <div>
                <strong>{{ item.title }}</strong>
                <p>{{ item.relation_type }} · {{ item.current_status }} · 目标 L{{ item.target_mastery_level ?? "—" }}</p>
              </div>
              <RouterLink class="lr-link" :to="`/projects/${project.id}/mastery/${item.project_content_id}`">查看掌握度 →</RouterLink>
            </li>
          </ul>
        </LrCard>
      </div>
    </template>
  </div>
</template>

<style scoped>
.task-detail-loading { display: flex; flex-direction: column; gap: 14px; }
.lr-card h2, .section-head h2 { margin: 0 0 12px; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
.task-meta { display: flex; flex-direction: column; gap: 10px; margin: 0; }
.task-meta div { display: flex; align-items: baseline; gap: 12px; }
.task-meta dt { width: 84px; flex-shrink: 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.task-meta dd { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-sm); }
.content-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 0; list-style: none; }
.content-list li { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; padding: 10px 0; border-bottom: 1px solid var(--lr-border-soft); }
.content-list li:last-child { border-bottom: 0; }
.content-list strong { display: block; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.content-list p { margin: 2px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
@media (max-width: 700px) { .content-list li { flex-direction: column; } }
</style>
