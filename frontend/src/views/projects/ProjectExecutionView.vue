<script setup lang="ts">
import {confirmAction} from "../../lib/confirm";
import {computed, onMounted, reactive, ref} from "vue";
import {useRoute, useRouter} from "vue-router";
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
import StatusPill from "../../components/ui/StatusPill.vue";
import SessionDetailPanel from "../../components/sessions/SessionDetailPanel.vue";
import SessionFormDialog from "../../components/sessions/SessionFormDialog.vue";
import SessionListPanel from "../../components/sessions/SessionListPanel.vue";
import {useProjectContext} from "../../composables/useProjectContext";
import {useSessionsStore} from "../../stores/sessions";
import {
  ACTIVITY_TYPE_LABELS,
  STATUS_LABELS,
  STATUS_TONES,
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
const router = useRouter();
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

  if (route.query.create === "1") {
    openCreate();
    const query = {...route.query};
    delete query.create;
    await router.replace({query});
  }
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
    await Promise.all(activities.value.map((item) => loadLinksFor(item.id)));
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

function linkedCount(activityId: string): number {
  return linksByActivity[activityId]?.length ?? 0;
}

function linkedMinutes(activityId: string): number {
  return (linksByActivity[activityId] ?? []).reduce(
    (sum, item) => sum + item.duration_minutes,
    0,
  );
}

function isStartable(item: ScheduledActivity): boolean {
  return item.status === "scheduled" || item.status === "proposed";
}

function statusTone(status: ScheduleActivityStatus): "neutral" | "primary" | "success" | "warning" | "danger" {
  return STATUS_TONES[status];
}

async function rescheduleActivity(item: ScheduledActivity): Promise<void> {
  await changeStatus(item.id, "scheduled");
  openEdit(item);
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
        <section class="plan-panel">
          <header class="plan-panel-head">
            <div>
              <h2>计划活动</h2>
              <p>计划与实际学习分开保存；完成计划不会自动生成学习记录。</p>
            </div>
            <button class="pf-btn pf-btn--primary" type="button" @click="openCreate">添加计划</button>
          </header>

          <p v-if="plansLoading" class="plan-state">加载中…</p>
          <p v-else-if="activities.length === 0" class="plan-state">这段时间还没有计划活动。</p>

          <ul v-else class="plan-list">
            <li v-for="item in activities" :key="item.id" class="plan-card">
              <div class="plan-card-top">
                <div class="plan-title-wrap">
                  <span class="plan-title">{{ item.title ?? ACTIVITY_TYPE_LABELS[item.activity_type] }}</span>
                  <StatusPill :label="STATUS_LABELS[item.status]" :tone="statusTone(item.status)"/>
                </div>

                <div class="plan-actions">
                  <button
                    v-if="isStartable(item)"
                    class="pf-btn pf-btn--primary plan-primary"
                    type="button"
                    @click="startActivity(item)"
                  >
                    开始学习
                  </button>
                  <button
                    v-else-if="item.status === 'completed'"
                    class="pf-btn pf-btn--primary plan-primary"
                    type="button"
                    @click="toggleLinks(item)"
                  >
                    查看学习记录
                  </button>
                  <button
                    v-else-if="item.status === 'skipped'"
                    class="pf-btn pf-btn--primary plan-primary"
                    type="button"
                    @click="rescheduleActivity(item)"
                  >
                    重新安排
                  </button>
                  <button
                    v-else-if="item.status === 'cancelled'"
                    class="pf-btn pf-btn--primary plan-primary"
                    type="button"
                    @click="changeStatus(item.id, 'scheduled')"
                  >
                    恢复计划
                  </button>

                  <button
                    v-if="isStartable(item)"
                    class="pf-btn pf-btn--ghost"
                    type="button"
                    @click="openEdit(item)"
                  >
                    编辑
                  </button>

                  <details class="plan-more">
                    <summary>更多</summary>
                    <div class="plan-more-pop">
                      <button v-if="isStartable(item)" type="button" @click="changeStatus(item.id, 'completed')">
                        标记完成
                      </button>
                      <button v-if="isStartable(item)" type="button" @click="changeStatus(item.id, 'skipped')">
                        跳过
                      </button>
                      <button v-if="isStartable(item)" type="button" @click="changeStatus(item.id, 'cancelled')">
                        取消计划
                      </button>
                      <button v-if="item.status === 'completed'" type="button" @click="rescheduleActivity(item)">
                        重新安排
                      </button>
                      <button class="danger" type="button" @click="removeActivity(item.id)">删除</button>
                    </div>
                  </details>
                </div>
              </div>

              <div class="plan-meta">
                <span>{{ ACTIVITY_TYPE_LABELS[item.activity_type] }}</span>
                <span aria-hidden="true">·</span>
                <span>{{ formatTimeRange(item.starts_at, item.ends_at) }}</span>
                <span aria-hidden="true">·</span>
                <span>计划 {{ formatMinutes(item.planned_minutes) }}</span>
              </div>

              <div class="plan-link-summary">
                <span v-if="linksLoading[item.id]" class="plan-link-hint">正在读取关联记录…</span>
                <span v-else-if="linkedCount(item.id) > 0" class="plan-link-ok">
                  已执行 {{ linkedCount(item.id) }} 次 · 实际 {{ formatMinutes(linkedMinutes(item.id)) }}
                </span>
                <span v-else class="plan-link-hint">尚未关联学习记录</span>

                <span class="plan-compare">
                  {{ linkedCount(item.id) > 0
                    ? `计划 ${formatMinutes(item.planned_minutes)} / 实际 ${formatMinutes(linkedMinutes(item.id))}`
                    : "关联学习记录后显示计划完成情况" }}
                </span>

                <button class="pf-btn pf-btn--ghost plan-link-toggle" type="button" @click="toggleLinks(item)">
                  {{ expandedLinks[item.id] ? "收起记录" : "查看记录" }}
                </button>
              </div>

              <div v-if="expandedLinks[item.id]" class="link-block">
                <div class="link-head">
                  <span class="link-title">已关联学习记录</span>
                  <span class="link-hint">关联不等于完成计划</span>
                  <button class="pf-btn pf-btn--ghost link-collapse" type="button" @click="expandedLinks[item.id] = false">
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

                <p v-if="linkError[item.id]" class="link-error" role="alert">{{ linkError[item.id] }}</p>
              </div>
            </li>
          </ul>
        </section>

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

.plan-panel {
  padding: 20px 22px;

  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
}

.plan-panel-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.plan-panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 17px;
  font-weight: 650;
}

.plan-panel-head p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.6;
}

