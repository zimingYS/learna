<script setup lang="ts">
import {computed, ref, watch} from "vue";

import {
  attachContent,
  createContent,
  fetchContents,
  fetchProjectContents,
  type ContentItem,
  type ContentType,
  type ProjectContentItem,
} from "../../../api/contents";
import {
  addGoalContent,
  fetchGoalContents,
  removeGoalContent,
  type GoalContentItem,
} from "../../../api/planning";
import {
  addTaskContent,
  fetchTaskContents,
  removeTaskContent,
  type TaskContentItem,
} from "../../../api/taskContents";
import LrButton from "../LrButton.vue";
import LrDrawer from "../LrDrawer.vue";
import LrEmptyState from "../LrEmptyState.vue";
import LrInput from "../LrInput.vue";

const props = defineProps<{
  open: boolean;
  projectId: string;
  taskId?: string | null;
  goalId?: string | null;
}>();

const emit = defineEmits<{close: []}>();

const query = ref("");
const contents = ref<ContentItem[]>([]);
const projectContents = ref<ProjectContentItem[]>([]);
const taskContents = ref<TaskContentItem[]>([]);
const goalContents = ref<GoalContentItem[]>([]);
const selectedIds = ref<string[]>([]);
const loading = ref(false);
const saving = ref(false);
const error = ref("");
const showCreate = ref(false);
const newTitle = ref("");
const newType = ref<ContentType>("knowledge_point");

interface LinkedDisplay {
  key: string;
  title: string;
  type: "goal" | "task";
  contentId?: string;
  projectContentId?: string;
}

const linkedItems = computed<LinkedDisplay[]>(() =>
  props.goalId
    ? goalContents.value.map((item) => ({
        key: item.content_id,
        title: item.title,
        type: "goal" as const,
        contentId: item.content_id,
      }))
    : taskContents.value.map((item) => ({
        key: item.project_content_id,
        title: item.title,
        type: "task" as const,
        projectContentId: item.project_content_id,
      })),
);

const typeOptions = [
  {value: "knowledge_point" as ContentType, label: "知识点"},
  {value: "skill_point" as ContentType, label: "技能点"},
  {value: "language_item" as ContentType, label: "语言项"},
];

async function loadTaskContents(): Promise<void> {
  if (!props.taskId) {
    taskContents.value = [];
    return;
  }
  const data = await fetchTaskContents(props.projectId, props.taskId);
  taskContents.value = data.items;
}

async function loadGoalContents(): Promise<void> {
  if (!props.goalId) {
    goalContents.value = [];
    return;
  }
  const data = await fetchGoalContents(props.projectId, props.goalId);
  goalContents.value = data.items;
}

async function search(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchContents({q: query.value.trim() || undefined, page_size: 30});
    contents.value = data.items;
  } catch (cause: unknown) {
    error.value = cause instanceof Error ? cause.message : "搜索学习内容失败";
  } finally {
    loading.value = false;
  }
}

async function load(): Promise<void> {
  const [projects] = await Promise.all([
    fetchProjectContents({project_id: props.projectId, page_size: 100}),
    search(),
    props.goalId ? loadGoalContents() : loadTaskContents(),
  ]);
  projectContents.value = projects.items;
}

watch(
  () => props.open,
  (open) => {
    if (open) {
      query.value = "";
      selectedIds.value = [];
      showCreate.value = false;
      newTitle.value = "";
      void load();
    }
  },
);

function isLinked(contentId: string): boolean {
  if (props.goalId) {
    return goalContents.value.some((item) => item.content_id === contentId);
  }
  const projectContent = projectContents.value.find((item) => item.content_id === contentId);
  if (!projectContent) return false;
  return taskContents.value.some((item) => item.project_content_id === projectContent.id);
}

function toggle(content: ContentItem): void {
  if (!props.taskId && !props.goalId) return;
  if (isLinked(content.id)) return;
  if (selectedIds.value.includes(content.id)) {
    selectedIds.value = selectedIds.value.filter((id) => id !== content.id);
  } else {
    selectedIds.value.push(content.id);
  }
}

async function createNewContent(): Promise<void> {
  if (!newTitle.value.trim()) {
    error.value = "请输入学习内容名称";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    const created = await createContent({
      title: newTitle.value.trim(),
      content_type: newType.value,
    });
    showCreate.value = false;
    newTitle.value = "";
    await load();
    const item = contents.value.find((content) => content.id === created.item.id);
    if (item) selectedIds.value.push(item.id);
  } catch (cause: unknown) {
    error.value = cause instanceof Error ? cause.message : "创建学习内容失败";
  } finally {
    saving.value = false;
  }
}

async function removeLinked(item: LinkedDisplay): Promise<void> {
  try {
    if (item.type === "goal" && props.goalId && item.contentId) {
      await removeGoalContent(props.projectId, props.goalId, item.contentId);
      await loadGoalContents();
      return;
    }
    if (item.projectContentId && props.taskId) {
      await removeTaskContent(props.projectId, props.taskId, item.projectContentId);
      await loadTaskContents();
    }
  } catch (cause: unknown) {
    error.value = cause instanceof Error ? cause.message : "解除关联失败";
  }
}

