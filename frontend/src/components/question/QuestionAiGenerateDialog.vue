<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {fetchContents, type ContentItem} from "../../api/contents";
import {
  generateAiQuestions,
  type QuestionGenerationData,
} from "../../api/ai";
import {describeError} from "../../api/http";
import type {QuestionType} from "../../api/question";
import ModalDialog from "../ui/ModalDialog.vue";
import {AI_QUESTION_TYPES} from "../../views/question/question-rules";

const props = defineProps<{open: boolean}>();
const emit = defineEmits<{close: []; saved: [data: QuestionGenerationData]}>();

const type = ref<QuestionType>("single_choice");
const count = ref(3);
const difficulty = ref<number | null>(null);
const contentId = ref("");
const topic = ref("");
const referenceText = ref("");
const contents = ref<ContentItem[]>([]);
const submitting = ref(false);
const error = ref("");

const canSubmit = computed(
  () =>
    Boolean(topic.value.trim()) ||
    Boolean(referenceText.value.trim()) ||
    contentId.value !== "",
);

watch(
  () => props.open,
  async (open) => {
    if (!open) {
      return;
    }
    error.value = "";
    topic.value = "";
    referenceText.value = "";
    contentId.value = "";
    await loadContents();
  },
);

async function loadContents(): Promise<void> {
  try {
    const data = await fetchContents({page: 1, page_size: 100, status: "active"});
    contents.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function submit(): Promise<void> {
  if (submitting.value || !canSubmit.value) {
    return;
  }

  submitting.value = true;
  error.value = "";

  try {
    const data = await generateAiQuestions({
      question_type: type.value,
      count: count.value,
      difficulty: difficulty.value,
      content_id: contentId.value || null,
      topic: topic.value.trim() || null,
      reference_text: referenceText.value.trim() || null,
    });
    emit("saved", data);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    submitting.value = false;
  }
}
</script>

<template>
  <ModalDialog
    :open="open"
    title="AI 生成题目"
    description="按题型与上下文生成候选题目。候选题以「待审核」状态入库，必须逐题确认后才会进入正式题库与掌握统计。"
    @close="emit('close')"
  >
    <form class="ai-question-form" @submit.prevent="submit">
      <div class="form-row">
        <label class="field">
          <span>题型</span>
          <select v-model="type" class="input">
            <option v-for="item in AI_QUESTION_TYPES" :key="item.value" :value="item.value">
              {{ item.label }}
            </option>
          </select>
        </label>
        <label class="field">
          <span>生成数量（1–10）</span>
          <input v-model.number="count" class="input" max="10" min="1" required type="number">
        </label>
        <label class="field">
          <span>难度（可选）</span>
          <select v-model="difficulty" class="input">
            <option :value="null">不指定</option>
            <option v-for="level in 5" :key="level" :value="level">{{ level }}</option>
          </select>
        </label>
      </div>

      <label class="field">
        <span>关联知识点（可选）</span>
        <select v-model="contentId" class="input">
          <option value="">不关联</option>
          <option v-for="content in contents" :key="content.id" :value="content.id">
            {{ content.title }}
          </option>
        </select>
      </label>

      <label class="field">
        <span>主题（可选）</span>
        <input v-model="topic" class="input" maxlength="500" placeholder="例如：Rust 所有权与借用" type="text">
      </label>

      <label class="field">
        <span>材料摘录（可选）</span>
        <textarea
          v-model="referenceText"
          class="input textarea"
          maxlength="8000"
          placeholder="粘贴笔记、教材段落或错题描述，AI 会据此出题"
          rows="4"
        />
      </label>

      <p class="hint">主题、材料摘录、关联知识点至少填写一项，作为生成上下文。</p>
      <p v-if="error" class="error" role="alert">{{ error }}</p>

      <footer class="form-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="emit('close')">取消</button>
        <button class="pf-btn pf-btn--primary" :disabled="submitting || !canSubmit" type="submit">
          {{ submitting ? "生成中…" : "生成候选题目" }}
        </button>
      </footer>
    </form>
  </ModalDialog>
</template>

<style scoped>
.ai-question-form {
  display: grid;
  gap: 12px;
}

.form-row {
  display: grid;
  gap: 10px;
  grid-template-columns: minmax(0, 1.4fr) minmax(0, 0.8fr) minmax(0, 0.8fr);
}

.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  color: var(--ink-2);
  font-size: 12.5px;
}

.input {
  min-height: 38px;
  padding: 0 10px;
  border: 1px solid var(--line-strong);
  border-radius: 8px;
  background: var(--surface);
  color: var(--ink-1);
  font: inherit;
}

.textarea {
  min-height: 104px;
  padding: 9px 10px;
  resize: vertical;
  line-height: 1.6;
}

.hint {
  margin: 0;
  color: var(--ink-3);
  font-size: 12px;
}

.error {
  padding: 9px 12px;
  margin: 0;
  border: 1px solid var(--rose-line);
  border-radius: 8px;
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.form-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  margin-top: 4px;
}

@media (max-width: 560px) {
  .form-row {
    grid-template-columns: 1fr;
  }
}
</style>
