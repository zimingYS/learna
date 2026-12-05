<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {RouterLink} from "vue-router";
import {
  attachContent,
  fetchProjectContents,
  type ProjectContentItem,
} from "../../api/contents";
import {describeError} from "../../api/http";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {fetchTasks, type TaskItem} from "../../api/planning";
import {addTaskContent} from "../../api/taskContents";
import {
  MASTERY_LEVEL_LABELS,
  PROJECT_STATUS_LABELS,
} from "../../views/contents/contents-rules";
import LrButton from "../components/LrButton.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import {showLrToast} from "../components/lrToast";

const props = defineProps<{
  open: boolean;
  contentId: string | null;
  contentTitle: string;
}>();

const emit = defineEmits<{close: []}>();

const loading = ref(false);
const saving = ref(false);
const error = ref("");
const contexts = ref<ProjectContentItem[]>([]);
const projects = ref<ProjectItem[]>([]);
const selectedProjectId = ref("");
const tasks = ref<TaskItem[]>([]);
const tasksLoading = ref(false);
const selectedTaskId = ref("");

const projectNameById = computed(
  () => new Map(projects.value.map((project) => [project.id, project.name])),
);
const currentContext = computed(
  () => contexts.value.find((item) => item.project_id === selectedProjectId.value) ?? null,
);
const taskOptions = computed(() =>
  tasks.value.map((task) => ({value: task.id, label: task.title})),
);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [contextData, projectData] = await Promise.all([
      fetchProjectContents({content_id: props.contentId ?? undefined, page_size: 100}),
      fetchProjects({page: 1, page_size: 100}),
    ]);
    contexts.value = contextData.items;
    projects.value = projectData.items;
    if (!selectedProjectId.value && contexts.value.length > 0) {
      selectedProjectId.value = contexts.value[0]!.project_id;
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function loadTasks(): Promise<void> {
  if (!selectedProjectId.value) {
    tasks.value = [];
    return;
  }
  tasksLoading.value = true;
  try {
    const data = await fetchTasks(selectedProjectId.value, {page: 1, page_size: 100});
    tasks.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    tasksLoading.value = false;
  }
}

async function ensureProjectContent(): Promise<ProjectContentItem> {
  if (currentContext.value) return currentContext.value;
  if (!selectedProjectId.value || !props.contentId) {
    throw new Error("请选择项目和内容");
  }
  const created = await attachContent({
    project_id: selectedProjectId.value,
    content_id: props.contentId,
  });
  contexts.value = [...contexts.value, created];
  showLrToast("内容已加入项目");
  return created;
}

async function linkTask(): Promise<void> {
  if (!selectedProjectId.value || !selectedTaskId.value || saving.value) return;
  saving.value = true;
  error.value = "";
  try {
    const projectContent = await ensureProjectContent();
    await addTaskContent(selectedProjectId.value, selectedTaskId.value, {
      project_content_id: projectContent.id,
    });
    showLrToast("学习内容已关联到任务");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

watch(
  () => props.open,
  async (open) => {
    if (!open) return;
    selectedProjectId.value = "";
    selectedTaskId.value = "";
    tasks.value = [];
    await load();
    await loadTasks();
  },
);

watch(selectedProjectId, async () => {
  selectedTaskId.value = "";
  await loadTasks();
});
</script>

<template>
  <LrDialog
    :open="open"
    title="学习去向"
    :description="contentTitle ? `查看「${contentTitle}」在项目中的掌握与任务关联。` : ''"
    width="640px"
    :prevent-close="saving"
    @close="emit('close')"
  >
    <LrErrorState v-if="error" :message="error" @retry="load"/>
    <div v-else-if="loading" class="assets-loading">
      <LrSkeleton :height="30" width="100%"/>
      <LrSkeleton :height="30" width="100%"/>
    </div>
    <div v-else class="usage-stack">
      <section class="usage-section">
        <div class="section-head">
          <h3>已关联项目</h3>
          <span>{{ contexts.length }} 个</span>
        </div>
        <LrEmptyState
          v-if="contexts.length === 0"
          title="还没有加入项目"
          description="加入项目后才能设置目标掌握等级、记录学习与复习。"
          compact
        />
        <ul v-else class="usage-list">
          <li v-for="context in contexts" :key="context.id">
            <div>
              <strong>{{ projectNameById.get(context.project_id) ?? context.project_id }}</strong>
              <p class="usage-muted">
                {{ PROJECT_STATUS_LABELS[context.current_status] }} ·
                {{ context.target_mastery_level === null ? "未设目标" : MASTERY_LEVEL_LABELS[context.target_mastery_level] }}
              </p>
            </div>
            <div class="usage-actions">
              <RouterLink
                class="usage-link"
                :to="`/projects/${context.project_id}/mastery/${context.id}`"
                @click="emit('close')"
              >
                掌握评价
              </RouterLink>
              <RouterLink
                class="usage-link"
                :to="`/projects/${context.project_id}/tasks`"
                @click="emit('close')"
              >
                项目任务
              </RouterLink>
            </div>
          </li>
        </ul>
      </section>

      <section class="usage-section">
        <div class="section-head">
          <h3>关联到任务</h3>
          <span>复用项目内容，不复制资产</span>
        </div>
        <div class="usage-form">
          <LrSelect
            id="usage-project"
            :model-value="selectedProjectId"
            label="项目"
            placeholder="选择项目"
            :options="projects.map((project) => ({value: project.id, label: project.name}))"
            @update="selectedProjectId = $event"
          />
          <LrSelect
            id="usage-task"
            :model-value="selectedTaskId"
            label="任务"
            placeholder="选择任务"
            :options="taskOptions"
            :disabled="tasksLoading || !selectedProjectId"
            @update="selectedTaskId = $event"
          />
        </div>
        <p v-if="selectedProjectId && !currentContext" class="usage-muted">
          该内容尚未加入所选项目；关联任务时会自动加入项目。
        </p>
        <p v-if="!tasksLoading && selectedProjectId && tasks.length === 0" class="usage-muted">
          该项目还没有任务，请先到项目任务页创建任务。
        </p>
        <div class="usage-footer">
          <LrButton
            variant="primary"
            :loading="saving"
            :disabled="!selectedProjectId || !selectedTaskId || tasksLoading"
            @click="linkTask"
          >
            关联到任务
          </LrButton>
        </div>
      </section>
    </div>
    <template #footer>
      <LrButton variant="ghost" @click="emit('close')">关闭</LrButton>
    </template>
  </LrDialog>
</template>

<style scoped>
.usage-stack {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.usage-section {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.section-head h3 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.section-head span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.usage-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.usage-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 9px 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.usage-list li:last-child {
  border-bottom: 0;
}

.usage-list strong {
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 600;
}

.usage-muted {
  margin: 3px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.usage-actions {
  display: flex;
  flex-shrink: 0;
  gap: 8px;
}

.usage-link {
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-sm);
  text-decoration: none;
}

.usage-link:hover {
  text-decoration: underline;
}

.usage-form {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
}

.usage-footer {
  display: flex;
  justify-content: flex-end;
}

.assets-loading {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

@media (max-width: 600px) {
  .usage-form {
    grid-template-columns: 1fr;
  }

  .usage-list li {
    align-items: flex-start;
    flex-direction: column;
  }
}
</style>