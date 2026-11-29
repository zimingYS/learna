<script setup lang="ts">
import {computed, reactive, ref, watch} from "vue";
import {describeError} from "../../api/http";
import {
  submitPracticeAnswer,
  submitPracticeSession,
  type PracticeStartData,
  type PracticeSession,
  type SubmitAnswerResult,
} from "../../api/practice";
import {buildAnswer} from "../../views/practice/practice-rules";

const props = defineProps<{data: PracticeStartData}>();

const emit = defineEmits<{finished: [sessionId: string]}>();

const index = ref(0);
const single = ref("");
const multiple = ref<string[]>([]);
const bool = ref(true);
const blanks = ref("");
const loading = ref(false);
const error = ref("");
const session = ref<PracticeSession>(props.data.session);
const feedback = ref<SubmitAnswerResult | null>(null);
const submitted = reactive<Record<string, SubmitAnswerResult>>({});

const current = computed(() => props.data.questions[index.value]);
const answeredCount = computed(() => Object.keys(submitted).length);
const isLast = computed(() => index.value >= props.data.questions.length - 1);

watch(index, () => {
  single.value = "";
  multiple.value = [];
  bool.value = true;
  blanks.value = "";
  feedback.value = null;
  error.value = "";
});

async function submitCurrent(): Promise<void> {
  const question = current.value;
  if (question === undefined) return;

  let value: string | string[] | boolean;
  if (question.question_type === "single_choice") {
    if (single.value === "") {
      error.value = "请选择一个选项";
      return;
    }
    value = single.value;
  } else if (question.question_type === "multiple_choice") {
    if (multiple.value.length === 0) {
      error.value = "请至少选择一个选项";
      return;
    }
    value = multiple.value;
  } else if (question.question_type === "true_false") {
    value = bool.value;
  } else {
    if (blanks.value.trim() === "") {
      error.value = "请填写答案";
      return;
    }
    value = blanks.value;
  }

  error.value = "";
  loading.value = true;
  try {
    const result = await submitPracticeAnswer(session.value.id, {
      question_id: question.question_id,
      answer: buildAnswer(question.question_type, value),
    });
    submitted[question.question_id] = result;
    feedback.value = result;
    session.value = {
      ...session.value,
      answered_count: result.answered_count,
      correct_count: result.correct_count,
    };
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

function next(): void {
  if (!isLast.value) {
    index.value += 1;
  }
}

async function finish(): Promise<void> {
  if (!window.confirm("确认交卷？交卷后不能继续作答。")) {
    return;
  }

  error.value = "";
  loading.value = true;
  try {
    const finished = await submitPracticeSession(session.value.id);
    emit("finished", finished.id);
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

function correctAnswerText(result: SubmitAnswerResult): string {
  const payload = result.correct_answer;
  if (Array.isArray(payload.option_keys)) {
    return payload.option_keys.join(", ");
  }
  if (typeof payload.option_key === "string") {
    return payload.option_key;
  }
  if (typeof payload.value === "boolean") {
    return payload.value ? "正确" : "错误";
  }
  if (Array.isArray(payload.blanks)) {
    return payload.blanks.join(" / ");
  }
  return JSON.stringify(payload);
}
</script>

<template>
  <section v-if="current !== undefined" class="runner-panel">
    <header class="runner-head">
      <div>
        <h2>第 {{ index + 1 }} / {{ props.data.questions.length }} 题</h2>
        <p>已答 {{ answeredCount }} 题 · 答对 {{ session.correct_count }} 题</p>
      </div>
      <button class="pf-btn pf-btn--ghost" type="button" :disabled="loading" @click="finish">交卷</button>
    </header>

    <p v-if="error" class="pf-error" role="alert">{{ error }}</p>

    <article class="question-card">
      <h3 class="question-stem">{{ current.stem }}</h3>

      <div v-if="current.question_type === 'single_choice'" class="option-list">
        <label
          v-for="option in current.options"
          :key="option.option_key"
          class="option-item"
          :class="{'option-item--active': single === option.option_key}"
        >
          <input v-model="single" type="radio" :value="option.option_key">
          <span class="option-key">{{ option.option_key }}</span>
          <span>{{ option.content }}</span>
        </label>
      </div>

      <div v-else-if="current.question_type === 'multiple_choice'" class="option-list">
        <label
          v-for="option in current.options"
          :key="option.option_key"
          class="option-item"
          :class="{'option-item--active': multiple.includes(option.option_key)}"
        >
          <input v-model="multiple" type="checkbox" :value="option.option_key">
          <span class="option-key">{{ option.option_key }}</span>
          <span>{{ option.content }}</span>
        </label>
      </div>

      <div v-else-if="current.question_type === 'true_false'" class="option-list">
        <label class="option-item" :class="{'option-item--active': bool === true}">
          <input v-model="bool" type="radio" :value="true">
          <span>正确</span>
        </label>
        <label class="option-item" :class="{'option-item--active': bool === false}">
          <input v-model="bool" type="radio" :value="false">
          <span>错误</span>
        </label>
      </div>

      <label v-else class="pf-group">
        <span class="pf-label">填空答案</span>
        <textarea v-model="blanks" class="pf-input" rows="3" placeholder="每行一个空；忽略首尾空格与大小写"/>
      </label>
    </article>

    <div v-if="feedback !== null" class="feedback-card" :class="{'feedback-card--wrong': !feedback.is_correct}">
      <p class="feedback-title">
        {{ feedback.is_correct ? "回答正确" : "回答错误" }}
        <span class="feedback-score">{{ feedback.score }} / {{ feedback.max_score }}</span>
      </p>
      <p class="feedback-line">正确答案：{{ correctAnswerText(feedback) }}</p>
      <p v-if="feedback.analysis" class="feedback-analysis">{{ feedback.analysis }}</p>
    </div>

    <div class="runner-actions">
      <button
        v-if="feedback === null"
        class="pf-btn pf-btn--primary"
        type="button"
        :disabled="loading"
        @click="submitCurrent"
      >
        {{ loading ? "判分中…" : "提交答案" }}
      </button>
      <button v-else-if="!isLast" class="pf-btn pf-btn--primary" type="button" @click="next">下一题</button>
      <button v-else class="pf-btn pf-btn--primary" type="button" :disabled="loading" @click="finish">
        交卷并查看结果
      </button>
    </div>
  </section>
</template>

<style scoped>
.runner-panel {
  padding: 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.runner-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 16px;
  border-bottom: 1px solid var(--line);
}

.runner-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 17px;
  font-weight: 650;
}

.runner-head p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.question-card {
  padding: 18px 0;
}

.question-stem {
  margin: 0 0 14px;
  color: var(--ink-1);
  font-size: 15px;
  font-weight: 600;
  line-height: 1.6;
}

.option-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.option-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 11px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  color: var(--ink-2);
  font-size: 13.5px;
  cursor: pointer;
  transition: border-color 0.18s var(--ease), background-color 0.18s var(--ease);
}

.option-item--active {
  border-color: var(--brand);
  background: var(--brand-soft);
}

.option-key {
  min-width: 18px;
  color: var(--ink-3);
  font-weight: 700;
}

.feedback-card {
  margin-top: 4px;
  padding: 14px 16px;
  border: 1px solid #b7e5cd;
  border-radius: var(--radius-md);
  background: #f2fbf7;
}

.feedback-card--wrong {
  border-color: #f3c9cc;
  background: #fff6f6;
}

.feedback-title {
  margin: 0;
  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 650;
}

.feedback-score {
  margin-left: 8px;
  color: var(--ink-3);
  font-size: 12px;
  font-weight: 500;
}

.feedback-line {
  margin: 8px 0 0;
  color: var(--ink-2);
  font-size: 12.5px;
}

.feedback-analysis {
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.runner-actions {
  display: flex;
  justify-content: flex-end;
  margin-top: 18px;
}
</style>
