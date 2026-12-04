<script setup lang="ts">
import {computed, onMounted, reactive, ref} from "vue";
import {RouterLink, useRoute} from "vue-router";

import {
  abandonPracticeSession,
  fetchPracticeResult,
  gradePracticeAnswer,
  submitPracticeAnswer,
  submitPracticeSession,
  type PracticeAnswerDetail,
  type PracticeResultData,
  type SubmitAnswerResult,
} from "../../api/practice";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const sessionId = computed(() => String(route.params.sessionId ?? ""));
const project = ref<ProjectItem | null>(null);
const data = ref<PracticeResultData | null>(null);
const loading = ref(true);
const error = ref("");
const actionId = ref("");
const answers = reactive<Record<string, Record<string, unknown>>>({});
const feedback = reactive<Record<string, SubmitAnswerResult>>({});
const selfScores = reactive<Record<string, string>>({});

const questions = computed(() => data.value?.answers ?? []);
const isCompleted = computed(() => data.value?.session.status !== "in_progress");
const answeredCount = computed(
  () => questions.value.filter((question) => Boolean(question.user_answer)).length,
);

function answerFor(questionId: string): Record<string, unknown> {
  answers[questionId] ??= {};
  return answers[questionId];
}

function setSingle(question: PracticeAnswerDetail, optionKey: string): void {
  answers[question.question_id] = {option_key: optionKey};
}

function setMultiple(question: PracticeAnswerDetail, optionKey: string): void {
  const current = answerFor(question.question_id);
  const keys = Array.isArray(current.option_keys) ? [...(current.option_keys as string[])] : [];
  const index = keys.indexOf(optionKey);
  if (index >= 0) keys.splice(index, 1);
  else keys.push(optionKey);
  answers[question.question_id] = {option_keys: keys};
}

function setTrueFalse(question: PracticeAnswerDetail, value: boolean): void {
  answers[question.question_id] = {value};
}

function setFillBlank(question: PracticeAnswerDetail, value: string): void {
  answers[question.question_id] = {blanks: value.split("|").map((item) => item.trim()).filter(Boolean)};
}

