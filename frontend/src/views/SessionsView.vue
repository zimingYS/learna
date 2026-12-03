<script setup lang="ts">
import {confirmAction} from "../lib/confirm";
import {onMounted, ref} from "vue";
import {useRoute, useRouter} from "vue-router";
import type {SessionDetailItem} from "../api/sessions";
import {describeError} from "../api/http";
import {linkActivitySession} from "../api/schedule";
import EvidencePanel from "../components/sessions/EvidencePanel.vue";
import SessionContentEditor from "../components/sessions/SessionContentEditor.vue";
import SessionDetailPanel from "../components/sessions/SessionDetailPanel.vue";
import SessionFormDialog from "../components/sessions/SessionFormDialog.vue";
import SessionListPanel from "../components/sessions/SessionListPanel.vue";
import SessionProjectEditor from "../components/sessions/SessionProjectEditor.vue";
import SessionTaskEditor from "../components/sessions/SessionTaskEditor.vue";
import SessionTimerPanel from "../components/sessions/SessionTimerPanel.vue";
import {useSessionsStore, type TimerSnapshot} from "../stores/sessions";
import {useRefreshStore} from "../stores/refresh";
import {
  parseSessionStartQuery,
  type SessionPreset,
  type SessionStartContext,
} from "./sessions/session-start";

const route = useRoute();
const router = useRouter();
const store = useSessionsStore();
const refresh = useRefreshStore();
const projectId =
  typeof route.params.projectId === "string" ? route.params.projectId : "";

const formOpen = ref(false);
const editing = ref<SessionDetailItem | null>(null);
const preset = ref<SessionPreset | null>(null);
const startContext = ref<SessionStartContext | null>(null);
const notice = ref("");
const linkError = ref("");
const restoredTimerDraft = ref(false);

function openCreate(): void {
  editing.value = null;
  preset.value = null;
  startContext.value = null;
  notice.value = "";
  linkError.value = "";
  formOpen.value = true;
}

function openEdit(): void {
  editing.value = store.selected;
  preset.value = null;
  startContext.value = null;
  notice.value = "";
  linkError.value = "";
  formOpen.value = true;
}

/** 计时结束后把区间带进表单：用户还能补标题与描述，再一次性提交 */
function openFromTimer(snapshot: TimerSnapshot): void {
  editing.value = null;
  preset.value = {...snapshot, source: "timer"};
  startContext.value = null;
  notice.value = "";
  linkError.value = "";
  formOpen.value = true;
}

async function openItem(id: string): Promise<void> {
  await store.select(id);
}

function keepTimerDraft(): void {
  restoredTimerDraft.value = false;
}

function finishTimerDraft(): void {
  const snapshot = store.timerSnapshot();
  if (snapshot) {
    openFromTimer(snapshot);
  }
  restoredTimerDraft.value = false;
}

function discardTimerDraft(): void {
  store.resetTimer();
  restoredTimerDraft.value = false;
}

async function onSaved(id: string): Promise<void> {
  const activityId = startContext.value?.scheduledActivityId ?? "";

  if (activityId === "") {
    notice.value = "学习记录已保存。";
    return;
  }

  try {
    await linkActivitySession(activityId, id);
    refresh.invalidate("plans", "sessions", "reports");
    notice.value = "学习记录已保存，并关联到今日计划。";
  } catch (err: unknown) {
    linkError.value = describeError(err);
  } finally {
    startContext.value = null;
  }
}

async function remove(id: string): Promise<void> {
  const confirmed = await confirmAction({title: "删除确认", message: "删除后这次学习活动会从列表与统计中消失，但归因数据与证据保留（软删除）。确定删除？", tone: "danger"});

  if (!confirmed) {
    return;
  }

  await store.remove(id);
}

onMounted(async () => {
  startContext.value = parseSessionStartQuery(route.query);
  restoredTimerDraft.value = store.timerStarted && route.query.create !== "1";
  const scopedProject = startContext.value.projectId || projectId;

  if (scopedProject !== "") {
    await store.setProject(scopedProject);
  } else {
    await store.load();
  }
  await Promise.all([store.loadOptions(), store.loadEvidence()]);

  if (route.query.create === "1") {
    editing.value = null;
    preset.value = {...startContext.value};
    formOpen.value = true;

    const nextQuery = {...route.query};
    delete nextQuery.create;
    await router.replace({query: nextQuery});
  }
});
</script>

