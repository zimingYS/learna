<script setup lang="ts">
import {confirmAction} from "../../lib/confirm";
import {computed, onMounted, reactive, ref} from "vue";
import {useRoute} from "vue-router";
import {describeError} from "../../api/http";
import {
  deleteScheduledActivity,
  fetchActivitySessions,
  fetchScheduledActivities,
  linkActivitySession,
  unlinkActivitySession,
  updateScheduledActivity,
  type ScheduleActivityStatus,
  type ScheduledActivity,
  type ScheduledActivitySessionItem,
} from "../../api/schedule";
import {fetchSessions, type SessionDetailItem, type SessionItem} from "../../api/sessions";
import ActivityFormDialog from "../../components/schedule/ActivityFormDialog.vue";
import ActivityListPanel from "../../components/schedule/ActivityListPanel.vue";
import SessionDetailPanel from "../../components/sessions/SessionDetailPanel.vue";
import SessionFormDialog from "../../components/sessions/SessionFormDialog.vue";
import SessionListPanel from "../../components/sessions/SessionListPanel.vue";
import {useProjectContext} from "../../composables/useProjectContext";
import {useSessionsStore} from "../../stores/sessions";
import {
  formatDateLabel,
  formatMinutes,
  formatTimeRange,
  todayShanghai,
} from "../schedule/schedule-rules";
import {
  activityStartContext,
  type SessionPreset,
} from "../sessions/session-start";

const route = useRoute();
const projectId =
  typeof route.params.projectId === "string" ? route.params.projectId : "";
const {project} = useProjectContext();
const sessions = useSessionsStore();