async function confirm(): Promise<void> {
  saving.value = true;
  error.value = "";
  try {
    if (props.goalId) {
      for (const contentId of selectedIds.value) {
        await addGoalContent(props.projectId, props.goalId, contentId);
      }
      await loadGoalContents();
      emit("close");
      return;
    }
    if (!props.taskId) {
      error.value = "请先创建任务再关联学习内容";
      return;
    }
    for (const contentId of selectedIds.value) {
      let projectContent = projectContents.value.find((item) => item.content_id === contentId);
      if (!projectContent) {
        projectContent = await attachContent({project_id: props.projectId, content_id: contentId});
        projectContents.value.push(projectContent);
      }
      if (!taskContents.value.some((item) => item.project_content_id === projectContent!.id)) {
        await addTaskContent(props.projectId, props.taskId, {
          project_content_id: projectContent.id,
        });
      }
    }
    await loadTaskContents();
    emit("close");
  } catch (cause: unknown) {
    error.value = cause instanceof Error ? cause.message : "关联学习内容失败";
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <LrDrawer
    :open="open"
    title="关联学习内容"
    description="复用已有知识点、课程或资料；解除关联不会删除全局学习内容。"
    @close="emit('close')"
  >
    <div class="content-link">
      <div class="search-row">
        <input
          v-model="query"
          type="search"
          placeholder="搜索已有知识点、课程或资料"
          aria-label="搜索学习内容"
          @input="search"
        >
      </div>

      <p v-if="error" class="link-error" role="alert">{{ error }}</p>
      <p v-if="loading" class="lr-caption">正在搜索…</p>

      <section v-if="linkedItems.length > 0" class="linked-section">
        <h3>{{ goalId ? "已关联到当前目标" : "已关联到当前任务" }}</h3>
        <ul>
          <li v-for="item in linkedItems" :key="item.key">
            <span>{{ item.title }}</span>
            <LrButton size="sm" variant="ghost" @click="removeLinked(item)">解除关联</LrButton>
          </li>
        </ul>
      </section>

      <section class="content-results">
        <h3>已有学习内容</h3>
        <LrEmptyState v-if="!loading && contents.length === 0" title="没有找到合适的内容" description="可以直接创建新的学习内容。" compact/>
        <ul v-else>
          <li v-for="content in contents" :key="content.id" :class="{selected: selectedIds.includes(content.id), linked: isLinked(content.id)}">
            <label>
              <input
                type="checkbox"
                :checked="selectedIds.includes(content.id) || isLinked(content.id)"
                :disabled="isLinked(content.id)"
                @change="toggle(content)"
              >
              <span>
                <strong>{{ content.title }}</strong>
                <small>{{ typeOptions.find((item) => item.value === content.content_type)?.label ?? content.content_type }}<template v-if="isLinked(content.id)"> · 已关联</template></small>
              </span>
            </label>
          </li>
        </ul>
      </section>

      <section class="create-section">
        <LrButton size="sm" variant="secondary" @click="showCreate = !showCreate">
          {{ showCreate ? "收起新建" : "创建新的学习内容" }}
        </LrButton>
        <div v-if="showCreate" class="create-form">
          <LrInput id="new-content-title" v-model="newTitle" label="内容名称" placeholder="例如：函数与极限"/>
          <label class="lr-field">
            <span class="lr-field__label">内容类型</span>
            <select v-model="newType" class="create-select">
              <option v-for="option in typeOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
            </select>
          </label>
          <LrButton size="sm" variant="primary" :loading="saving" @click="createNewContent">创建并选择</LrButton>
        </div>
      </section>
    </div>
    <template #footer>
      <div class="drawer-actions">
        <LrButton variant="ghost" @click="emit('close')">取消</LrButton>
        <LrButton variant="primary" :loading="saving" @click="confirm">确认关联</LrButton>
      </div>
    </template>
  </LrDrawer>
</template>

<style scoped>
.content-link {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.search-row input,
.create-select {
  width: 100%;
  min-height: 38px;
  padding: 0 11px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-sm);
}

.linked-section,
.content-results,
.create-section {
  padding-top: 8px;
  border-top: 1px solid var(--lr-border-soft);
}

h3 {
  margin: 0 0 8px;
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

ul {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 0;
  margin: 0;
  list-style: none;
}

li {
  padding: 8px 10px;
  border-radius: var(--lr-radius-sm);
}

li.selected {
  background: var(--lr-brand-soft);
}

li.linked {
  background: var(--lr-surface-muted);
}

li label {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  cursor: pointer;
}

li strong {
  display: block;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
}

li small {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.linked-section li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.create-form {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 10px;
}

.link-error {
  margin: 0;
  color: var(--lr-danger);
  font-size: var(--lr-text-xs);
}

.drawer-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>