<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {fetchContents, type ContentItem} from "../../api/contents";
import {
  createQuestion,
  updateQuestion,
  type CreateQuestionInput,
  type QuestionDetail,
  type QuestionOptionInput,
  type QuestionType,
  type UpdateQuestionInput,
} from "../../api/question";
import {describeError} from "../../api/http";
import ModalDialog from "../ui/ModalDialog.vue";
import {
  buildAnswerPayload,
  defaultOptions,
  isChoiceType,
  isSubjectiveType,
  nextOptionKey,
  PHASE1_QUESTION_TYPES,
  validateDraft,
} from "../../views/question/question-rules";

const props = defineProps<{
  open: boolean;
  question: QuestionDetail | null;
}>();

const emit = defineEmits<{close: []; saved: []}>();

const type = ref<QuestionType>("single_choice");
const stem = ref("");
const options = ref<QuestionOptionInput[]>(defaultOptions());
const trueFalse = ref(true);
const fillText = ref("");
const scoringPoints = ref("");
const analysis = ref("");
const difficulty = ref<number | null>(null);
const selectedContentIds = ref<string[]>([]);
const saveAsDraft = ref(false);
const contents = ref<ContentItem[]>([]);
const loading = ref(false);
const error = ref("");

const isEditing = computed(() => props.question !== null);
const isChoice = computed(() => isChoiceType(type.value));

watch(
  () => props.open,
  async (open) => {
    if (!open) return;
    error.value = "";
    await loadContents();
    resetForm();
  },
);

