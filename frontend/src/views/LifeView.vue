<script setup lang="ts">
import {confirmAction} from "../lib/confirm";
import {computed, onMounted, ref, watch} from "vue";
import {
  deleteLifeRecord,
  fetchLifeRecords,
  type LifeRecord,
  type LifeRecordType,
} from "../api/life";
import {describeError} from "../api/http";
import LifeConsentPanel from "../components/life/LifeConsentPanel.vue";
import LifeImportDialog from "../components/life/LifeImportDialog.vue";
import LifeRecordFormDialog from "../components/life/LifeRecordFormDialog.vue";
import LifeRecordList from "../components/life/LifeRecordList.vue";
import LoadMoreBar from "../components/ui/LoadMoreBar.vue";
import {LIFE_TYPE_OPTIONS} from "./life/life-rules";

type Tab = LifeRecordType | "consent";

const activeTab = ref<Tab>("sleep");
const recordType = computed<LifeRecordType>(() =>
  activeTab.value === "consent" ? "sleep" : activeTab.value,
);
const from = ref("");
const to = ref("");
const items = ref<LifeRecord[]>([]);
const total = ref(0);
const loading = ref(false);
const loadingMore = ref(false);
const page = ref(1);
const pageSize = 50;
const error = ref("");
const notice = ref("");

const formOpen = ref(false);
const editing = ref<LifeRecord | null>(null);
const importOpen = ref(false);

onMounted(loadRecords);

watch(activeTab, (tab) => {
  notice.value = "";
  if (tab !== "consent") {
    void loadRecords();
  }
});

async function loadRecords(reset = true): Promise<void> {
  loading.value = true;
  error.value = "";
  if (reset) page.value = 1;
  try {
    const data = await fetchLifeRecords({
      type: recordType.value,
      from: from.value || undefined,
      to: to.value || undefined,
      page: page.value,
      page_size: pageSize,
    });
    items.value = reset ? data.items : [...items.value, ...data.items];
    total.value = data.total;
  } catch (err: unknown) {
    error.value = describeError(err);
    if (reset) {
      items.value = [];
      total.value = 0;
    }
  } finally {
    loading.value = false;
  }
}

async function loadMore(): Promise<void> {
  if (loading.value || loadingMore.value || items.value.length >= total.value) return;
  loadingMore.value = true;
  page.value += 1;
  try {
    await loadRecords(false);
  } finally {
    loadingMore.value = false;
  }
}

function openCreate(): void {
  editing.value = null;
  formOpen.value = true;
}

function openEdit(record: LifeRecord): void {
  editing.value = record;
  formOpen.value = true;
}

async function remove(record: LifeRecord): Promise<void> {
  if (!await confirmAction({title: "删除确认", message: "删除后该条生活记录不可恢复，确认删除？", tone: "danger"})) {
    return;
  }
  try {
    await deleteLifeRecord(record.id, record.record_type);
    await loadRecords();
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function onSaved(): Promise<void> {
  notice.value = "已保存";
  await loadRecords();
}

async function onImported(count: number): Promise<void> {
  notice.value = `已导入 ${count} 条`;
  await loadRecords();
}
</script>

<template>
  <main class="life-page">
    <div class="life-container">
      <header class="page-header">
        <div>
          <h1>生活记录</h1>
          <p>
            可选模块：记录睡眠、运动、饮食与体重，并把是否允许 AI 读取的决定权握在自己手里。
            生活数据不参与学习时长统计，也不影响任何核心学习功能。
          </p>
        </div>
      </header>

      <nav class="tabs">
        <button
          v-for="tab in LIFE_TYPE_OPTIONS"
          :key="tab.value"
          class="tab"
          :class="{'tab--active': activeTab === tab.value}"
          type="button"
          @click="activeTab = tab.value"
        >
          {{ tab.label }}
        </button>
        <button
          class="tab"
          :class="{'tab--active': activeTab === 'consent'}"
          type="button"
          @click="activeTab = 'consent'"
        >
          AI 授权
        </button>
      </nav>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
      <p v-if="notice" class="notice-banner">{{ notice }}</p>

      <template v-if="activeTab === 'consent'">
        <LifeConsentPanel/>
      </template>

      <template v-else>
        <section class="toolbar">
          <label class="date-field">
            <span>开始</span>
            <input v-model="from" class="pf-input" type="date" :max="to || undefined">
          </label>
          <label class="date-field">
            <span>结束</span>
            <input v-model="to" class="pf-input" type="date" :min="from || undefined">
          </label>
          <button class="pf-btn pf-btn--ghost" type="button" @click="loadRecords()">应用区间</button>
          <span class="toolbar-hint">留空则默认最近 7 天</span>
          <div class="toolbar-actions">
            <button class="pf-btn pf-btn--ghost" type="button" @click="importOpen = true">批量导入</button>
          </div>
        </section>

        <LifeRecordList
          :items="items"
          :total="total"
          :loading="loading"
          :record-type="recordType"
          @create="openCreate"
          @edit="openEdit"
          @delete="remove"
        />

        <LoadMoreBar
          :loaded="items.length"
          :total="total"
          :loading="loadingMore"
          @load="loadMore"
        />
      </template>
    </div>

    <LifeRecordFormDialog
      :open="formOpen"
      :record-type="recordType"
      :record="editing"
      @close="formOpen = false"
      @saved="onSaved"
    />

    <LifeImportDialog
      :open="importOpen"
      :record-type="recordType"
      @close="importOpen = false"
      @imported="onImported"
    />
  </main>
</template>

<style scoped>
.life-page {
  min-height: 100%;
  color: var(--ink-1);
}

.life-container {
  display: flex;
  flex-direction: column;
  gap: 14px;
  width: 100%;
  max-width: var(--page-width-l);
  margin: 0 auto;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 28px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.page-header p {
  max-width: 820px;
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  padding: 4px;
  border: 1px solid var(--line);
  border-radius: var(--radius-pill);
  background: var(--surface);
  align-self: flex-start;
}

.tab {
  padding: 7px 14px;
  border: none;
  border-radius: var(--radius-pill);
  background: transparent;
  color: var(--ink-3);
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
  transition: background-color 0.18s var(--ease), color 0.18s var(--ease);
}

.tab:hover {
  color: var(--brand);
}

.tab--active {
  background: var(--brand-soft);
  color: var(--brand);
}

.error-banner {
  margin: 0;
  padding: 10px 14px;
  border: 1px solid var(--rose-line-soft);
  border-radius: var(--radius-md);
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.notice-banner {
  margin: 0;
  padding: 10px 14px;
  border: 1px solid #cfe8db;
  border-radius: var(--radius-md);
  background: #eefaf3;
  color: var(--success-ink);
  font-size: 12.5px;
}

.toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 10px;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.date-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.date-field .pf-input {
  width: 160px;
}

.toolbar-hint {
  color: var(--ink-4);
  font-size: 11.5px;
}

.toolbar-actions {
  margin-left: auto;
}
</style>
