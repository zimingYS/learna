<script setup lang="ts">
import {ref, watch} from "vue";
import {importLifeRecords, type LifeRecordType} from "../../api/life";
import {describeError} from "../../api/http";
import ModalDialog from "../ui/ModalDialog.vue";
import {
  LIFE_TYPE_LABELS,
  csvTemplate,
  importFormatOf,
} from "../../views/life/life-rules";

const props = defineProps<{
  open: boolean;
  recordType: LifeRecordType;
}>();

const emit = defineEmits<{close: []; imported: [count: number]}>();

const fileName = ref("");
const content = ref("");
const contentType = ref<"application/json" | "text/csv">("application/json");
const loading = ref(false);
const error = ref("");

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    error.value = "";
    fileName.value = "";
    content.value = "";
    contentType.value = "application/json";
  },
);

async function pickFile(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (file === undefined) return;

  const format = importFormatOf(file.name);
  if (format === null) {
    error.value = "仅支持 .json 或 .csv 文件";
    return;
  }

  error.value = "";
  fileName.value = file.name;
  contentType.value = format;
  content.value = await file.text();
}

async function submit(): Promise<void> {
  error.value = "";
  if (content.value.trim() === "") {
    error.value = "请选择文件或粘贴导入内容";
    return;
  }

  loading.value = true;
  try {
    const result = await importLifeRecords(props.recordType, contentType.value, content.value);
    emit("imported", result.imported);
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
    :title="`导入${LIFE_TYPE_LABELS[recordType]}记录`"
    description="支持 JSON 数组或简单 CSV；1–1000 行，任意一行非法则整体导入失败。"
    @close="emit('close')"
  >
    <form class="pf-form" @submit.prevent="submit">
      <p v-if="error" class="form-error" role="alert">{{ error }}</p>

      <label class="pf-group">
        <span class="pf-label">选择文件（.json / .csv）</span>
        <input class="pf-input" type="file" accept=".json,.csv,application/json,text/csv" @change="pickFile">
        <span v-if="fileName" class="file-name">{{ fileName }}</span>
      </label>

      <label class="pf-group">
        <span class="pf-label">或直接粘贴内容</span>
        <textarea
          v-model="content"
          class="pf-input"
          rows="8"
          placeholder="application/json 为对象数组；text/csv 首行必须是表头"
        />
      </label>

      <div class="template-box">
        <span>CSV 表头：</span>
        <code>{{ csvTemplate(recordType).trim() }}</code>
      </div>

      <div class="pf-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="emit('close')">取消</button>
        <button class="pf-btn pf-btn--primary" type="submit" :disabled="loading">
          {{ loading ? "导入中…" : "开始导入" }}
        </button>
      </div>
    </form>
  </ModalDialog>
</template>

<style scoped>
.form-error {
  margin: 0 0 12px;
  padding: 8px 10px;
  border: 1px solid var(--rose-line-soft);
  border-radius: var(--radius-sm);
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.file-name {
  color: var(--ink-3);
  font-size: 11.5px;
}

.template-box {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  padding: 10px 12px;
  border-radius: var(--radius-sm);
  background: var(--surface-muted);
  color: var(--ink-3);
  font-size: 11.5px;
}

.template-box code {
  color: var(--ink-2);
  font-size: 11.5px;
  word-break: break-all;
}
</style>
