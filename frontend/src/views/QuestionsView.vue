<script setup lang="ts">
import {onMounted, ref} from "vue";
import {useRoute} from "vue-router";
import {describeError} from "../api/http";
import type {QuestionGenerationData} from "../api/ai";
import {
  fetchQuestion,
  fetchQuestions,
  type QuestionDetail,
  type QuestionReviewStatus,
  type QuestionSummary,
  type QuestionType,
} from "../api/question";
import QuestionAiGenerateDialog from "../components/question/QuestionAiGenerateDialog.vue";
import QuestionDetailPanel from "../components/question/QuestionDetailPanel.vue";
import QuestionFormDialog from "../components/question/QuestionFormDialog.vue";
import QuestionListPanel from "../components/question/QuestionListPanel.vue";
import LoadMoreBar from "../components/ui/LoadMoreBar.vue";
import {PHASE1_QUESTION_TYPES, REVIEW_STATUS_LABELS} from "./question/question-rules";

const route = useRoute();
const items = ref<QuestionSummary[]>([]);
const total = ref(0);
const loading = ref(false);
const loadingMore = ref(false);
const page = ref(1);
const pageSize = 50;
const error = ref("");

const selectedId = ref<string | null>(null);
const selected = ref<QuestionDetail | null>(null);
const detailLoading = ref(false);

const keyword = ref("");
const typeFilter = ref<QuestionType | "">("");
const statusFilter = ref<QuestionReviewStatus | "">("");
const includeArchived = ref(false);

const formOpen = ref(false);
const editing = ref<QuestionDetail | null>(null);

const aiOpen = ref(false);
const notice = ref("");

onMounted(() => {
  const q = route.query.q;
  if (typeof q === "string" && q.trim() !== "") {
    keyword.value = q.trim();
  }
  void loadList();
});