function shiftDate(value: string, days: number): string {
  const date = new Date(`${value}T00:00:00`);
  date.setDate(date.getDate() + days);
  const pad = (part: number): string => String(part).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

const rangeFrom = ref(todayShanghai());
const rangeTo = ref(shiftDate(rangeFrom.value, 6));

const activities = ref<ScheduledActivity[]>([]);
const plansLoading = ref(false);
const plansError = ref("");

const linksByActivity = reactive<Record<string, ScheduledActivitySessionItem[]>>({});
const linksLoading = reactive<Record<string, boolean>>({});
const linkChoice = reactive<Record<string, string>>({});
const linkError = reactive<Record<string, string>>({});
const linkLoading = reactive<Record<string, boolean>>({});
const expandedLinks = reactive<Record<string, boolean>>({});

const recentSessions = ref<SessionItem[]>([]);
const recentError = ref("");

const activityDialogOpen = ref(false);
const editingActivity = ref<ScheduledActivity | null>(null);
const sessionDialogOpen = ref(false);
const editingSession = ref<SessionDetailItem | null>(null);
const startPreset = ref<SessionPreset | null>(null);
const sessionNotice = ref("");

const projectList = computed(() => (project.value ? [project.value] : []));
const projectNames = computed<Record<string, string>>(() =>
  project.value ? {[project.value.id]: project.value.name} : {},
);

onMounted(async () => {
  if (projectId === "") {
    plansError.value = "项目不存在";
    return;
  }

  await Promise.all([
    sessions.setProject(projectId),
    sessions.loadOptions(),

    loadPlans(),
    loadRecentSessions(),
  ]);
});

async function loadPlans(): Promise<void> {
  if (rangeFrom.value === "" || rangeTo.value === "") {
    plansError.value = "请选择起止日期";
    return;
  }
  if (rangeFrom.value > rangeTo.value) {
    plansError.value = "开始日期不能晚于结束日期";
    return;
  }

  plansLoading.value = true;
  plansError.value = "";

  try {
    const data = await fetchScheduledActivities({
      from: rangeFrom.value,
      to: rangeTo.value,
      project_id: projectId,
    });
    activities.value = data.items;
    await refreshExpandedLinks();
  } catch (err: unknown) {
    plansError.value = describeError(err);
  } finally {
    plansLoading.value = false;
  }
}

async function loadLinksFor(activityId: string): Promise<void> {
  linksLoading[activityId] = true;
  linkError[activityId] = "";

  try {
    const data = await fetchActivitySessions(activityId);
    linksByActivity[activityId] = data.items;
  } catch (err: unknown) {
    linkError[activityId] = describeError(err);
  } finally {
    linksLoading[activityId] = false;
  }
}

async function toggleLinks(item: ScheduledActivity): Promise<void> {
  if (expandedLinks[item.id]) {
    expandedLinks[item.id] = false;
    return;
  }

  expandedLinks[item.id] = true;
  if (linksByActivity[item.id] === undefined) {
    await loadLinksFor(item.id);
  }
}

async function refreshExpandedLinks(): Promise<void> {
  const expandedIds = activities.value
    .filter((item) => expandedLinks[item.id])
    .map((item) => item.id);
  await Promise.all(expandedIds.map((id) => loadLinksFor(id)));
}

async function loadRecentSessions(): Promise<void> {
  recentError.value = "";
  try {
    const data = await fetchSessions({
      page: 1,
      page_size: 100,
      primary_project_id: projectId,
    });
    recentSessions.value = data.items;
  } catch (err: unknown) {
    recentError.value = describeError(err);
  }
}

function availableSessions(activityId: string): SessionItem[] {
  const linked = new Set(
    (linksByActivity[activityId] ?? []).map((item) => item.learning_session_id),
  );
  return recentSessions.value.filter((item) => !linked.has(item.id));
}

function sessionLabel(item: SessionItem): string {
  return `${item.title || "未命名活动"} · ${formatTimeRange(item.started_at, item.ended_at)} · ${formatMinutes(item.duration_minutes)}`;
}

async function linkSession(activityId: string): Promise<void> {
  const sessionId = linkChoice[activityId] ?? "";
  if (sessionId === "") {
    return;
  }

  linkLoading[activityId] = true;
  linkError[activityId] = "";

  try {
    const item = await linkActivitySession(activityId, sessionId);
    linksByActivity[activityId] = [...(linksByActivity[activityId] ?? []), item];
    linkChoice[activityId] = "";
  } catch (err: unknown) {
    linkError[activityId] = describeError(err);
  } finally {
    linkLoading[activityId] = false;
  }
}

async function unlinkSession(activityId: string, sessionId: string): Promise<void> {
  linkError[activityId] = "";

  try {
    await unlinkActivitySession(activityId, sessionId);
    linksByActivity[activityId] = (linksByActivity[activityId] ?? []).filter(
      (item) => item.learning_session_id !== sessionId,
    );
  } catch (err: unknown) {
    linkError[activityId] = describeError(err);
  }
}

async function changeStatus(id: string, status: ScheduleActivityStatus): Promise<void> {
  try {
    await updateScheduledActivity(id, {status});
    await loadPlans();
  } catch (err: unknown) {
    plansError.value = describeError(err);
  }
}

async function removeActivity(id: string): Promise<void> {
  if (!await confirmAction({title: "删除确认", message: "删除这条计划活动？已关联的学习记录会保留。", tone: "danger"})) {
    return;
  }
  try {
    await deleteScheduledActivity(id);
    await loadPlans();
  } catch (err: unknown) {
    plansError.value = describeError(err);
  }
}

function openCreate(): void {
  editingActivity.value = null;
  activityDialogOpen.value = true;
}

function openEdit(activity: ScheduledActivity): void {
  editingActivity.value = activity;
  activityDialogOpen.value = true;
}

async function onActivitySaved(): Promise<void> {
  activityDialogOpen.value = false;
  editingActivity.value = null;
  await loadPlans();
}

function startActivity(activity: ScheduledActivity): void {
  startPreset.value = activityStartContext(activity);
  editingSession.value = null;
  sessionNotice.value = "";
  sessionDialogOpen.value = true;
}

function openSessionCreate(): void {
  editingSession.value = null;
  startPreset.value = null;
  sessionNotice.value = "";
  sessionDialogOpen.value = true;
}

function openSessionEdit(): void {
  editingSession.value = sessions.selected;
  startPreset.value = null;
  sessionNotice.value = "";
  sessionDialogOpen.value = true;
}

function closeSessionDialog(): void {
  sessionDialogOpen.value = false;
  editingSession.value = null;
  startPreset.value = null;
}

async function openSessionItem(id: string): Promise<void> {
  await sessions.select(id);
}

async function removeSession(id: string): Promise<void> {
  const confirmed = await confirmAction({title: "删除确认", message: "删除后这次学习活动会从列表与统计中消失，但归因数据与证据保留（软删除）。确定删除？", tone: "danger"});

  if (!confirmed) {
    return;
  }

  await sessions.remove(id);
  await refreshExpandedLinks();
  await loadRecentSessions();
}

async function onSessionSaved(id: string): Promise<void> {
  const activityId = startPreset.value?.scheduledActivityId ?? "";

  if (activityId !== "") {
    try {
      await linkActivitySession(activityId, id);
      sessionNotice.value = "学习记录已保存，并关联到当前计划。";
    } catch (err: unknown) {
      plansError.value = describeError(err);
    }
  } else {
    sessionNotice.value = "学习记录已保存。";
  }

  closeSessionDialog();
  await loadRecentSessions();
  await loadPlans();
}
</script>

<template>
  <main class="execution-page">
    <div class="execution-container">
      <header class="page-header">
        <div>
          <h1 class="page-title--compact">项目执行</h1>
          <p>
            左侧是该项目今日与近期的计划，右侧是已经发生的学习记录。关联只表示对应关系，
            不会自动把计划标记为完成；计划状态仍由你显式操作。
          </p>
        </div>
      </header>

      <p v-if="plansError" class="error-banner" role="alert">{{ plansError }}</p>
      <p v-if="recentError" class="error-banner" role="alert">{{ recentError }}</p>
      <p v-if="sessions.error" class="error-banner" role="alert">{{ sessions.error }}</p>
      <p v-if="sessionNotice" class="notice-banner" role="status">{{ sessionNotice }}</p>

      <section class="range-bar">
        <label class="date-field">
          <span>开始</span>
          <input v-model="rangeFrom" class="pf-input" type="date">
        </label>
        <label class="date-field">
          <span>结束</span>
          <input v-model="rangeTo" class="pf-input" type="date">
        </label>
        <span class="date-label">
          {{ formatDateLabel(rangeFrom) }} – {{ formatDateLabel(rangeTo) }}
        </span>
        <button class="pf-btn pf-btn--ghost" type="button" @click="loadPlans">刷新计划</button>
      </section>

      <div class="execution-grid">
        <ActivityListPanel
          :items="activities"
          :loading="plansLoading"
          :project-names="projectNames"
          :show-project="true"
          :show-start="true"
          @create="openCreate"
          @start="startActivity"
          @edit="openEdit"
          @status="changeStatus"
          @delete="removeActivity"
        >
          <template #row-extra="{ item }">
            <button
              v-if="!expandedLinks[item.id]"
              class="pf-btn pf-btn--ghost link-toggle"
              type="button"
              @click="toggleLinks(item)"
            >
              查看关联学习记录
              <span v-if="linksByActivity[item.id] !== undefined">
                （{{ linksByActivity[item.id].length }}）
              </span>
            </button>

            <div v-else class="link-block">
              <div class="link-head">
                <span class="link-title">已关联学习记录</span>
                <span class="link-hint">关联不等于完成计划</span>
                <button
                  class="pf-btn pf-btn--ghost link-collapse"
                  type="button"
                  @click="expandedLinks[item.id] = false"
                >
                  收起
                </button>
              </div>

              <p v-if="linksLoading[item.id]" class="link-state">加载中…</p>
              <p v-else-if="(linksByActivity[item.id] ?? []).length === 0" class="link-state">
                尚无关联的学习记录。
              </p>
              <ul v-else class="linked-list">
                <li
                  v-for="linked in linksByActivity[item.id]"
                  :key="linked.learning_session_id"
                  class="linked-row"
                >
                  <span class="linked-title">{{ linked.title || "未命名活动" }}</span>
                  <span class="linked-meta">
                    {{ formatTimeRange(linked.started_at, linked.ended_at) }} ·
                    {{ formatMinutes(linked.duration_minutes) }}
                  </span>
                  <button
                    class="pf-btn pf-btn--ghost linked-unlink"
                    type="button"
                    @click="unlinkSession(item.id, linked.learning_session_id)"
                  >
                    解除
                  </button>
                </li>
              </ul>

              <div class="link-control">
                <select v-model="linkChoice[item.id]" class="pf-input link-select">
                  <option value="">选择本项目最近学习记录</option>
                  <option
                    v-for="session in availableSessions(item.id)"
                    :key="session.id"
                    :value="session.id"
                  >
                    {{ sessionLabel(session) }}
                  </option>
                </select>
                <button
                  class="pf-btn pf-btn--ghost"
                  type="button"
                  :disabled="!linkChoice[item.id] || linkLoading[item.id]"
                  @click="linkSession(item.id)"
                >
                  {{ linkLoading[item.id] ? "关联中…" : "关联" }}
                </button>
              </div>

              <p v-if="linkError[item.id]" class="link-error" role="alert">
                {{ linkError[item.id] }}
              </p>
            </div>
          </template>
        </ActivityListPanel>

        <div class="sessions-column">
          <article class="sessions-card">
            <SessionListPanel @create="openSessionCreate" @open="openSessionItem"/>
          </article>

          <SessionDetailPanel
            v-if="sessions.selected"
            @edit="openSessionEdit"
            @remove="removeSession"
          />
        </div>
      </div>
    </div>

    <ActivityFormDialog
      :open="activityDialogOpen"
      :activity="editingActivity"
      :date="rangeFrom"
      :projects="projectList"
      :preset-project-id="projectId"
      @close="activityDialogOpen = false"
      @saved="onActivitySaved"
    />

    <SessionFormDialog
      :open="sessionDialogOpen"
      :session="editingSession"
      :preset="startPreset"
      :project-id="projectId"
      @close="closeSessionDialog"
      @saved="onSessionSaved"
    />
  </main>
</template>

<style scoped>
.execution-page {
  min-height: 100%;
  color: var(--ink-1);
}

.execution-container {
  width: 100%;
  max-width: var(--page-width-l);
  margin: 0 auto;
}

.page-header {
  margin-bottom: 18px;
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

.range-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 12px;

  padding: 12px 14px;
  margin-bottom: 16px;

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

.date-label {
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 600;
}

.execution-grid {
  display: grid;
  gap: 16px;
  align-items: start;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
}

.sessions-column {
  display: flex;
  flex-direction: column;
  gap: 16px;

  min-width: 0;
}

.sessions-card {
  padding: 20px 22px;

  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
}

.link-block {
  display: flex;
  flex-direction: column;
  gap: 8px;

  padding: 10px 12px;

  border: 1px dashed var(--line);
  border-radius: var(--radius-sm);

  background: var(--surface-muted);
}

.link-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.link-title {
  color: var(--ink-2);
  font-size: 12px;
  font-weight: 650;
}

.link-hint {
  color: var(--ink-4);
  font-size: 11px;
}

.link-state {
  margin: 0;
  color: var(--ink-4);
  font-size: 11.5px;
}

.linked-list {
  display: flex;
  flex-direction: column;
  gap: 6px;

  padding: 0;
  margin: 0;

  list-style: none;
}

.linked-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;

  padding: 6px 8px;

  border: 1px solid var(--line);
  border-radius: var(--radius-sm);

  background: var(--surface);
}

.linked-title {
  color: var(--ink-1);
  font-size: 12px;
  font-weight: 600;
}

.linked-meta {
  color: var(--ink-4);
  font-size: 11px;
  font-variant-numeric: tabular-nums;
}

.linked-unlink {
  min-height: 26px;
  padding: 0 9px;
  margin-left: auto;
  font-size: 11px;
}

.link-control {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.link-select {
  min-width: 0;
  flex: 1;
  height: 34px;
  padding: 0 10px;
  font-size: 12px;
}

.link-control .pf-btn {
  min-height: 34px;
  padding: 0 12px;
  font-size: 12px;
}

.link-error {
  margin: 0;
  color: var(--rose-ink);
  font-size: 11.5px;
  line-height: 1.6;
}

@media (max-width: 1080px) {
  .execution-grid {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 768px) {
  .sessions-card {
    padding: 18px 16px;
  }

  .date-field .pf-input {
    width: 100%;
  }

  .date-field {
    width: 100%;
  }
}
</style>