<template>
  <main class="sessions-page">
    <div class="sessions-container">
      <header class="page-header">
        <div>
          <h1>学习记录</h1>
          <p>
            记录已经发生的一段学习：时间区间、有效时长、归因到哪些项目与内容。
            这里不排计划——计划在「今日计划」，记录只写事实。
          </p>
        </div>
      </header>

      <section v-if="restoredTimerDraft" class="draft-banner" role="status">
        <div>
          <strong>检测到未提交的计时草稿</strong>
          <p>
            草稿只保存在本机。若页面曾关闭，当前时长会包含离开期间的时间，请核对后再保存。
          </p>
        </div>
        <div class="draft-actions">
          <button class="pf-btn pf-btn--ghost" type="button" @click="keepTimerDraft">
            继续计时
          </button>
          <button class="pf-btn pf-btn--primary" type="button" @click="finishTimerDraft">
            结束并核对
          </button>
          <button class="pf-btn pf-btn--ghost" type="button" @click="discardTimerDraft">
            丢弃草稿
          </button>
        </div>
      </section>

      <p v-if="store.error" class="error-banner" role="alert">{{ store.error }}</p>
      <p v-if="linkError" class="error-banner" role="alert">{{ linkError }}</p>
      <p v-if="notice" class="notice-banner" role="status">{{ notice }}</p>

      <div class="sessions-body">
        <article class="column-card">
          <SessionListPanel @create="openCreate" @open="openItem"/>
        </article>

        <div class="detail-column">
          <SessionTimerPanel @finish="openFromTimer"/>

          <p v-if="store.detailLoading" class="loading-hint">加载详情…</p>

          <SessionDetailPanel
            v-if="store.selected"
            @edit="openEdit"
            @remove="remove"
          />

          <template v-if="store.selected">
            <SessionProjectEditor/>
            <SessionContentEditor/>
            <SessionTaskEditor/>
          </template>

          <EvidencePanel/>
        </div>
      </div>
    </div>

    <SessionFormDialog
      :open="formOpen"
      :preset="preset"
      :session="editing"
      :project-id="startContext?.projectId"
      @close="formOpen = false"
      @saved="onSaved"
    />
  </main>
</template>

<style scoped>
.sessions-page {
  min-height: 100%;
  color: var(--ink-1);
}

.sessions-container {
  width: 100%;
  max-width: var(--page-width-l);
  margin: 0 auto;
}

.page-header {
  margin-bottom: 20px;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 28px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.page-header p {
  max-width: 76ch;
  margin: 9px 0 0;

  color: var(--ink-3);
  font-size: 14px;
  line-height: 1.6;
}

.error-banner {
  padding: 11px 14px;
  margin: 0 0 16px;

  border: 1px solid var(--rose-line);
  border-radius: 10px;

  background: var(--rose-soft);
  color: var(--rose-ink);

  font-size: 13px;
  line-height: 1.6;
}

.notice-banner {
  padding: 11px 14px;
  margin: 0 0 16px;

  border: 1px solid var(--success-line);
  border-radius: 10px;

  background: var(--success-soft);
  color: var(--success-ink);

  font-size: 13px;
  line-height: 1.6;
}

.draft-banner {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;

  padding: 14px 16px;
  margin: 0 0 16px;

  border: 1px solid var(--amber-line);
  border-radius: var(--radius-md);

  background: var(--amber-soft);
  color: var(--amber-ink);
}

.draft-banner strong {
  font-size: 13px;
  font-weight: 700;
}

.draft-banner p {
  margin: 5px 0 0;
  font-size: 12px;
  line-height: 1.65;
}

.draft-actions {
  display: flex;
  flex-shrink: 0;
  flex-wrap: wrap;
  gap: 6px;
}

@media (max-width: 760px) {
  .draft-banner {
    flex-direction: column;
  }
}

.sessions-body {
  display: grid;
  gap: 16px;
  align-items: start;
  grid-template-columns: minmax(0, 420px) minmax(0, 1fr);
}

.column-card {
  padding: 20px 22px;

  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
}

.detail-column {
  display: flex;
  flex-direction: column;
  gap: 16px;

  min-width: 0;
}

.loading-hint {
  margin: 0;
  color: var(--ink-4);
  font-size: 12px;
}

@media (max-width: 1080px) {
  .sessions-body {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 768px) {
  .column-card {
    padding: 18px 16px;
  }
}
</style>
