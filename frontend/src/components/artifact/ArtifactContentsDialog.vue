<script setup lang="ts">
import {ref, watch} from "vue";
import {fetchContents, type ContentItem} from "../../api/contents";
import {
  replaceArtifactContents,
  type ArtifactContentInput,
  type ArtifactDetail,
  type Contribution,
} from "../../api/artifact";
import {describeError} from "../../api/http";
import ModalDialog from "../ui/ModalDialog.vue";
import {CONTRIBUTION_LABELS} from "../../views/artifact/artifact-rules";

const props = defineProps<{
  open: boolean;
  artifact: ArtifactDetail | null;
}>();

const emit = defineEmits<{close: []; saved: []}>();

const contents = ref<ContentItem[]>([]);
const selected = ref<Record<string, Contribution>>({});
const loading = ref(false);
const error = ref("");

watch(
  () => props.open,
  async (open) => {
    if (!open) return;
    error.value = "";
    await loadContents();
    initSelection();
  },
);

async function loadContents(): Promise<void> {
  loading.value = true;
  try {
    const data = await fetchContents({
      page: 1,
      page_size: 100,
      content_type: "skill_point",
      status: "active",
    });
    contents.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

function initSelection(): void {
  const next: Record<string, Contribution> = {};
  for (const item of props.artifact?.contents ?? []) {
    next[item.content_id] = item.contribution;
  }
  selected.value = next;
}

function toggle(contentId: string): void {
  const next = {...selected.value};
  if (next[contentId] !== undefined) {
    delete next[contentId];
  } else {
    next[contentId] = "primary";
  }
  selected.value = next;
}

function setContribution(contentId: string, value: Contribution): void {
  if (selected.value[contentId] === undefined) return;
  selected.value = {...selected.value, [contentId]: value};
}

async function save(): Promise<void> {
  const artifact = props.artifact;
  if (artifact === null) return;

  error.value = "";
  loading.value = true;
  try {
    const items: ArtifactContentInput[] = Object.entries(selected.value).map(([contentId, contribution]) => ({
      content_id: contentId,
      contribution,
    }));
    await replaceArtifactContents(artifact.id, items);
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
    title="关联技能点"
    description="整体替换：勾选的技能点会覆盖当前关联；取消所有勾选等于清空。"
    @close="emit('close')"
  >
    <div class="contents-form">
      <p v-if="loading" class="muted">加载中…</p>
      <p v-else-if="contents.length === 0" class="muted">
        暂无技能点。请先到「学习内容」创建类型为 skill_point 的内容。
      </p>

      <ul v-else class="content-list">
        <li v-for="content in contents" :key="content.id" class="content-row">
          <label class="content-label">
            <input
              type="checkbox"
              :checked="selected[content.id] !== undefined"
              @change="toggle(content.id)"
            >
            <span>{{ content.title }}</span>
          </label>
          <select
            class="pf-input contribution-select"
            :value="selected[content.id] ?? 'primary'"
            :disabled="selected[content.id] === undefined"
            @change="setContribution(content.id, ($event.target as HTMLSelectElement).value as Contribution)"
          >
            <option v-for="(label, value) in CONTRIBUTION_LABELS" :key="value" :value="value">
              {{ label }}
            </option>
          </select>
        </li>
      </ul>

      <p v-if="error" class="pf-error" role="alert">{{ error }}</p>

      <div class="pf-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="emit('close')">取消</button>
        <button class="pf-btn pf-btn--primary" type="button" :disabled="loading" @click="save">
          {{ loading ? "保存中…" : "保存关联" }}
        </button>
      </div>
    </div>
  </ModalDialog>
</template>

<style scoped>
.contents-form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.muted {
  margin: 0;
  color: var(--ink-4);
  font-size: 12.5px;
  text-align: center;
}

.content-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 360px;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  list-style: none;
}

.content-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 9px 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.content-label {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  color: var(--ink-2);
  font-size: 13px;
  cursor: pointer;
}

.contribution-select {
  width: 130px;
  flex-shrink: 0;
}
</style>
