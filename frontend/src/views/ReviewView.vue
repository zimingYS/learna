<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import {useRoute} from "vue-router";

import ReviewToolsPanel from "../components/review/ReviewToolsPanel.vue";
import ProjectSectionTabs from "../components/projects/ProjectSectionTabs.vue";
import LoadMoreBar from "../components/ui/LoadMoreBar.vue";
import {useRefreshStore} from "../stores/refresh";
import {useReviewStore} from "../stores/review";
import {
  dueStatus,
  dueStatusLabel,
  dueStatusTone,
  formatInterval,
  formatNextReview,
  performanceLabel,
  REVIEW_PERFORMANCE_OPTIONS,
  REVIEW_STATUS_LABELS,
  REVIEW_TYPE_LABELS,
  SCOPE_TYPE_LABELS,
} from "./review/review-rules";
import type {ReviewPerformance} from "../api/review";

const route = useRoute();
const store = useReviewStore();
const projectId =
  typeof route.params.projectId === "string" ? route.params.projectId : "";
const sectionTabs = [
  {label: "掌握", to: `/projects/${projectId}/mastery`},
  {label: "复习", to: `/projects/${projectId}/reviews`},
];
const refresh = useRefreshStore();
const tools = ref<InstanceType<typeof ReviewToolsPanel> | null>(null);

// 反馈表单
const formPerformance = ref<ReviewPerformance | null>(null);
const formFeedback = ref("");
const formError = ref("");
const message = ref("");

// 延期表单
const showReschedule = ref(false);
const rescheduleDate = ref("");
const rescheduleReason = ref("");

const filterTab = ref<"today" | "overdue" | "upcoming" | "all">("all");

onMounted(() => {
  store.filterProjectId = projectId;
  void store.loadItems();
});

watch(
  () => refresh.versions.reviews,
  () => {
    void refreshAll();
  },
);

async function refreshAll(): Promise<void> {
  await store.loadItems();
  if (store.selectedId !== "") {
    await store.loadRecords();
  }
}

watch(
  () => store.selectedId,
  () => {
    formPerformance.value = null;
    formFeedback.value = "";
    formError.value = "";
    message.value = "";
    showReschedule.value = false;
  },
);

function setTab(tab: typeof filterTab.value): void {
  filterTab.value = tab;
  store.setFilter(tab, "");
}

async function submitFeedback(): Promise<void> {
  if (formPerformance.value === null) {
    formError.value = "请选择一个反馈";
    return;
  }

  formError.value = "";
  const result = await store.submit(store.selectedId, {
    performance: formPerformance.value,
    user_feedback: formFeedback.value.trim() || undefined,
  });

  if (result.ok) {
    message.value = result.message;
    formPerformance.value = null;
    formFeedback.value = "";
  } else if (result.message !== "") {
    formError.value = result.message;
  }
}

async function onPause(id: string): Promise<void> {
  const r = await store.pause(id);
  if (r.ok) message.value = r.message;
}

async function onResume(id: string): Promise<void> {
  const r = await store.resume(id);
  if (r.ok) message.value = r.message;
}

async function onArchive(id: string): Promise<void> {
  const r = await store.archive(id);
  if (r.ok) message.value = r.message;
}

async function onReschedule(): Promise<void> {
  if (rescheduleDate.value === "") {
    formError.value = "请选择新日期";
    return;
  }
  const r = await store.reschedule(
    store.selectedId,
    new Date(rescheduleDate.value).toISOString(),
    rescheduleReason.value.trim() || undefined,
  );
  if (r.ok) {
    message.value = r.message;
    showReschedule.value = false;
    rescheduleDate.value = "";
    rescheduleReason.value = "";
  } else {
    formError.value = r.message;
  }
}

const filteredItems = computed(() => {
  if (filterTab.value === "all") return store.items;
  const ds = filterTab.value;
  return store.items.filter((item) => {
    const s = dueStatus(item);
    if (ds === "today") return s === "today" || s === "overdue";
    if (ds === "overdue") return s === "overdue";
    return true;
  });
});
</script>

