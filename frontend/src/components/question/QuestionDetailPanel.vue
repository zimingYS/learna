<script setup lang="ts">
import {confirmAction} from "../../lib/confirm";
import {ref, watch} from "vue";
import {describeError} from "../../api/http";
import {
  archiveQuestion,
  fetchQuestionVersions,
  reviewQuestion,
  type QuestionDetail,
  type QuestionReviewStatus,
  type QuestionVersion,
} from "../../api/question";
import StatusPill from "../ui/StatusPill.vue";
import {
  formatAccuracy,
  QUESTION_TYPE_LABELS,
  REVIEW_STATUS_LABELS,
  REVIEW_STATUS_TONES,
  SOURCE_LABELS,
} from "../../views/question/question-rules";

const props = defineProps<{
  question: QuestionDetail | null;
  loading: boolean;
}>();

const emit = defineEmits<{edit: []; changed: []}>();

const versions = ref<QuestionVersion[]>([]);
const versionsLoading = ref(false);
const reason = ref("");
const error = ref("");
const acting = ref(false);

watch(
  () => props.question?.id,
  async (id) => {
    reason.value = "";
    error.value = "";
    versions.value = [];
    if (id !== undefined) {
      await loadVersions(id);
    }
  },
  {immediate: true},
);

async function loadVersions(id: string): Promise<void> {
  versionsLoading.value = true;
  try {
    const data = await fetchQuestionVersions(id);
    versions.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    versionsLoading.value = false;
  }
}

async function review(action: "submit" | "approve" | "reject"): Promise<void> {
  const question = props.question;
  if (question === null) return;
  if (action === "reject" && reason.value.trim().length === 0) {
    error.value = "驳回时必须填写理由";
    return;
  }

  error.value = "";
  acting.value = true;
  try {
    await reviewQuestion(question.id, action, action === "reject" ? reason.value.trim() : undefined);
    reason.value = "";
    emit("changed");
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    acting.value = false;
  }
}

async function archive(): Promise<void> {
  const question = props.question;
  if (question === null) return;
  if (!await confirmAction({title: "归档确认", message: "归档后题目不再参与抽题，历史作答保留。确认归档？", tone: "danger"})) {
    return;
  }

  error.value = "";
  acting.value = true;
  try {
    await archiveQuestion(question.id);
    emit("changed");
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    acting.value = false;
  }
}

function answerText(question: QuestionDetail): string {
  const payload = question.answer_payload;
  if (question.question_type === "single_choice") {
    return String(payload.option_key ?? "");
  }
  if (question.question_type === "multiple_choice") {
    return Array.isArray(payload.option_keys) ? payload.option_keys.join(", ") : "";
  }
  if (question.question_type === "true_false") {
    return payload.value === true ? "正确" : "错误";
  }
  if (question.question_type === "fill_blank") {
    return Array.isArray(payload.blanks) ? payload.blanks.join(" / ") : "";
  }
  return JSON.stringify(payload);
}

function formatDate(value: string): string {
  return new Date(value).toLocaleString("zh-CN", {hour12: false});
}

function statusTone(status: QuestionReviewStatus): "neutral" | "primary" | "success" | "warning" | "danger" {
  return REVIEW_STATUS_TONES[status] as "neutral" | "primary" | "success" | "warning" | "danger";
}
</script>

