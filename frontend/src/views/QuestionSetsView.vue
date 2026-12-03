<script setup lang="ts">
import {confirmAction} from "../lib/confirm";
import {computed, onMounted, ref} from "vue";
import {describeError} from "../api/http";
import {
  createQuestionSet,
  deleteQuestionSet,
  fetchQuestionSet,
  fetchQuestions,
  fetchQuestionSets,
  type QuestionSetDetail,
  type QuestionSetSummary,
  type QuestionSummary,
} from "../api/question";
import LoadMoreBar from "../components/ui/LoadMoreBar.vue";
import {QUESTION_TYPE_LABELS} from "./question/question-rules";

const sets = ref<QuestionSetSummary[]>([]);
const setsTotal = ref(0);
const setsPage = ref(1);
const setsPageSize = 50;
const loadingMore = ref(false);
const questions = ref<QuestionSummary[]>([]);
const selectedSet = ref<QuestionSetDetail | null>(null);
const title = ref("");
const description = ref("");
const selectedIds = ref<string[]>([]);
const loading = ref(false);
const error = ref("");
const notice = ref("");

const selectedCount = computed(() => selectedIds.value.length);

onMounted(() => {
  void load();
});

async function load(reset = true): Promise<void> {
  loading.value = true;
  error.value = "";
  if (reset) setsPage.value = 1;

  try {
    const [setData, questionData] = await Promise.all([
      fetchQuestionSets({page: setsPage.value, page_size: setsPageSize}),
      fetchQuestions({page: 1, page_size: 100}),
    ]);
    sets.value = reset ? setData.items : [...sets.value, ...setData.items];
    setsTotal.value = setData.total;
    questions.value = questionData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function loadMore(): Promise<void> {
  if (loading.value || loadingMore.value || sets.value.length >= setsTotal.value) return;
  loadingMore.value = true;
  setsPage.value += 1;
  try {
    const data = await fetchQuestionSets({page: setsPage.value, page_size: setsPageSize});
    sets.value = [...sets.value, ...data.items];
    setsTotal.value = data.total;
  } catch (cause: unknown) {
    setsPage.value -= 1;
    error.value = describeError(cause);
  } finally {
    loadingMore.value = false;
  }
}

async function submit(): Promise<void> {
  if (title.value.trim() === "") {
    error.value = "请填写题组标题";
    return;
  }
  if (selectedIds.value.length === 0) {
    error.value = "请至少选择 1 道题";
    return;
  }

  loading.value = true;
  error.value = "";
  notice.value = "";

  try {
    const created = await createQuestionSet({
      title: title.value.trim(),
      description: description.value.trim() || undefined,
      question_ids: selectedIds.value,
    });
    notice.value = `题组「${created.title}」已创建`;
    title.value = "";
    description.value = "";
    selectedIds.value = [];
    await load();
    selectedSet.value = created;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function view(id: string): Promise<void> {
  try {
    selectedSet.value = await fetchQuestionSet(id);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function remove(item: QuestionSetSummary): Promise<void> {
  if (!await confirmAction({title: "删除确认", message: `删除题组「${item.title}」？成员关联会一并删除，历史练习保留。`, tone: "danger"})) {
    return;
  }

  try {
    await deleteQuestionSet(item.id);
    if (selectedSet.value?.id === item.id) {
      selectedSet.value = null;
    }
    notice.value = "题组已删除";
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

function toggleQuestion(id: string): void {
  selectedIds.value = selectedIds.value.includes(id)
    ? selectedIds.value.filter((value) => value !== id)
    : [...selectedIds.value, id];
}
</script>

<template>
  <main class="sets-page">
    <div class="sets-container">
      <header class="page-header">
        <div>
          <h1>题组</h1>
          <p>题组是一份有序试卷，可按顺序练习或用于限时测试；错题本仍由错题页动态生成。</p>
        </div>
        <button class="ghost-btn" :disabled="loading" type="button" @click="load()">刷新</button>
      </header>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
      <p v-if="notice" class="notice" role="status">{{ notice }}</p>

      <div class="sets-grid">
        <section class="panel">
          <h2>新建题组</h2>
          <label class="field">
            <span>标题</span>
            <input v-model="title" maxlength="160" placeholder="例如：高数期末模拟卷"/>
          </label>
          <label class="field">
            <span>描述（可空）</span>
            <textarea v-model="description" maxlength="5000" rows="2"/>
          </label>

          <div class="picker-head">
            <span>选择题目（按勾选顺序加入）</span>
            <small>已选 {{ selectedCount }} 题</small>
          </div>
          <p v-if="questions.length === 0" class="empty">题库为空，请先到「题库」创建题目。</p>
          <ul v-else class="question-picker">
            <li v-for="question in questions" :key="question.id">
              <label class="picker-item">
                <input
                  :checked="selectedIds.includes(question.id)"
                  type="checkbox"
                  @change="toggleQuestion(question.id)"
                >
                <span class="picker-type">{{ QUESTION_TYPE_LABELS[question.question_type] }}</span>
                <span class="picker-stem">{{ question.stem }}</span>
              </label>
            </li>
          </ul>

          <button class="primary-btn" :disabled="loading" type="button" @click="submit">
            {{ loading ? "保存中…" : "创建题组" }}
          </button>
        </section>

        <section class="panel">
          <h2>已有题组</h2>
          <p v-if="sets.length === 0" class="empty">还没有题组。</p>
          <ul v-else class="set-list">
            <li v-for="item in sets" :key="item.id" class="set-item">
              <button class="set-main" type="button" @click="view(item.id)">
                <strong>{{ item.title }}</strong>
                <span>{{ item.item_count }} 题 · {{ item.description || "无描述" }}</span>
              </button>
              <button class="danger-link" type="button" @click="remove(item)">删除</button>
            </li>
          </ul>

          <LoadMoreBar
            :loaded="sets.length"
            :total="setsTotal"
            :loading="loadingMore"
            @load="loadMore"
          />

          <template v-if="selectedSet">
            <h3 class="detail-title">{{ selectedSet.title }} · 题目顺序</h3>
            <p v-if="selectedSet.description" class="detail-desc">{{ selectedSet.description }}</p>
            <ol class="item-list">
              <li v-for="item in selectedSet.items" :key="item.question_id">
                <span>{{ QUESTION_TYPE_LABELS[item.question_type] }}</span>
                <p>{{ item.stem }}</p>
              </li>
            </ol>
          </template>
        </section>
      </div>
    </div>
  </main>
</template>

<style scoped>
.sets-page {
  min-height: 100%;
  color: var(--ink-1);
}

.sets-container {
  width: 100%;
  max-width: var(--page-width-m);
  margin: 0 auto;
}

.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 18px;
}

.page-header h1 {
  margin: 0 0 6px;
  font-size: 25px;
  font-weight: 700;
}

.page-header p {
  margin: 0;
  color: var(--ink-3);
  font-size: 13px;
}

.sets-grid {
  display: grid;
  align-items: start;
  gap: 18px;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
}

.panel {
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.panel h2 {
  margin: 0 0 12px;
  font-size: 16px;
  font-weight: 650;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin-bottom: 10px;
  color: var(--ink-2);
  font-size: 12.5px;
}

.field input,
.field textarea {
  padding: 9px 10px;
  border: 1px solid var(--line-strong);
  border-radius: 8px;
  color: var(--ink-1);
  font: inherit;
}

.picker-head {
  display: flex;
  justify-content: space-between;
  margin: 14px 0 8px;
  color: var(--ink-2);
  font-size: 12.5px;
}

.picker-head small {
  color: var(--ink-3);
}

.question-picker {
  display: flex;
  max-height: 320px;
  flex-direction: column;
  gap: 6px;
  padding: 0;
  margin: 0 0 14px;
  overflow: auto;
  list-style: none;
}

.picker-item {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  font-size: 12.5px;
}

.picker-type {
  flex-shrink: 0;
  color: var(--brand);
}

.picker-stem {
  overflow-wrap: anywhere;
}

.set-list,
.item-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 0;
  margin: 0 0 16px;
  list-style: none;
}

.set-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 9px;
}

.set-main {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 3px;
  border: 0;
  background: transparent;
  color: var(--ink-1);
  text-align: left;
  cursor: pointer;
}

.set-main span {
  color: var(--ink-3);
  font-size: 11.5px;
}

.danger-link {
  border: 0;
  background: transparent;
  color: var(--rose-ink);
  font-size: 12px;
  cursor: pointer;
}

.detail-title {
  padding-top: 14px;
  margin: 0 0 8px;
  border-top: 1px dashed var(--line);
  font-size: 14px;
}

.detail-desc {
  color: var(--ink-3);
  font-size: 12.5px;
}

.item-list li {
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 8px;
}

.item-list li span {
  color: var(--brand);
  font-size: 11.5px;
}

.item-list li p {
  margin: 5px 0 0;
  font-size: 12.5px;
}

.empty {
  color: var(--ink-3);
  font-size: 12.5px;
}

.error-banner,
.notice {
  padding: 10px 14px;
  margin: 0 0 14px;
  border-radius: 10px;
  font-size: 13px;
}

.error-banner {
  border: 1px solid var(--rose-line);
  background: var(--rose-soft);
  color: var(--rose-ink);
}

.notice {
  border: 1px solid var(--success-line);
  background: var(--success-soft);
  color: var(--success-ink);
}

.ghost-btn,
.primary-btn {
  min-height: 36px;
  padding: 0 14px;
  border-radius: var(--radius-pill);
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}

.ghost-btn {
  border: 1px solid var(--line-strong);
  background: var(--surface);
  color: var(--ink-2);
}

.primary-btn {
  border: 1px solid transparent;
  background: var(--brand);
  color: #fff;
}

@media (max-width: 860px) {
  .sets-grid {
    grid-template-columns: 1fr;
  }
}
</style>