<template>
  <main class="review-page">
    <div class="review-container">
      <ProjectSectionTabs v-if="projectId" :items="sectionTabs"/>
      <header class="page-header">
        <div>
          <h1 :class="{'page-title--compact': projectId !== ''}">{{ projectId ? "项目复习" : "复习中心" }}</h1>
          <p v-if="projectId">当前项目的间隔重复复习队列。完成复习后提交反馈，系统自动计算下次复习时间。</p>
          <p v-else>间隔重复复习队列。完成复习后提交反馈，系统自动计算下次复习时间。</p>
        </div>
        <ReviewToolsPanel
          ref="tools"
          :selected="store.selected"
          :records="store.records"
          :project-id="projectId || undefined"
          @refreshed="refreshAll"
        />
      </header>

      <p v-if="store.error" class="error-banner" role="alert">{{ store.error }}</p>

      <!-- 过滤标签 -->
      <div class="filter-tabs">
        <button
          v-for="tab in [
            {key: 'all', label: '全部'},
            {key: 'today', label: '今日到期'},
            {key: 'overdue', label: '已逾期'},
            {key: 'upcoming', label: '未来复习'},
          ]"
          :key="tab.key"
          class="filter-tab"
          :class="{'filter-tab--active': filterTab === tab.key}"
          type="button"
          @click="setTab(tab.key as 'today' | 'overdue' | 'upcoming' | 'all')"
        >
          {{ tab.label }}
        </button>
      </div>

      <div class="review-body">
        <!-- 左栏：队列列表 -->
        <section class="panel list-panel">
          <header class="panel-head">
            <h2>复习队列</h2>
            <p>{{ filteredItems.length }} 项</p>
          </header>

          <p v-if="store.loading" class="panel-state">加载中…</p>
          <p v-else-if="filteredItems.length === 0" class="panel-state">
            <template v-if="filterTab === 'today'">今天没有到期复习。</template>
            <template v-else-if="filterTab === 'overdue'">没有逾期复习，保持得不错。</template>
            <template v-else-if="filterTab === 'upcoming'">暂无未来的复习安排。</template>
            <template v-else>
              还没有复习项。复习项需要手动新建（右上角「新建复习项」），或在项目内容中把内容加入复习队列后产生。
            </template>
          </p>

          <ul v-else class="item-list">
            <li v-for="item in filteredItems" :key="item.id">
              <button
                class="item-card"
                :class="{'item-card--active': item.id === store.selectedId}"
                type="button"
                @click="store.selectItem(item.id)"
              >
                <div class="item-top">
                  <span class="item-title">{{ item.content_title }}</span>
                  <span
                    class="item-due"
                    :class="`item-due--${dueStatusTone(dueStatus(item))}`"
                  >
                    {{ dueStatusLabel(dueStatus(item)) }}
                  </span>
                </div>
                <div class="item-meta">
                  <span class="item-tag">{{ REVIEW_TYPE_LABELS[item.review_type] ?? item.review_type }}</span>
                  <span class="item-tag">{{ SCOPE_TYPE_LABELS[item.scope_type] ?? item.scope_type }}</span>
                  <span class="item-tag item-tag--status">
                    {{ REVIEW_STATUS_LABELS[item.status] ?? item.status }}
                  </span>
                </div>
                <div class="item-bottom">
                  <span>{{ formatNextReview(item.next_review_at) }}</span>
                  <span>间隔 {{ formatInterval(item.interval_seconds) }}</span>
                  <span>{{ item.record_count }} 次复习</span>
                </div>
              </button>
            </li>
          </ul>

          <LoadMoreBar
            :loaded="store.items.length"
            :total="store.total"
            :loading="store.loadingMore"
            @load="store.loadMore"
          />
        </section>

        <!-- 右栏：详情 + 反馈 -->
        <section v-if="store.selected" class="panel detail-panel">
          <header class="panel-head">
            <h2>{{ store.selected.content_title }}</h2>
            <p>
              {{ REVIEW_TYPE_LABELS[store.selected.review_type] ?? store.selected.review_type }}
              · {{ SCOPE_TYPE_LABELS[store.selected.scope_type] ?? store.selected.scope_type }}
              · {{ REVIEW_STATUS_LABELS[store.selected.status] ?? store.selected.status }}
            </p>
            <router-link
              v-if="projectId && store.selected.project_content_id"
              class="content-link"
              :to="`/projects/${projectId}/contents`"
            >
              查看项目内容
            </router-link>
          </header>

          <!-- 调度状态 -->
          <div class="sched-grid">
            <div class="sched-card">
              <span class="sched-label">下次复习</span>
              <span class="sched-value">{{ formatNextReview(store.selected.next_review_at) }}</span>
            </div>
            <div class="sched-card">
              <span class="sched-label">当前间隔</span>
              <span class="sched-value">{{ formatInterval(store.selected.interval_seconds) }}</span>
            </div>
            <div class="sched-card">
              <span class="sched-label">重复次数</span>
              <span class="sched-value">{{ store.selected.repetition_count }}</span>
            </div>
          </div>

          <!-- 管理操作收进低频区，避免与复习结果按钮争夺注意力 -->
          <details class="manage-block">
            <summary>管理复习项（暂停 / 归档 / 延期）</summary>
            <div class="actions-row">
              <button
                v-if="store.selected.status === 'active'"
                class="action-btn"
                type="button"
                @click="onPause(store.selected.id)"
              >
                暂停
              </button>
              <button
                v-if="store.selected.status === 'paused'"
                class="action-btn"
                type="button"
                @click="onResume(store.selected.id)"
              >
                恢复
              </button>
              <button
                v-if="store.selected.status !== 'disabled'"
                class="action-btn action-btn--danger"
                type="button"
                @click="onArchive(store.selected.id)"
              >
                归档
              </button>
              <button
                v-if="store.selected.status === 'active'"
                class="action-btn"
                type="button"
                @click="showReschedule = !showReschedule"
              >
                延期
              </button>
            </div>

            <!-- 延期表单 -->
            <form v-if="showReschedule" class="reschedule-form" @submit.prevent="onReschedule">
              <label class="field">
                <span>新日期</span>
                <input v-model="rescheduleDate" type="datetime-local" />
              </label>
              <label class="field">
                <span>原因（可选）</span>
                <input v-model="rescheduleReason" maxlength="200" placeholder="例如：最近太忙" />
              </label>
              <button class="submit-btn" type="submit">确认延期</button>
            </form>
          </details>

          <!-- 反馈表单 -->
          <form
            v-if="store.selected.status !== 'disabled'"
            class="feedback-form"
            @submit.prevent="submitFeedback"
          >
            <h3>完成复习</h3>
            <p class="form-hint">选择你这次的回忆程度，系统会据此调整下次复习间隔。</p>

            <div class="perf-grid">
              <label
                v-for="opt in REVIEW_PERFORMANCE_OPTIONS"
                :key="opt.value"
                class="perf-option"
                :class="{
                  'perf-option--active': formPerformance === opt.value,
                  [`perf-option--${opt.value}`]: true,
                }"
              >
                <input v-model="formPerformance" :value="opt.value" type="radio" />
                <span class="perf-label">{{ opt.label }}</span>
                <span class="perf-hint">{{ opt.hint }}</span>
              </label>
            </div>

            <label class="field">
              <span>备注（可选）</span>
              <textarea
                v-model="formFeedback"
                maxlength="500"
                placeholder="例如：公式记住了但推导过程忘了"
                rows="2"
              />
            </label>

            <p v-if="formError" class="form-error" role="alert">{{ formError }}</p>
            <p v-if="message" class="form-ok">{{ message }}</p>

            <button :disabled="store.submitting" class="submit-btn" type="submit">
              {{ store.submitting ? "提交中…" : "提交复习" }}
            </button>
          </form>

          <!-- 复习历史 -->
          <section class="history-section">
            <h3>复习历史（{{ store.recordsTotal }}）</h3>
            <p v-if="store.loadingRecords" class="history-state">加载中…</p>
            <p v-else-if="store.records.length === 0" class="history-state">还没有复习记录</p>
            <ol v-else class="history-list">
              <li v-for="record in store.records" :key="record.id" class="history-item">
                <div class="history-line">
                  <time>{{ new Date(record.reviewed_at).toLocaleString("zh-CN") }}</time>
                  <span class="history-perf" :class="`history-perf--${record.performance}`">
                    {{ performanceLabel(record.performance) }}
                  </span>
                </div>
                <p v-if="record.user_feedback" class="history-feedback">{{ record.user_feedback }}</p>
              </li>
            </ol>
          </section>
        </section>

        <section v-else class="panel detail-panel empty-detail">
          <template v-if="store.items.length === 0">
            <h2>还没有复习项</h2>
            <p v-if="projectId">
              当前项目还没有复习项。可以手动新建，或先在项目内容中把内容加入复习队列。
            </p>
            <p v-else>
              复习项需要手动新建，或在项目内容中把内容加入复习队列后产生。
            </p>
            <div class="empty-actions">
              <button class="pf-btn pf-btn--primary" type="button" @click="tools?.openCreate()">
                新建复习项
              </button>
              <RouterLink
                class="pf-btn pf-btn--ghost"
                :to="projectId ? `/projects/${projectId}/contents` : '/knowledge'"
              >
                去添加内容
              </RouterLink>
            </div>
          </template>
          <template v-else>
            <h2>选择复习项</h2>
            <p>从左侧选择一项，查看调度状态并提交反馈。</p>
          </template>
        </section>
      </div>
    </div>
  </main>
