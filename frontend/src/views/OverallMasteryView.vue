<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import {RouterLink} from "vue-router";
import {fetchContents, type ContentItem} from "../api/contents";
import {describeError} from "../api/http";
import {
  evaluateOverallMastery,
  fetchOverallMastery,
  fetchOverallMasteryDetail,
  type OverallMasteryDetailData,
  type OverallMasteryItem,
} from "../api/mastery";
import LevelBadge from "../components/mastery/LevelBadge.vue";
import LoadMoreBar from "../components/ui/LoadMoreBar.vue";
import {CONTENT_TYPE_LABELS} from "./contents/contents-rules";
import {
  confidenceLabel,
  formatAssessedAt,
  levelLabel,
  methodLabel,
} from "./mastery/mastery-rules";

const contents = ref<ContentItem[]>([]);
const items = ref<OverallMasteryItem[]>([]);
const total = ref(0);
const selectedContentId = ref("");
const detail = ref<OverallMasteryDetailData | null>(null);
const loading = ref(false);
const loadingMore = ref(false);
const page = ref(1);
const pageSize = 50;
const evaluating = ref(false);
const error = ref("");
const notice = ref("");

const selectedContent = computed(() =>
  contents.value.find((content) => content.id === selectedContentId.value),
);

async function loadDetail(contentId: string): Promise<void> {
  if (!contentId) {
    detail.value = null;
    return;
  }

  try {
    detail.value = await fetchOverallMasteryDetail(contentId);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function loadAll(reset = true): Promise<void> {
  loading.value = true;
  error.value = "";
  if (reset) page.value = 1;

  try {
    const [contentData, listData] = await Promise.all([
      fetchContents({page_size: 100}),
      fetchOverallMastery({page: page.value, page_size: pageSize}),
    ]);

    contents.value = contentData.items;
    items.value = reset ? listData.items : [...items.value, ...listData.items];
    total.value = listData.total;

    if (!selectedContentId.value && items.value.length > 0) {
      selectedContentId.value = items.value[0].content_id;
    }
    await loadDetail(selectedContentId.value);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function loadMore(): Promise<void> {
  if (loading.value || loadingMore.value || items.value.length >= total.value) return;
  loadingMore.value = true;
  page.value += 1;
  try {
    const data = await fetchOverallMastery({page: page.value, page_size: pageSize});
    items.value = [...items.value, ...data.items];
    total.value = data.total;
  } catch (cause: unknown) {
    page.value -= 1;
    error.value = describeError(cause);
  } finally {
    loadingMore.value = false;
  }
}

async function evaluate(): Promise<void> {
  if (!selectedContentId.value || evaluating.value) {
    return;
  }

  evaluating.value = true;
  error.value = "";
  notice.value = "";

  try {
    const item = await evaluateOverallMastery(selectedContentId.value);
    notice.value = `已重算「${item.content_title}」的总体掌握`;
    await loadAll();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    evaluating.value = false;
  }
}

watch(selectedContentId, (contentId) => {
  void loadDetail(contentId);
});

onMounted(() => {
  void loadAll();
});
</script>

<template>
  <main class="overall-page">
    <div class="overall-container">
      <header class="page-header">
        <div>
          <h1>个人总体掌握</h1>
          <p>
            跨项目汇总同一份学习内容的认定等级：每个项目取最近认定，按 90 天半衰期与证据可信度加权，
            不会覆盖任何项目级评价历史。
          </p>
        </div>
      </header>

      <section class="evaluate-bar">
        <label>
          <span>学习内容</span>
          <select v-model="selectedContentId">
            <option value="" disabled>选择要评估的内容</option>
            <option v-for="content in contents" :key="content.id" :value="content.id">
              {{ content.title }}
            </option>
          </select>
        </label>

        <button class="primary-btn" :disabled="evaluating || !selectedContentId" type="button" @click="evaluate">
          {{ evaluating ? "评估中…" : "执行总体评估" }}
        </button>
      </section>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
      <p v-if="notice" class="notice" role="status">{{ notice }}</p>

      <div class="overall-grid" :class="{'overall-grid--empty': items.length === 0}">
        <section class="panel list-panel">
          <header class="panel-head">
            <h2>已计算内容</h2>
            <p>共 {{ total }} 份内容有总体掌握快照。</p>
          </header>

          <p v-if="loading" class="panel-state">加载中…</p>
          <div v-else-if="items.length === 0" class="panel-state empty-mastery">
            <p>还没有总体掌握快照。先在项目掌握度页完成项目级评价，再在这里执行评估。</p>
            <RouterLink class="pf-btn pf-btn--ghost" to="/projects">去项目掌握度</RouterLink>
          </div>

          <ul v-else class="overall-list">
            <li v-for="item in items" :key="item.content_id">
              <button
                :class="['overall-item', {'overall-item--active': item.content_id === selectedContentId}]"
                type="button"
                @click="selectedContentId = item.content_id"
              >
                <span class="item-head">
                  <strong>{{ item.content_title }}</strong>
                  <LevelBadge :level="item.current_level"/>
                </span>
                <span class="item-meta">
                  {{ CONTENT_TYPE_LABELS[item.content_type] }}
                  · 置信度 {{ confidenceLabel(item.confidence) }}
                  · {{ formatAssessedAt(item.evaluated_at) }}
                </span>
              </button>
            </li>
          </ul>

          <LoadMoreBar
            :loaded="items.length"
            :total="total"
            :loading="loadingMore"
            @load="loadMore"
          />
        </section>

        <section v-if="items.length > 0" class="panel detail-panel">
          <header class="panel-head">
            <h2>{{ detail?.current?.content_title ?? selectedContent?.title ?? "评估详情" }}</h2>
            <p v-if="detail?.current">
              当前总体等级 {{ levelLabel(detail.current.current_level) }}
              · {{ methodLabel(detail.current.assessment_method) }}
            </p>
          </header>

          <template v-if="detail">
            <div v-if="detail.current" class="current-card">
              <div class="current-level">
                <LevelBadge :level="detail.current.current_level"/>
                <span>{{ levelLabel(detail.current.current_level) }}</span>
              </div>
              <p class="current-meta">
                置信度 {{ confidenceLabel(detail.current.confidence) }}
                · 评估时间 {{ formatAssessedAt(detail.current.evaluated_at) }}
              </p>
              <p v-if="detail.current.explanation" class="explanation">
                {{ detail.current.explanation }}
              </p>
            </div>
            <p v-else class="panel-state">
              该内容尚未生成总体掌握，点击上方「执行总体评估」生成第一条快照。
            </p>

            <h3 class="history-title">评估历史</h3>
            <p v-if="detail.history.length === 0" class="panel-state">暂无历史评估。</p>
            <ol v-else class="history-list">
              <li v-for="history in detail.history" :key="history.id" class="history-item">
                <div class="history-head">
                  <LevelBadge :level="history.system_level"/>
                  <span>{{ methodLabel(history.assessment_method) }}</span>
                  <time>{{ formatAssessedAt(history.evaluated_at) }}</time>
                </div>
                <p class="history-meta">
                  置信度 {{ confidenceLabel(history.confidence) }}
                  · 证据边界 {{ formatAssessedAt(history.evidence_cutoff_at) }}
                </p>
                <p v-if="history.explanation" class="history-explanation">
                  {{ history.explanation }}
                </p>
              </li>
            </ol>
          </template>

          <p v-else class="panel-state">选择一份内容查看总体掌握详情。</p>
        </section>
      </div>
    </div>
  </main>
</template>

<style scoped>
.overall-page {
  min-height: 100%;
  color: var(--ink-1);
}

.overall-container {
  width: 100%;
  max-width: var(--page-width-m);
  margin: 0 auto;
}

.page-header h1 {
  margin: 0 0 8px;
  font-size: 25px;
  font-weight: 700;
  letter-spacing: -0.4px;
}

.page-header p {
  max-width: 760px;
  margin: 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.8;
}

.evaluate-bar {
  display: flex;
  align-items: flex-end;
  gap: 12px;
  padding: 16px 18px;
  margin: 20px 0 16px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.evaluate-bar label {
  display: flex;
  min-width: 260px;
  flex-direction: column;
  gap: 5px;
  color: var(--ink-2);
  font-size: 12.5px;
}

.evaluate-bar select {
  min-height: 38px;
  padding: 0 10px;
  border: 1px solid var(--line-strong);
  border-radius: 8px;
  background: var(--surface);
  color: var(--ink-1);
  font: inherit;
}

.primary-btn {
  min-height: 38px;
  padding: 0 16px;
  border: 1px solid transparent;
  border-radius: var(--radius-pill);
  background: var(--brand);
  color: #fff;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.primary-btn:disabled {
  cursor: not-allowed;
  opacity: 0.6;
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

.overall-grid {
  display: grid;
  align-items: start;
  gap: 18px;
  grid-template-columns: minmax(280px, 0.85fr) minmax(0, 1.4fr);
}

.overall-grid--empty {
  grid-template-columns: minmax(0, 1fr);
}

.panel {
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.panel-head h2 {
  margin: 0 0 4px;
  font-size: 16px;
  font-weight: 650;
}

.panel-head p {
  margin: 0 0 12px;
  color: var(--ink-3);
  font-size: 12.5px;
}

.panel-state {
  padding: 12px 0;
  margin: 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.empty-mastery p {
  margin: 0;
}

.empty-mastery .pf-btn {
  margin-top: 10px;
  text-decoration: none;
}

.overall-list {
  display: grid;
  gap: 9px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.overall-item {
  display: flex;
  width: 100%;
  flex-direction: column;
  gap: 6px;
  padding: 11px 13px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: #fafbfe;
  text-align: left;
  cursor: pointer;
}

.overall-item--active {
  border-color: var(--brand);
  background: var(--brand-soft);
}

.item-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.item-head strong {
  overflow-wrap: anywhere;
  font-size: 13px;
}

.item-meta {
  color: var(--ink-3);
  font-size: 11.5px;
}

.current-card {
  padding: 14px 16px;
  margin-bottom: 16px;
  border-radius: 10px;
  background: #f8f9fd;
}

.current-level {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  font-weight: 600;
}

.current-meta,
.history-meta {
  margin: 7px 0 0;
  color: var(--ink-3);
  font-size: 12px;
}

.explanation,
.history-explanation {
  margin: 7px 0 0;
  color: var(--ink-2);
  font-size: 12px;
  line-height: 1.7;
}

.history-title {
  margin: 0 0 8px;
  font-size: 13.5px;
  font-weight: 650;
}

.history-list {
  display: grid;
  gap: 10px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.history-item {
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 9px;
}

.history-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: var(--ink-2);
}

.history-head time {
  margin-left: auto;
  color: var(--ink-3);
  font-size: 11.5px;
}

@media (max-width: 820px) {
  .overall-grid {
    grid-template-columns: 1fr;
  }

  .evaluate-bar {
    align-items: stretch;
    flex-direction: column;
  }

  .evaluate-bar label {
    min-width: 0;
  }
}
</style>
