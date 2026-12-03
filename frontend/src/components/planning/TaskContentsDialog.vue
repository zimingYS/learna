<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {
  fetchContents,
  fetchProjectContents,
  type ProjectContentItem,
} from "../../api/contents";
import {ApiError, describeError} from "../../api/http";
import type {TaskItem} from "../../api/planning";
import {
  addTaskContent,
  fetchTaskContents,
  removeTaskContent,
  type TaskContentItem,
  type TaskContentRelationType,
} from "../../api/taskContents";
import ModalDialog from "../ui/ModalDialog.vue";
import StatusPill from "../ui/StatusPill.vue";
import {
  MASTERY_LEVEL_LABELS,
  PROJECT_STATUS_LABELS,
  projectStatusTone,
} from "../../views/contents/contents-rules";

const props = defineProps<{ open: boolean; projectId: string; task: TaskItem | null }>();

const emit = defineEmits<{ close: [] }>();

const RELATION_LABELS: Record<TaskContentRelationType, string> = {
  required: "必需覆盖",
  supporting: "辅助理解",
  practice: "练习为主",
};

const RELATION_OPTIONS: {value: TaskContentRelationType; label: string}[] = [
  {value: "required", label: RELATION_LABELS.required},
  {value: "supporting", label: RELATION_LABELS.supporting},
  {value: "practice", label: RELATION_LABELS.practice},
];

const contents = ref<TaskContentItem[]>([]);
const projectContents = ref<ProjectContentItem[]>([]);
const contentTitles = ref<Map<string, string>>(new Map());
const loading = ref(false);
const error = ref("");
const picked = ref("");
const relationType = ref<TaskContentRelationType>("required");
const sequenceNo = ref("1");
const submitting = ref(false);
const removingId = ref("");

const linkedIds = computed(() => new Set(contents.value.map((item) => item.project_content_id)));

const selectable = computed(() =>
  projectContents.value.filter((item) => !linkedIds.value.has(item.id)),
);

function titleOf(item: ProjectContentItem): string {
  return contentTitles.value.get(item.content_id) ?? "（内容标题不可见）";
}

function masteryText(level: number | null): string {
  if (level === null) {
    return "未设置目标";
  }

  return MASTERY_LEVEL_LABELS[level] ?? `L${level}`;
}

function errorTextFor(cause: unknown): string {
  // 重复关联在后端是 409，前端先排除已关联项，仍保留并发下的清楚提示
  if (cause instanceof ApiError && cause.status === 409) {
    return "该项目内容已经关联到此任务，无需重复添加。";
  }

  return describeError(cause);
}

async function load(): Promise<void> {
  if (!props.projectId || !props.task) {
    return;
  }

  loading.value = true;
  error.value = "";

  try {
    const [linked, all, catalogue] = await Promise.all([
      fetchTaskContents(props.projectId, props.task.id),
      fetchProjectContents({project_id: props.projectId, page: 1, page_size: 100}),
      fetchContents({page: 1, page_size: 100}),
    ]);

    contents.value = linked.items;
    projectContents.value = all.items;

    const titles = new Map<string, string>();
    for (const item of catalogue.items) {
      titles.set(item.id, item.title);
    }
    contentTitles.value = titles;
  } catch (cause: unknown) {
    error.value = errorTextFor(cause);
  } finally {
    loading.value = false;
  }
}

watch(
  () => [props.open, props.task?.id] as const,
  ([open]) => {
    if (!open) {
      return;
    }

    picked.value = "";
    relationType.value = "required";
    sequenceNo.value = "1";
    error.value = "";
    void load();
  },
);

async function add(): Promise<void> {
  if (!props.task || !picked.value || submitting.value) {
    return;
  }

  const seq = Number(sequenceNo.value);

  if (!Number.isInteger(seq) || seq < 1 || seq > 100) {
    error.value = "显示顺序需为 1–100 的整数。";
    return;
  }

  submitting.value = true;
  error.value = "";

  try {
    await addTaskContent(props.projectId, props.task.id, {
      project_content_id: picked.value,
      relation_type: relationType.value,
      sequence_no: seq,
    });
    picked.value = "";
    await load();
  } catch (cause: unknown) {
    error.value = errorTextFor(cause);
  } finally {
    submitting.value = false;
  }
}

async function remove(item: TaskContentItem): Promise<void> {
  if (!props.task || removingId.value) {
    return;
  }

  removingId.value = item.project_content_id;
  error.value = "";

  try {
    await removeTaskContent(props.projectId, props.task.id, item.project_content_id);
    await load();
  } catch (cause: unknown) {
    error.value = errorTextFor(cause);
  } finally {
    removingId.value = "";
  }
}
</script>