</template>

<style scoped>
.review-page {
  min-height: 100%;
  padding: 26px 30px 48px;
  background: var(--canvas-grad);
}

.review-container {
  max-width: var(--page-width-m);
  margin: 0 auto;
}

.page-header {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 18px;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 22px;
  font-weight: 700;
}

.page-header h1.page-title--compact {
  font-size: 20px;
}

.page-header p {
  max-width: 720px;
  margin: 6px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.error-banner {
  padding: 11px 14px;
  margin: 0 0 16px;
  border: 1px solid var(--rose-line);
  border-radius: var(--radius-sm);
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 13px;
}

.filter-tabs {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

.filter-tab {
  padding: 6px 16px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  background: var(--surface);
  color: var(--ink-2);
  font-size: 13px;
  cursor: pointer;
  transition: border-color 0.18s var(--ease), background 0.18s var(--ease);
}

.filter-tab--active {
  border-color: var(--brand);
  background: var(--brand-soft);
  color: var(--brand-strong);
  font-weight: 600;
}

.review-body {
  display: grid;
  align-items: start;
  gap: 16px;
  grid-template-columns: minmax(0, 380px) minmax(0, 1fr);
}

.panel {
  padding: 18px 20px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 15px;
  font-weight: 700;
}

.panel-head p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12px;
}

.panel-state {
  margin: 16px 0 0;
  color: var(--ink-3);
  font-size: 13px;
}

.empty-detail {
  margin: 0;
  padding: 34px 24px;
  text-align: center;
}

.empty-detail h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 650;
}

