<script setup lang="ts">
import {onMounted, ref} from "vue";
import {useRoute} from "vue-router";
import {describeError} from "../api/http";
import {useRefreshStore} from "../stores/refresh";
import {
  fetchPracticeResult,
  fetchPracticeSessions,
  type PracticeResultData,
  type PracticeSession,
  type PracticeSessionQuery,
  type PracticeStartData,
} from "../api/practice";
import PracticeResultPanel from "../components/practice/PracticeResult.vue";
import PracticeRunner from "../components/practice/PracticeRunner.vue";
import PracticeSetup from "../components/practice/PracticeSetup.vue";
import WrongQuestionPanel from "../components/practice/WrongQuestionPanel.vue";
import ProjectSectionTabs from "../components/projects/ProjectSectionTabs.vue";
import {
  PRACTICE_MODE_LABELS,
  SESSION_STATUS_LABELS,
} from "./practice/practice-rules";

type Phase = "setup" | "running" | "result";

const route = useRoute();
const projectId =
  typeof route.params.projectId === "string" ? route.params.projectId : "";
const sectionTabs = [
  {label: "练习", to: `/projects/${projectId}/practice`},
  {label: "成果", to: `/projects/${projectId}/artifacts`},
];
const refresh = useRefreshStore();
const phase = ref<Phase>("setup");
const startData = ref<PracticeStartData | null>(null);
const result = ref<PracticeResultData | null>(null);
const history = ref<PracticeSession[]>([]);
const loading = ref(false);
const error = ref("");
const wrongRefreshKey = ref(0);

onMounted(loadHistory);

async function loadHistory(): Promise<void> {
  try {
    const query: PracticeSessionQuery = {page: 1, page_size: 10};
    if (projectId !== "") {
      query.project_id = projectId;
    }
    const data = await fetchPracticeSessions(query);
    history.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

function onStarted(data: PracticeStartData): void {
  startData.value = data;
  result.value = null;
  phase.value = "running";
}

async function onFinished(sessionId: string): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    result.value = await fetchPracticeResult(sessionId);
    phase.value = "result";
    wrongRefreshKey.value += 1;
    refresh.invalidate("mastery", "reviews", "reports");
    await loadHistory();
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

async function openSession(id: string): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    result.value = await fetchPracticeResult(id);
    startData.value = null;
    phase.value = "result";
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

function restart(): void {
  phase.value = "setup";
  startData.value = null;
  result.value = null;
}

function formatDate(value: string | null): string {
  if (value === null) return "—";
  return new Date(value).toLocaleString("zh-CN", {hour12: false});
}
</script>

<template>
  <main class="practice-page">
    <div class="practice-container">
      <ProjectSectionTabs v-if="projectId" :items="sectionTabs"/>
      <header class="page-header">
        <div>
          <h1 :class="{'page-title--compact': projectId !== ''}">{{ projectId ? "项目练习" : "练习中心" }}</h1>
          <p>
            从题库抽题练习并即时判分。客观题自动判分；未审核题可用于临时练习，
            但只有已审核题的已完成练习会进入掌握度统计。
          </p>
        </div>
      </header>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
      <p v-if="loading" class="loading-line">正在读取练习结果…</p>

      <PracticeRunner
        v-if="phase === 'running' && startData !== null"
        :data="startData"
        @finished="onFinished"
      />
      <PracticeResultPanel
        v-else-if="phase === 'result' && result !== null"
        :result="result"
        @restart="restart"
      />
      <PracticeSetup v-else :preset-project-id="projectId" @started="onStarted"/>

      <section v-if="phase === 'setup'" class="history-panel">
        <header class="history-head">
          <h2>最近练习</h2>
          <button class="pf-btn pf-btn--ghost" type="button" @click="loadHistory">刷新</button>
        </header>
        <p v-if="history.length === 0" class="history-empty">暂无练习记录。</p>
        <ul v-else class="history-list">
          <li v-for="item in history" :key="item.id">
            <button class="history-item" type="button" @click="openSession(item.id)">
              <span class="history-mode">{{ PRACTICE_MODE_LABELS[item.mode] }}</span>
              <span class="history-meta">
                {{ SESSION_STATUS_LABELS[item.status] }} · {{ item.total_questions }} 题 ·
                答对 {{ item.correct_count }} · {{ formatDate(item.started_at) }}
              </span>
            </button>
          </li>
        </ul>
      </section>

      <WrongQuestionPanel :refresh-key="wrongRefreshKey" :project-id="projectId || undefined"/>
    </div>
  </main>
</template>

<style scoped>
.practice-page {
  min-height: 100%;
  color: var(--ink-1);
}

.practice-container {
  display: flex;
  flex-direction: column;
  gap: 16px;

  width: 100%;
  max-width: var(--page-width-m);
  margin: 0 auto;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 28px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.page-header h1.page-title--compact {
  font-size: 20px;
  letter-spacing: 0;
}

.page-header p {
  max-width: 760px;
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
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

.loading-line {
  margin: 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.history-panel {
  padding: 18px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.history-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.history-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 650;
}

.history-empty {
  margin: 16px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.history-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 12px 0 0;
  padding: 0;
  list-style: none;
}

.history-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  width: 100%;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  text-align: left;
  cursor: pointer;
}

.history-item:hover {
  border-color: var(--line-strong);
}

.history-mode {
  color: var(--ink-1);
  font-size: 12.5px;
  font-weight: 600;
}

.history-meta {
  color: var(--ink-4);
  font-size: 11.5px;
  text-align: right;
}
</style>