<template>
  <ModalDialog
    description="关联只表达任务要覆盖哪些项目内容，不会自动改变内容状态或掌握度。"
    :open="open"
    :title="`关联内容 · ${task?.title ?? ''}`"
    @close="emit('close')"
  >
    <div class="pf-form">
      <p v-if="loading" class="pf-hint">正在读取关联内容…</p>

      <template v-else>
        <section class="content-section">
          <h3 class="section-heading">
            已关联内容
            <span class="count">{{ contents.length }}</span>
          </h3>

          <p v-if="contents.length === 0" class="pf-hint">该任务还没有关联任何项目内容。</p>

          <ul v-else class="content-list">
            <li
              v-for="item in contents"
              :key="item.project_content_id"
              class="content-row"
            >
              <div class="content-main">
                <span class="content-title">{{ item.title }}</span>

                <div class="content-meta">
                  <StatusPill
                    :label="PROJECT_STATUS_LABELS[item.current_status]"
                    :tone="projectStatusTone(item.current_status)"
                  />
                  <span class="meta-text">目标 {{ masteryText(item.target_mastery_level) }}</span>
                  <span class="meta-text">{{ RELATION_LABELS[item.relation_type] }}</span>
                  <span class="meta-text">顺序 {{ item.sequence_no }}</span>
                </div>
              </div>

              <button
                :disabled="removingId === item.project_content_id"
                class="remove-btn"
                type="button"
                @click="remove(item)"
              >
                {{ removingId === item.project_content_id ? "解除中…" : "解除关联" }}
              </button>
            </li>
          </ul>
        </section>

        <section class="content-section">
          <h3 class="section-heading">关联项目内容</h3>

          <div class="add-grid">
            <select v-model="picked" aria-label="选择项目内容" class="pf-input">
              <option value="">选择本项目内容…</option>
              <option v-for="item in selectable" :key="item.id" :value="item.id">
                {{ titleOf(item) }} · {{ PROJECT_STATUS_LABELS[item.current_status] }}
              </option>
            </select>

            <select v-model="relationType" aria-label="关系类型" class="pf-input">
              <option
                v-for="option in RELATION_OPTIONS"
                :key="option.value"
                :value="option.value"
              >
                {{ option.label }}
              </option>
            </select>

            <input
              v-model="sequenceNo"
              aria-label="显示顺序"
              class="pf-input order-input"
              max="100"
              min="1"
              type="number"
            />

            <button
              :disabled="!picked || submitting"
              class="pf-btn pf-btn--primary"
              type="button"
              @click="add()"
            >
              {{ submitting ? "关联中…" : "关联" }}
            </button>
          </div>

          <p v-if="selectable.length === 0" class="pf-hint">
            本项目内容都已关联到此任务，或当前项目还没有学习内容。
          </p>
        </section>
      </template>

      <p v-if="error" class="pf-error">{{ error }}</p>

      <div class="pf-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="emit('close')">关闭</button>
      </div>
    </div>
  </ModalDialog>
</template>

<style scoped>
.content-section {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.section-heading {
  margin: 0;

  color: var(--ink-2);
  font-size: 13px;
  font-weight: 600;
}

.count {
  margin-left: 5px;
  color: var(--ink-4);
  font-weight: 400;
}

.content-list {
  display: flex;
  flex-direction: column;
  gap: 6px;

  padding: 0;
  margin: 0;

  list-style: none;
}

.content-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;

  padding: 9px 12px;

  border: 1px solid var(--line);
  border-radius: 8px;

  background: var(--surface-muted);
}

.content-main {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 6px;
}

.content-title {
  overflow: hidden;

  color: var(--ink-2);
  font-size: 13px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.content-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.meta-text {
  color: var(--ink-4);
  font-size: 11.5px;
}

.remove-btn {
  flex-shrink: 0;

  padding: 4px 9px;

  border: 1px solid var(--rose-line);
  border-radius: 6px;

  background: var(--rose-soft);
  color: var(--rose-ink);

  font-size: 12px;
  cursor: pointer;

  transition: background-color 0.18s ease;
}

.remove-btn:hover:not(:disabled) {
  background: #fdeaea;
}

.remove-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.add-grid {
  display: grid;
  gap: 8px;
  grid-template-columns: minmax(0, 1fr) auto 72px auto;
}

.add-grid .pf-input {
  min-width: 0;
  height: 38px;
}

.order-input {
  padding: 0 8px;
}

.add-grid .pf-btn {
  min-height: 38px;
  padding: 0 16px;
}

@media (max-width: 600px) {
  .add-grid {
    grid-template-columns: 1fr;
  }

  .content-row {
    align-items: flex-start;
    flex-direction: column;
  }
}
</style>