.empty-detail p {
  max-width: 52ch;
  margin: 8px auto 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.empty-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
  margin-top: 14px;
}

.empty-actions .pf-btn {
  text-decoration: none;
}

.content-link {
  display: inline-block;
  margin-top: 6px;
  color: var(--brand-strong);
  font-size: 12px;
  font-weight: 600;
  text-decoration: none;
}

.content-link:hover {
  text-decoration: underline;
}

.item-list {
  display: grid;
  gap: 8px;
  margin: 14px 0 0;
  padding: 0;
  list-style: none;
}

.item-card {
  display: grid;
  gap: 6px;
  width: 100%;
  padding: 11px 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-sm);
  background: var(--surface-muted);
  color: inherit;
  text-align: left;
  cursor: pointer;
  transition: border-color 0.18s var(--ease), background 0.18s var(--ease);
}

.item-card:hover {
  border-color: var(--line-strong);
  background: var(--surface);
}

.item-card--active {
  border-color: var(--brand);
  background: var(--brand-soft);
}

.item-top {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
}

.item-title {
  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.item-due {
  padding: 1px 8px;
  border-radius: var(--radius-pill);
  font-size: 11px;
  font-weight: 600;
  white-space: nowrap;
}

.item-due--danger {
  background: var(--rose-soft);
  color: var(--rose-ink);
}

.item-due--warning {
  background: var(--amber-soft);
  color: var(--amber-ink);
}

.item-due--primary {
  background: var(--brand-soft);
  color: var(--brand-strong);
}

.item-due--neutral {
  background: var(--slate-soft);
  color: var(--ink-3);
}

.item-meta {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.item-tag {
  padding: 1px 7px;
  border-radius: var(--radius-pill);
  background: var(--slate-soft);
  color: var(--ink-3);
  font-size: 11px;
}

.item-tag--status {
  background: var(--surface);
}

.item-bottom {
  display: flex;
  gap: 12px;
  color: var(--ink-4);
  font-size: 11.5px;
}

.sched-grid {
  display: grid;
  gap: 10px;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  margin: 16px 0 0;
}

.sched-card {
  display: grid;
  gap: 4px;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.sched-label {
  color: var(--ink-3);
  font-size: 11.5px;
}

.sched-value {
  color: var(--ink-1);
  font-size: 15px;
  font-weight: 700;
}

.manage-block {
  margin-top: 12px;
  padding-top: 10px;
  border-top: 1px solid var(--line);
}

.manage-block > summary {
  color: var(--ink-3);
  font-size: 12px;
  cursor: pointer;
  list-style: none;
}

.manage-block > summary::-webkit-details-marker {
  display: none;
}

.manage-block > summary::before {
  content: "▸";
  margin-right: 6px;
  color: var(--ink-4);
}

.manage-block[open] > summary::before {
  content: "▾";
}

.actions-row {
  display: flex;
  gap: 8px;
  margin: 14px 0 0;
  flex-wrap: wrap;
}

.action-btn {
  padding: 5px 14px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  background: var(--surface-muted);
  color: var(--ink-2);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.18s var(--ease);
}

.action-btn:hover {
  background: var(--surface);
}

.action-btn--danger {
  border-color: var(--rose-line);
  color: var(--rose-ink);
}

.reschedule-form {
  margin: 12px 0 0;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  display: grid;
  gap: 10px;
}

.feedback-form {
  margin: 18px 0 0;
  padding: 16px 18px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-md);
  background: var(--surface);
}

.feedback-form h3 {
  margin: 0;
  color: var(--ink-1);
  font-size: 14px;
  font-weight: 700;
}

.form-hint {
  margin: 5px 0 12px;
  color: var(--ink-3);
  font-size: 12px;
}

.perf-grid {
  display: grid;
  gap: 8px;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  margin-bottom: 12px;
}

.perf-option {
  display: grid;
  gap: 2px;
  padding: 10px 8px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  text-align: center;
  cursor: pointer;
  transition: border-color 0.18s var(--ease), background 0.18s var(--ease);
}

.perf-option input {
  display: none;
}

.perf-option--active {
  border-color: var(--brand);
  background: var(--brand-soft);
}

.perf-option--active.perf-option--again {
  border-color: #e74c3c;
  background: #fde8e8;
}

.perf-option--active.perf-option--hard {
  border-color: #e67e22;
  background: #fef3e2;
}

.perf-option--active.perf-option--good {
  border-color: #27ae60;
  background: #e8f8f0;
}

.perf-option--active.perf-option--easy {
  border-color: #2980b9;
  background: #e3f0fa;
}

.perf-label {
  font-size: 13px;
  font-weight: 700;
  color: var(--ink-1);
}

.perf-hint {
  font-size: 10.5px;
  color: var(--ink-4);
}

.field {
  display: grid;
  gap: 5px;
  margin-bottom: 12px;
}

.field span {
  color: var(--ink-3);
  font-size: 12px;
}

.field textarea,
.field input {
  padding: 9px 11px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-sm);
  background: var(--surface-muted);
  color: var(--ink-1);
  font-family: inherit;
  font-size: 13px;
  line-height: 1.6;
  resize: vertical;
}

.form-error {
  margin: 0 0 10px;
  color: var(--rose-ink);
  font-size: 12.5px;
}

.form-ok {
  margin: 0 0 10px;
  color: var(--green-ink);
  font-size: 12.5px;
}

.submit-btn {
  padding: 8px 16px;
  border: 1px solid var(--brand);
  border-radius: var(--radius-pill);
  background: var(--brand);
  color: #fff;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.18s var(--ease);
}

.submit-btn:hover:not(:disabled) {
  background: var(--brand-strong);
}

.submit-btn:disabled {
  opacity: 0.65;
  cursor: default;
}

.history-section {
  margin: 18px 0 0;
}

.history-section h3 {
  margin: 0;
  color: var(--ink-1);
  font-size: 14px;
  font-weight: 700;
}

.history-state {
  margin: 10px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.history-list {
  display: grid;
  gap: 8px;
  margin: 10px 0 0;
  padding: 0;
  list-style: none;
}

.history-item {
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-sm);
  background: var(--surface-muted);
}

.history-line {
  display: flex;
  align-items: center;
  gap: 10px;
  color: var(--ink-3);
  font-size: 12px;
}

.history-perf {
  padding: 1px 8px;
  border-radius: var(--radius-pill);
  font-size: 11px;
  font-weight: 600;
}

.history-perf--again {
  background: #fde8e8;
  color: #c0392b;
}

.history-perf--hard {
  background: #fef3e2;
  color: #d35400;
}

.history-perf--good {
  background: #e8f8f0;
  color: #27ae60;
}

.history-perf--easy {
  background: #e3f0fa;
  color: #2980b9;
}

.history-feedback {
  margin: 6px 0 0;
  color: var(--ink-2);
  font-size: 12.5px;
  line-height: 1.5;
}

@media (max-width: 960px) {
  .review-page {
    padding: 20px 16px 40px;
  }

  .review-body {
    grid-template-columns: minmax(0, 1fr);
  }

  .sched-grid {
    grid-template-columns: minmax(0, 1fr);
  }

  .perf-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