async function loadContents(): Promise<void> {
  try {
    const data = await fetchContents({page: 1, page_size: 100, status: "active"});
    contents.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

function resetForm(): void {
  const question = props.question;
  if (question === null) {
    type.value = "single_choice";
    stem.value = "";
    options.value = defaultOptions();
    trueFalse.value = true;
    fillText.value = "";
    scoringPoints.value = "";
    analysis.value = "";
    difficulty.value = null;
    selectedContentIds.value = [];
    saveAsDraft.value = false;
    return;
  }

  type.value = question.question_type;
  stem.value = question.stem;
  options.value = question.options.map((option) => ({
    option_key: option.option_key,
    content: option.content,
    is_correct: option.is_correct,
  }));
  trueFalse.value = question.answer_payload.value === true;
  fillText.value = Array.isArray(question.answer_payload.blanks)
    ? (question.answer_payload.blanks as string[]).join("\n")
    : String(
        question.answer_payload.reference_answer ??
          question.answer_payload.reference_solution ??
          "",
      );
  scoringPoints.value = Array.isArray(question.answer_payload.scoring_points)
    ? (question.answer_payload.scoring_points as string[]).join("\n")
    : "";
  analysis.value = question.analysis ?? "";
  difficulty.value = question.difficulty;
  selectedContentIds.value = question.knowledge_points.map((item) => item.content_id);
  saveAsDraft.value = question.review_status === "draft";
}

function setSingleCorrect(key: string): void {
  options.value = options.value.map((option) => ({
    ...option,
    is_correct: option.option_key === key,
  }));
}

function toggleCorrect(key: string): void {
  options.value = options.value.map((option) =>
    option.option_key === key ? {...option, is_correct: !option.is_correct} : option,
  );
}

function addOption(): void {
  if (options.value.length >= 10) return;
  options.value = [
    ...options.value,
    {option_key: nextOptionKey(options.value.length), content: "", is_correct: false},
  ];
}

function removeOption(key: string): void {
  if (options.value.length <= 2) return;
  options.value = options.value.filter((option) => option.option_key !== key);
}

async function submit(): Promise<void> {
  error.value = "";
  const invalid = validateDraft(type.value, stem.value, options.value, fillText.value);
  if (invalid !== null) {
    error.value = invalid;
    return;
  }

  loading.value = true;
  try {
    const answerPayload = buildAnswerPayload(
      type.value,
      options.value,
      trueFalse.value,
      fillText.value,
      scoringPoints.value,
    );
    const common = {
      stem: stem.value.trim(),
      answer_payload: answerPayload,
      options: isChoice.value ? options.value : undefined,
      analysis: analysis.value.trim() || undefined,
      difficulty: difficulty.value ?? undefined,
      knowledge_point_ids: selectedContentIds.value,
    };

    if (props.question === null) {
      const input: CreateQuestionInput = {
        ...common,
        question_type: type.value,
        review_status: saveAsDraft.value ? "draft" : "approved",
      };
      await createQuestion(input);
    } else {
      const input: UpdateQuestionInput = {
        ...common,
        analysis: analysis.value.trim() || null,
      };
      await updateQuestion(props.question.id, input);
    }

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
    :title="isEditing ? '编辑题目' : '新建题目'"
    description="支持九类题型：四类客观题自动判分，五类主观题由练习后自评评分。"
    @close="emit('close')"
  >
    <form class="pf-form" @submit.prevent="submit">
      <div class="pf-row">
        <label class="pf-group">
          <span class="pf-label">题型</span>
          <select v-model="type" class="pf-input" :disabled="isEditing">
            <option v-for="item in PHASE1_QUESTION_TYPES" :key="item.value" :value="item.value">
              {{ item.label }}
            </option>
          </select>
        </label>

        <label class="pf-group">
          <span class="pf-label">难度（可选）</span>
          <select v-model="difficulty" class="pf-input">
            <option :value="null">未设置</option>
            <option v-for="level in [1, 2, 3, 4, 5]" :key="level" :value="level">{{ level }}</option>
          </select>
        </label>
      </div>

      <label class="pf-group">
        <span class="pf-label">题干<span class="pf-required">*</span></span>
        <textarea v-model="stem" class="pf-input" rows="3" maxlength="20000" placeholder="例如：以下哪个是质数？"/>
      </label>

      <fieldset v-if="isChoice" class="option-fieldset">
        <legend>选项与正确答案</legend>
        <div v-for="option in options" :key="option.option_key" class="option-row">
          <span class="option-key">{{ option.option_key }}</span>
          <input
            v-model="option.content"
            class="pf-input option-content"
            placeholder="选项内容"
            maxlength="2000"
          >
          <label class="option-correct">
            <input
              v-if="type === 'single_choice'"
              :checked="option.is_correct"
              type="radio"
              name="correct-option"
              @change="setSingleCorrect(option.option_key)"
            >
            <input
              v-else
              :checked="option.is_correct"
              type="checkbox"
              @change="toggleCorrect(option.option_key)"
            >
            正确
          </label>
          <button
            class="icon-btn"
            type="button"
            :disabled="options.length <= 2"
            title="删除选项"
            @click="removeOption(option.option_key)"
          >
            ×
          </button>
        </div>
        <button class="pf-btn pf-btn--ghost add-option" type="button" :disabled="options.length >= 10" @click="addOption">
          添加选项
        </button>
      </fieldset>

      <fieldset v-else-if="type === 'true_false'" class="option-fieldset">
        <legend>正确答案</legend>
        <label class="inline-option">
          <input v-model="trueFalse" type="radio" :value="true">
          正确
        </label>
        <label class="inline-option">
          <input v-model="trueFalse" type="radio" :value="false">
          错误
        </label>
      </fieldset>

      <label v-else class="pf-group">
        <span class="pf-label">
          {{ type === "fill_blank" ? "填空答案" : "参考答案 / 参考解法" }}
          <span class="pf-required">*</span>
        </span>
        <textarea
          v-model="fillText"
          class="pf-input"
          rows="3"
          :placeholder="type === 'fill_blank' ? '每行一个空；判分时忽略首尾空格与大小写' : '填写参考答案或参考解法，练习后由用户自评'"
        />
        <span v-if="type === 'fill_blank'" class="pf-hint">多个空按顺序填写，每行一个答案。</span>
      </label>

      <label v-if="isSubjectiveType(type) && type !== 'programming'" class="pf-group">
        <span class="pf-label">评分要点（可选，每行一条）</span>
        <textarea
          v-model="scoringPoints"
          class="pf-input"
          rows="2"
          placeholder="例如：提到 ε 的定义；写出 δ 的取法"
        />
      </label>

      <label class="pf-group">
        <span class="pf-label">解析（可选）</span>
        <textarea v-model="analysis" class="pf-input" rows="2" maxlength="20000" placeholder="判分后展示给学习者"/>
      </label>

      <fieldset class="option-fieldset">
        <legend>关联知识点（可选，首个为主知识点）</legend>
        <p v-if="contents.length === 0" class="pf-hint">暂无学习内容，可先到「学习内容」创建知识点。</p>
        <div v-else class="knowledge-list">
          <label v-for="content in contents" :key="content.id" class="inline-option">
            <input v-model="selectedContentIds" type="checkbox" :value="content.id">
            {{ content.title }}
          </label>
        </div>
        <p class="pf-hint">知识点决定「知识点专项练习」能否抽到这道题；关联首个选中项为主知识点。</p>
      </fieldset>

      <label v-if="!isEditing" class="inline-option draft-option">
        <input v-model="saveAsDraft" type="checkbox">
        先存为草稿（提交审核后才进入正式题库统计）
      </label>

      <p v-if="error" class="pf-error" role="alert">{{ error }}</p>

      <div class="pf-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="emit('close')">取消</button>
        <button class="pf-btn pf-btn--primary" type="submit" :disabled="loading">
          {{ loading ? "保存中…" : "保存" }}
        </button>
      </div>
    </form>
  </ModalDialog>
</template>

<style scoped>
.option-fieldset {
  margin: 0;
  padding: 14px 16px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.option-fieldset legend {
  padding: 0 6px;
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 600;
}

.option-row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
}

.option-key {
  flex-shrink: 0;
  width: 22px;
  color: var(--ink-3);
  font-size: 13px;
  font-weight: 700;
}

.option-content {
  flex: 1;
}

.option-correct,
.inline-option {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: var(--ink-2);
  font-size: 13px;
  white-space: nowrap;
}

.inline-option {
  margin: 0 16px 8px 0;
}

.icon-btn {
  width: 26px;
  height: 26px;
  border: 1px solid var(--line);
  border-radius: 50%;
  background: var(--surface);
  color: var(--ink-3);
  line-height: 1;
  cursor: pointer;
}

.icon-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.add-option {
  margin-top: 4px;
}

.knowledge-list {
  max-height: 160px;
  overflow-y: auto;
}

.draft-option {
  margin-top: 4px;
}
</style>