.plan-state {
  margin: 0;
  padding: 24px 0 4px;
  color: var(--ink-3);
  font-size: 12.5px;
  text-align: center;
}

.plan-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin: 16px 0 0;
  padding: 0;
  list-style: none;
}

.plan-card {
  display: flex;
  flex-direction: column;
  gap: 8px;

  padding: 13px 15px;

  border: 1px solid var(--line);
  border-radius: var(--radius-md);

  background: var(--surface);
}

.plan-card-top {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.plan-title-wrap {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.plan-title {
  overflow: hidden;
  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 650;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.plan-actions {
  display: flex;
  flex-shrink: 0;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 6px;
}

.plan-primary {
  min-height: 32px;
  padding: 0 12px;
  font-size: 12px;
}

.plan-actions > .pf-btn--ghost {
  min-height: 32px;
  padding: 0 11px;
  font-size: 11.5px;
}

.plan-more {
  position: relative;
}

.plan-more summary {
  display: inline-flex;
  min-height: 32px;
  align-items: center;
  padding: 0 11px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);

  background: var(--surface);
  color: var(--ink-2);

  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
  list-style: none;
}

.plan-more summary::-webkit-details-marker {
  display: none;
}

.plan-more[open] summary {
  border-color: var(--brand);
  color: var(--brand-strong);
}

.plan-more-pop {
  position: absolute;
  z-index: 20;
  top: calc(100% + 5px);
  right: 0;

  display: flex;
  min-width: 148px;
  flex-direction: column;
  gap: 2px;
  padding: 5px;

  border: 1px solid var(--line);
  border-radius: var(--radius-md);

  background: var(--surface);
  box-shadow: var(--shadow-md);
}

.plan-more-pop button {
  padding: 8px 10px;
  border: 0;
  border-radius: 6px;

  background: transparent;
  color: var(--ink-2);

  font-size: 12px;
  text-align: left;
  cursor: pointer;
}

.plan-more-pop button:hover {
  background: var(--surface-muted);
}

.plan-more-pop button.danger {
  color: var(--rose-ink);
}

.plan-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;

  color: var(--ink-4);
  font-size: 11.5px;
}

.plan-link-summary {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;

  padding-top: 8px;

  border-top: 1px dashed var(--line);

  font-size: 11.5px;
}

.plan-link-ok {
  color: var(--green-ink);
  font-weight: 650;
}

.plan-link-hint {
  color: var(--ink-4);
}

.plan-compare {
  margin-left: auto;
  color: var(--ink-4);
}

.plan-link-toggle {
  min-height: 28px;
  padding: 0 10px;
  font-size: 11px;
}

@media (max-width: 760px) {
  .plan-panel {
    padding: 16px;
  }

  .plan-panel-head {
    flex-direction: column;
  }

  .plan-card-top {
    flex-direction: column;
  }

  .plan-actions {
    width: 100%;
    justify-content: flex-start;
  }

  .plan-compare {
    width: 100%;
    margin-left: 0;
  }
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