<template>
  <section class="panel detail-panel">
    <p v-if="loading" class="panel-state">加载中…</p>
    <p v-else-if="question === null" class="panel-state">选择左侧题目查看详情。</p>

    <template v-else>
      <header class="detail-head">
        <div>
          <h2>{{ question.stem }}</h2>
          <div class="head-meta">
            <StatusPill
              :label="REVIEW_STATUS_LABELS[question.review_status]"
              :tone="statusTone(question.review_status)"
            />
            <span class="meta-text">{{ QUESTION_TYPE_LABELS[question.question_type] }}</span>
            <span class="meta-text">v{{ question.version_no }}</span>
            <span class="meta-text">{{ SOURCE_LABELS[question.source] }}</span>
            <span v-if="question.difficulty !== null" class="meta-text">难度 {{ question.difficulty }}</span>
          </div>
        </div>
        <div class="head-actions">
          <button class="pf-btn pf-btn--ghost" type="button" @click="emit('edit')">编辑</button>
          <button
            v-if="question.archived_at === null"
            class="pf-btn pf-btn--danger"
            type="button"
            :disabled="acting"
            @click="archive"
          >
            归档
          </button>
        </div>
      </header>

      <p v-if="error" class="pf-error" role="alert">{{ error }}</p>

      <div class="answer-card">
        <h3>答案</h3>
        <p class="answer-text">{{ answerText(question) }}</p>
        <p v-if="question.analysis" class="analysis-text">{{ question.analysis }}</p>
        <p v-else class="muted">暂无解析</p>
      </div>

      <div v-if="question.options.length > 0" class="options-block">
        <h3>选项</h3>
        <ul class="option-list">
          <li
            v-for="option in question.options"
            :key="option.option_key"
            class="option-item"
            :class="{'option-item--correct': option.is_correct}"
          >
            <span class="option-key">{{ option.option_key }}</span>
            <span>{{ option.content }}</span>
            <span v-if="option.is_correct" class="correct-flag">正确</span>
          </li>
        </ul>
      </div>

      <div class="knowledge-block">
        <h3>知识点</h3>
        <p v-if="question.knowledge_points.length === 0" class="muted">未关联知识点</p>
        <div v-else class="knowledge-tags">
          <span v-for="item in question.knowledge_points" :key="item.content_id" class="knowledge-tag">
            {{ item.title }}<em v-if="item.is_primary">主</em>
          </span>
        </div>
      </div>

      <div class="stat-grid">
        <div class="stat-card">
          <span class="stat-label">练习人次</span>
          <span class="stat-value">{{ question.attempt_count }}</span>
        </div>
        <div class="stat-card">
          <span class="stat-label">答对次数</span>
          <span class="stat-value">{{ question.correct_count }}</span>
        </div>
        <div class="stat-card">
          <span class="stat-label">正确率</span>
          <span class="stat-value">{{ formatAccuracy(question.attempt_count, question.correct_count) }}</span>
        </div>
      </div>

      <div v-if="question.review_status === 'draft' || question.review_status === 'pending_review'" class="review-block">
        <h3>审核</h3>
        <label v-if="question.review_status === 'pending_review'" class="review-reason">
          <span>驳回理由（驳回时必填）</span>
          <input v-model="reason" class="pf-input" maxlength="500" placeholder="例如：答案依据不足">
        </label>
        <div class="review-actions">
          <button
            v-if="question.review_status === 'draft'"
            class="pf-btn pf-btn--primary"
            type="button"
            :disabled="acting"
            @click="review('submit')"
          >
            提交审核
          </button>
          <template v-else>
            <button class="pf-btn pf-btn--primary" type="button" :disabled="acting" @click="review('approve')">
              审核通过
            </button>
            <button class="pf-btn pf-btn--danger" type="button" :disabled="acting" @click="review('reject')">
              驳回
            </button>
          </template>
        </div>
      </div>

      <div class="version-block">
        <h3>版本历史</h3>
        <p v-if="versionsLoading" class="muted">加载中…</p>
        <ol v-else class="version-list">
          <li v-for="version in versions" :key="version.id">
            <div class="version-top">
              <span class="version-no">v{{ version.version_no }}</span>
              <span class="muted">{{ formatDate(version.created_at) }} · {{ version.created_by === "user" ? "用户" : "AI" }}</span>
            </div>
            <p class="version-stem">{{ version.stem }}</p>
          </li>
        </ol>
      </div>
    </template>
  </section>
</template>

<style scoped>
.panel {
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-state {
  margin: 0;
  padding: 40px 24px;
  color: var(--ink-3);
  font-size: 13px;
  text-align: center;
}

.detail-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 18px;
  padding: 20px 22px;
  border-bottom: 1px solid var(--line);
}

.detail-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 17px;
  font-weight: 650;
  line-height: 1.55;
}

.head-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-top: 10px;
}

.meta-text {
  color: var(--ink-3);
  font-size: 12px;
}

.head-actions {
  display: flex;
  flex-shrink: 0;
  gap: 8px;
}

.answer-card,
.options-block,
.knowledge-block,
.review-block,
.version-block {
  padding: 18px 22px;
  border-bottom: 1px solid var(--line);
}

h3 {
  margin: 0 0 10px;
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 650;
}

.answer-text {
  margin: 0;
  color: var(--ink-1);
  font-size: 14px;
  font-weight: 600;
}

.analysis-text {
  margin: 10px 0 0;
  padding: 10px 12px;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  color: var(--ink-2);
  font-size: 13px;
  line-height: 1.7;
}

.muted {
  margin: 0;
  color: var(--ink-4);
  font-size: 12.5px;
}

.option-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.option-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  color: var(--ink-2);
  font-size: 13px;
}

.option-item--correct {
  border-color: #b7e5cd;
  background: #f2fbf7;
}

.option-key {
  font-weight: 700;
  color: var(--ink-3);
}

.correct-flag {
  margin-left: auto;
  color: var(--success-ink);
  font-size: 11.5px;
  font-weight: 600;
}

.knowledge-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.knowledge-tag {
  padding: 3px 9px;
  border-radius: 999px;
  background: var(--brand-soft);
  color: var(--brand);
  font-size: 11.5px;
}

.knowledge-tag em {
  margin-left: 4px;
  font-style: normal;
  opacity: 0.7;
}

.stat-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
  padding: 18px 22px;
  border-bottom: 1px solid var(--line);
}

.stat-card {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.stat-label {
  color: var(--ink-3);
  font-size: 11.5px;
}

.stat-value {
  color: var(--ink-1);
  font-size: 18px;
  font-weight: 700;
}

.review-reason {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-bottom: 10px;
  color: var(--ink-3);
  font-size: 12.5px;
}

.review-actions {
  display: flex;
  gap: 8px;
}

.version-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.version-top {
  display: flex;
  justify-content: space-between;
  gap: 12px;
}

.version-no {
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 700;
}

.version-stem {
  margin: 4px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.6;
}
</style>