function setSubjective(question: PracticeAnswerDetail, value: string): void {
  answers[question.question_id] = {text: value};
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, resultData] = await Promise.all([
      fetchProject(projectId.value),
      fetchPracticeResult(sessionId.value),
    ]);
    project.value = projectData;
    data.value = resultData;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function submitOne(question: PracticeAnswerDetail): Promise<void> {
  if (actionId.value) return;
  const answer = answers[question.question_id];
  if (!answer || Object.keys(answer).length === 0) {
    error.value = "请先作答";
    return;
  }
  actionId.value = question.question_id;
  error.value = "";
  try {
    const result = await submitPracticeAnswer(sessionId.value, {
      question_id: question.question_id,
      answer,
    });
    feedback[question.question_id] = result;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function selfGrade(question: PracticeAnswerDetail): Promise<void> {
  const score = Number(selfScores[question.question_id] ?? "");
  if (!Number.isFinite(score) || score < 0 || score > 1) {
    error.value = "自评分数需在 0–1 之间";
    return;
  }
  actionId.value = question.question_id;
  error.value = "";
  try {
    await gradePracticeAnswer(sessionId.value, question.question_id, score);
    feedback[question.question_id] = {
      ...feedback[question.question_id],
      requires_self_grading: false,
      graded_by: "self",
    };
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function finish(): Promise<void> {
  if (actionId.value) return;
  actionId.value = "finish";
  error.value = "";
  try {
    await submitPracticeSession(sessionId.value);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function abandon(): Promise<void> {
  if (actionId.value) return;
  actionId.value = "abandon";
  error.value = "";
  try {
    await abandonPracticeSession(sessionId.value);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <div v-if="loading" class="practice-loading"><LrSkeleton :height="28" width="240px"/><LrSkeleton :height="220" width="100%"/></div>
    <LrErrorState v-else-if="error && !project" :message="error" @retry="load"/>
    <template v-else-if="project && data">
      <RebuildProjectHeader :project="project" section="练习执行" description="练习答案在服务端判分；主观题需要自评。">
        <template #actions>
          <RouterLink class="lr-link" :to="`/projects/${project.id}/practice`">返回练习与成果 →</RouterLink>
        </template>
      </RebuildProjectHeader>

      <LrCard padding="lg" class="practice-session-head">
        <div>
          <h2>{{ data.session.mode === "random" ? "随机练习" : data.session.mode === "wrong_question" ? "错题练习" : "专项练习" }}</h2>
          <p class="lr-caption">已作答 {{ answeredCount }} / {{ questions.length }} 题 · 正确 {{ data.session.correct_count }} 题</p>
        </div>
        <div class="practice-session-actions">
          <LrBadge :tone="isCompleted ? 'success' : 'info'">{{ isCompleted ? "已完成" : "进行中" }}</LrBadge>
          <LrButton v-if="!isCompleted" variant="secondary" :loading="actionId === 'abandon'" @click="abandon">放弃练习</LrButton>
          <LrButton v-if="!isCompleted" variant="primary" :loading="actionId === 'finish'" @click="finish">交卷</LrButton>
        </div>
      </LrCard>

      <p v-if="error" class="practice-error" role="alert">{{ error }}</p>

      <LrCard v-if="isCompleted && questions.length === 0" padding="lg">
        <LrEmptyState title="练习已结束" description="本次练习没有题目记录。"/>
      </LrCard>

      <div v-else class="practice-question-list">
        <LrCard v-for="(question, index) in questions" :key="question.question_id" padding="lg" class="practice-question">
          <div class="practice-question__head">
            <span class="question-index">{{ index + 1 }}</span>
            <div>
              <p class="lr-caption">{{ question.question_type }}</p>
              <h3>{{ question.stem }}</h3>
            </div>
            <LrBadge v-if="feedback[question.question_id]" :tone="feedback[question.question_id].is_correct === false ? 'danger' : 'success'">
              {{ feedback[question.question_id].requires_self_grading ? "待自评" : feedback[question.question_id].is_correct === false ? "错误" : "正确" }}
            </LrBadge>
          </div>

          <div v-if="question.question_type === 'single_choice'" class="answer-options">
            <label v-for="option in question.options" :key="option.option_key" class="answer-option">
              <input type="radio" :name="question.question_id" :checked="(answers[question.question_id]?.option_key as string) === option.option_key" @change="setSingle(question, option.option_key)">
              <span><strong>{{ option.option_key }}</strong>{{ option.content }}</span>
            </label>
          </div>
          <div v-else-if="question.question_type === 'multiple_choice'" class="answer-options">
            <label v-for="option in question.options" :key="option.option_key" class="answer-option">
              <input type="checkbox" :checked="((answers[question.question_id]?.option_keys as string[] | undefined) ?? []).includes(option.option_key)" @change="setMultiple(question, option.option_key)">
              <span><strong>{{ option.option_key }}</strong>{{ option.content }}</span>
            </label>
          </div>
          <div v-else-if="question.question_type === 'true_false'" class="answer-options answer-options--inline">
            <button type="button" :class="['answer-pill', {active: answers[question.question_id]?.value === true}]" @click="setTrueFalse(question, true)">正确</button>
            <button type="button" :class="['answer-pill', {active: answers[question.question_id]?.value === false}]" @click="setTrueFalse(question, false)">错误</button>
          </div>
          <div v-else-if="question.question_type === 'fill_blank'" class="answer-input">
            <input type="text" placeholder="多个空用 | 分隔" :value="((answers[question.question_id]?.blanks as string[] | undefined) ?? []).join('|')" @input="setFillBlank(question, ($event.target as HTMLInputElement).value)">
          </div>
          <textarea v-else class="answer-textarea" rows="4" placeholder="输入你的作答" :value="(answers[question.question_id]?.text as string) ?? ''" @input="setSubjective(question, ($event.target as HTMLTextAreaElement).value)"/>

          <div v-if="feedback[question.question_id]" class="practice-feedback">
            <p>{{ feedback[question.question_id].is_correct === false ? `正确答案：${JSON.stringify(feedback[question.question_id].correct_answer)}` : feedback[question.question_id].requires_self_grading ? "该题需要自评。" : "回答正确。" }}</p>
            <p v-if="feedback[question.question_id].analysis">{{ feedback[question.question_id].analysis }}</p>
            <div v-if="feedback[question.question_id].requires_self_grading" class="self-grade">
              <input v-model="selfScores[question.question_id]" type="number" min="0" max="1" step="0.1" placeholder="0–1">
              <LrButton size="sm" variant="secondary" :loading="actionId === question.question_id" @click="selfGrade(question)">提交自评</LrButton>
            </div>
          </div>

          <div v-if="!isCompleted" class="practice-question__actions">
            <LrButton variant="primary" :loading="actionId === question.question_id" @click="submitOne(question)">提交本题</LrButton>
          </div>
          <p v-else-if="question.user_answer" class="lr-caption">你的答案：{{ JSON.stringify(question.user_answer) }}</p>
        </LrCard>
      </div>
    </template>
  </div>
</template>

<style scoped>
.practice-loading { display: flex; flex-direction: column; gap: 14px; }
.practice-session-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.practice-session-head h2 { margin: 0 0 4px; font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; }
.practice-session-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.practice-question-list { display: flex; flex-direction: column; gap: 14px; }
.practice-question__head { display: flex; align-items: flex-start; gap: 10px; }
.practice-question__head h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 600; line-height: 1.5; }
.question-index { display: inline-flex; width: 26px; height: 26px; flex-shrink: 0; align-items: center; justify-content: center; border-radius: 50%; background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-size: var(--lr-text-xs); font-weight: 700; }
.answer-options { display: flex; flex-direction: column; gap: 8px; margin-top: 14px; }
.answer-options--inline { flex-direction: row; }
.answer-option { display: flex; align-items: flex-start; gap: 8px; padding: 9px 10px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); cursor: pointer; }
.answer-option span { color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.answer-option strong { margin-right: 8px; color: var(--lr-ink); }
.answer-pill { min-height: 36px; padding: 0 16px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-pill); background: var(--lr-surface); color: var(--lr-ink-secondary); font: inherit; font-size: var(--lr-text-sm); cursor: pointer; }
.answer-pill.active { border-color: var(--lr-brand); background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 600; }
.answer-input input,
.answer-textarea { width: 100%; padding: 9px 11px; margin-top: 14px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-sm); resize: vertical; }
.practice-feedback { padding: 10px; margin-top: 12px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.practice-feedback p { margin: 0 0 6px; }
.self-grade { display: flex; align-items: center; gap: 8px; }
.self-grade input { width: 90px; min-height: 34px; padding: 0 8px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); font: inherit; }
.practice-question__actions { display: flex; justify-content: flex-end; margin-top: 12px; }
.practice-error { margin: 0; color: var(--lr-danger); font-size: var(--lr-text-sm); }
</style>