async function loadList(reset = true): Promise<void> {
  loading.value = true;
  error.value = "";
  if (reset) page.value = 1;
  try {
    const data = await fetchQuestions({
      page: page.value,
      page_size: pageSize,
      question_type: typeFilter.value === "" ? undefined : typeFilter.value,
      review_status: statusFilter.value === "" ? undefined : statusFilter.value,
      keyword: keyword.value.trim() || undefined,
      include_archived: includeArchived.value,
    });
    items.value = reset ? data.items : [...items.value, ...data.items];
    total.value = data.total;

    // 主从布局默认选中第一条，避免右侧长期停留在“请选择”的大块空白。
    if (data.items.length > 0 && !items.value.some((item) => item.id === selectedId.value)) {
      await select(items.value[0].id);
    } else if (items.value.length === 0) {
      selectedId.value = null;
      selected.value = null;
    }
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

async function loadMore(): Promise<void> {
  if (loading.value || loadingMore.value || items.value.length >= total.value) return;
  loadingMore.value = true;
  page.value += 1;
  try {
    await loadList(false);
  } finally {
    loadingMore.value = false;
  }
}

async function select(id: string): Promise<void> {
  selectedId.value = id;
  await loadDetail(id);
}

async function loadDetail(id: string): Promise<void> {
  detailLoading.value = true;
  try {
    selected.value = await fetchQuestion(id);
  } catch (err: unknown) {
    error.value = describeError(err);
    selected.value = null;
  } finally {
    detailLoading.value = false;
  }
}

function openCreate(): void {
  editing.value = null;
  formOpen.value = true;
}

function openEdit(): void {
  editing.value = selected.value;
  formOpen.value = true;
}

async function onSaved(): Promise<void> {
  formOpen.value = false;
  await loadList();
  if (selectedId.value !== null) {
    await loadDetail(selectedId.value);
  }
}

async function onChanged(): Promise<void> {
  await loadList();
  if (selectedId.value !== null) {
    await loadDetail(selectedId.value);
  }
}

async function onAiGenerated(data: QuestionGenerationData): Promise<void> {
  aiOpen.value = false;
  notice.value = `已生成 ${data.items.length} 道候选题目，处于待审核状态；逐题确认后才会进入正式统计。`;
  await loadList();
  const first = data.items[0];
  if (first) {
    await select(first.id);
  }
}

async function applyFilters(): Promise<void> {
  await loadList();
}

function clearFilters(): void {
  keyword.value = "";
  typeFilter.value = "";
  statusFilter.value = "";
  includeArchived.value = false;
  void loadList();
}
</script>

<template>
  <main class="questions-page">
    <div class="questions-container">
      <header class="page-header">
        <div>
          <h1>题库</h1>
          <p>
            录入、审核与维护知识点题目，覆盖单选、多选、判断、填空、简答、计算、编程、论述与翻译九类题型。
            只有已审核题会进入随机与专项练习的正式抽题范围，未审核题仍可用于自定义临时练习，但不计入掌握度统计。
          </p>
        </div>
        <button class="pf-btn pf-btn--ghost" type="button" @click="aiOpen = true">
          AI 生成题
        </button>
      </header>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
      <p v-if="notice" class="notice" role="status">{{ notice }}</p>

      <section class="filter-bar">
        <input
          v-model="keyword"
          class="pf-input filter-keyword"
          placeholder="搜索题干"
          maxlength="100"
          @keyup.enter="applyFilters"
        >
        <select v-model="typeFilter" class="pf-input filter-select">
          <option value="">全部题型</option>
          <option v-for="item in PHASE1_QUESTION_TYPES" :key="item.value" :value="item.value">
            {{ item.label }}
          </option>
        </select>
        <select v-model="statusFilter" class="pf-input filter-select">
          <option value="">全部状态</option>
          <option v-for="(label, value) in REVIEW_STATUS_LABELS" :key="value" :value="value">
            {{ label }}
          </option>
        </select>
        <label class="include-archived">
          <input v-model="includeArchived" type="checkbox">
          含归档
        </label>
        <button class="pf-btn pf-btn--ghost" type="button" @click="applyFilters">筛选</button>
        <button class="pf-btn pf-btn--ghost" type="button" @click="clearFilters">重置</button>
      </section>

      <div class="questions-body">
        <QuestionListPanel
          :items="items"
          :total="total"
          :loading="loading"
          :selected-id="selectedId"
          @select="select"
          @create="openCreate"
        />
        <QuestionDetailPanel
          :question="selected"
          :loading="detailLoading"
          @edit="openEdit"
          @changed="onChanged"
        />
      </div>

      <LoadMoreBar
        :loaded="items.length"
        :total="total"
        :loading="loadingMore"
        @load="loadMore"
      />
    </div>

    <QuestionFormDialog
      :open="formOpen"
      :question="editing"
      @close="formOpen = false"
      @saved="onSaved"
    />

    <QuestionAiGenerateDialog
      :open="aiOpen"
      @close="aiOpen = false"
      @saved="onAiGenerated"
    />
  </main>
</template>

<style scoped>
.questions-page {
  min-height: 100%;
  color: var(--ink-1);
}

.questions-container {
  width: 100%;
  max-width: var(--page-width-l);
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
  margin: 0;
  color: var(--ink-1);
  font-size: 28px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.page-header p {
  max-width: 760px;
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.error-banner {
  margin: 0 0 14px;
  padding: 10px 14px;
  border: 1px solid var(--rose-line-soft);
  border-radius: var(--radius-md);
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.notice {
  margin: 0 0 14px;
  padding: 10px 14px;
  border: 1px solid var(--success-line);
  border-radius: var(--radius-md);
  background: var(--success-soft);
  color: var(--success-ink);
  font-size: 12.5px;
}

.filter-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-bottom: 14px;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.filter-keyword {
  flex: 1;
  min-width: 180px;
}

.filter-select {
  width: 140px;
}

.include-archived {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: var(--ink-3);
  font-size: 12.5px;
  white-space: nowrap;
}

.questions-body {
  display: grid;
  grid-template-columns: minmax(300px, 0.95fr) minmax(0, 1.45fr);
  gap: 16px;
  align-items: start;
}

@media (max-width: 900px) {
  .questions-body {
    grid-template-columns: 1fr;
  }
}
</style>
