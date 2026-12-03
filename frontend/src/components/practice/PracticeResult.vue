<script setup lang="ts">
import {computed} from "vue";
import type {PracticeResultData} from "../../api/practice";
import {
  answerDisplay,
  PRACTICE_MODE_LABELS,
  SESSION_STATUS_LABELS,
} from "../../views/practice/practice-rules";

const props = defineProps<{result: PracticeResultData}>();

const emit = defineEmits<{restart: []}>();

const accuracy = computed(() => {
  const total = props.result.session.total_questions;
  if (total <= 0) return "—";
  return `${Math.round((props.result.session.correct_count / total) * 100)}%`;
});

function formatDate(value: string | null): string {
  if (value === null) return "—";
  return new Date(value).toLocaleString("zh-CN", {hour12: false});
}
</script>

<template>
  <section class="result-panel">
    <header class="result-head">
      <div>
        <h2>练习结果</h2>
        <p>
          {{ PRACTICE_MODE_LABELS[result.session.mode] }}
          · {{ SESSION_STATUS_LABELS[result.session.status] }}
          · 开始 {{ formatDate(result.session.started_at) }}
        </p>
      </div>
      <button class="pf-btn pf-btn--primary" type="button" @click="emit('restart')">再练一次</button>
    </header>

    <div class="summary-grid">
      <div class="summary-card">
        <span class="summary-label">总题数</span>
        <span class="summary-value">{{ result.session.total_questions }}</span>
      </div>
      <div class="summary-card">
        <span class="summary-label">已作答</span>
        <span class="summary-value">{{ result.session.answered_count }}</span>
      </div>
      <div class="summary-card">
        <span class="summary-label">答对</span>
        <span class="summary-value">{{ result.session.correct_count }}</span>
      </div>
      <div class="summary-card">
        <span class="summary-label">正确率</span>
        <span class="summary-value">{{ accuracy }}</span>
      </div>
    </div>

    <ol class="answer-list">
      <li v-for="answer in result.answers" :key="answer.question_id" class="answer-card">
        <div class="answer-head">
          <span class="answer-index">第 {{ answer.sequence_no }} 题</span>
          <span
            class="answer-verdict"
            :class="{
              'answer-verdict--correct': answer.is_correct === true,
              'answer-verdict--wrong': answer.is_correct === false,
            }"
          >
            {{ answer.is_correct === true ? "正确" : answer.is_correct === false ? "错误" : "未作答" }}
          </span>
        </div>

        <p class="answer-stem">{{ answer.stem }}</p>

        <div class="answer-compare">
          <p><span class="compare-label">你的答案</span>{{ answerDisplay(answer.question_type, answer.user_answer) }}</p>
          <p><span class="compare-label">正确答案</span>{{ answerDisplay(answer.question_type, answer.correct_answer) }}</p>
        </div>

        <p v-if="answer.analysis" class="answer-analysis">{{ answer.analysis }}</p>
      </li>
    </ol>
  </section>
</template>

<style scoped>
.result-panel {
  padding: 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.result-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 16px;
  border-bottom: 1px solid var(--line);
}

.result-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 17px;
  font-weight: 650;
}

.result-head p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.summary-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
  margin: 18px 0;
}

.summary-card {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.summary-label {
  color: var(--ink-3);
  font-size: 11.5px;
}

.summary-value {
  color: var(--ink-1);
  font-size: 20px;
  font-weight: 700;
}

.answer-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.answer-card {
  padding: 14px 16px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.answer-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.answer-index {
  color: var(--ink-3);
  font-size: 12px;
  font-weight: 600;
}

.answer-verdict {
  padding: 2px 9px;
  border-radius: 999px;
  background: var(--surface-muted);
  color: var(--ink-3);
  font-size: 11.5px;
  font-weight: 600;
}

.answer-verdict--correct {
  background: #e9f9f1;
  color: var(--success-ink);
}

.answer-verdict--wrong {
  background: var(--rose-soft);
  color: var(--rose-ink);
}

.answer-stem {
  margin: 8px 0 10px;
  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 600;
  line-height: 1.6;
}

.answer-compare {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 24px;
  color: var(--ink-2);
  font-size: 12.5px;
}

.compare-label {
  margin-right: 6px;
  color: var(--ink-4);
}

.answer-analysis {
  margin: 10px 0 0;
  padding-top: 10px;
  border-top: 1px dashed var(--line);
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

@media (max-width: 700px) {
  .summary-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
