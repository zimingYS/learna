<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import {useRoute} from "vue-router";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {
  createSession,
  deleteSession,
  downloadEvidence,
  fetchEvidence,
  fetchSession,
  fetchSessionStats,
  fetchSessions,
  type SessionDayStat,
  type SessionDetailItem,
  type SessionItem,
  type SessionStatsData,
  updateSession,
  uploadEvidence,
  type ActivityType,
  type EvidenceItem,
} from "../../api/sessions";
import {describeError} from "../../api/http";
import {businessDateOf, businessToday} from "../../lib/business-date";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import {useSessionTimerStore} from "../../stores/sessionTimer";
import SessionStartDialog from "../components/SessionStartDialog.vue";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrDrawer from "../components/LrDrawer.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import {showLrToast} from "../components/lrToast";

const route = useRoute();
const timerStore = useSessionTimerStore();
const sessions = ref<SessionItem[]>([]);
const projects = ref<ProjectItem[]>([]);
const stats = ref<SessionStatsData | null>(null);
const loading = ref(true);
const error = ref("");
const view = ref<"timeline" | "list" | "calendar">("timeline");
const projectFilter = ref("");
const typeFilter = ref<"" | ActivityType>("");
const from = ref("");
const to = ref(businessToday());
const keyword = ref("");
const moreOpen = ref(false);
const minDuration = ref("");
const maxDuration = ref("");

const detail = ref<SessionDetailItem | null>(null);
const detailOpen = ref(false);
const detailLoading = ref(false);
const evidence = ref<EvidenceItem[]>([]);
const evidenceUploading = ref(false);
const editOpen = ref(false);
const editSaving = ref(false);
const editError = ref("");
const editForm = ref({title: "", summary: "", problems: "", duration: ""});

const manualOpen = ref(false);
const manualSaving = ref(false);
const manualError = ref("");
const manualForm = ref({
  title: "",
  date: businessToday(),
  duration: "30",
  activity_type: "review" as ActivityType,
  project_id: "",
  summary: "",
});

const startOpen = ref(false);

const activityOptions = [
  {value: "theory", label: "理论学习"},
  {value: "practice", label: "练习"},
  {value: "review", label: "复习"},
  {value: "practice", label: "实践"},
  {value: "other", label: "其他"},
];

const projectOptions = computed(() => [
  {value: "", label: "全部项目"},
  ...projects.value.map((item) => ({value: item.id, label: item.name})),
]);

const filteredSessions = computed(() => {
  const query = keyword.value.trim().toLowerCase();
  if (!query) return sessions.value;
  return sessions.value.filter(
    (item) =>
      (item.title ?? "").toLowerCase().includes(query) ||
      item.id.toLowerCase().includes(query),
  );
});

interface DayGroup {
  date: string;
  items: SessionItem[];
  minutes: number;
}

const timeline = computed<DayGroup[]>(() => {
  const groups = new Map<string, DayGroup>();
  for (const item of filteredSessions.value) {
    const date = businessDateOf(item.started_at);
    const group = groups.get(date) ?? {date, items: [], minutes: 0};
    group.items.push(item);
    group.minutes += item.duration_minutes;
    groups.set(date, group);
  }
  return [...groups.values()].sort((a, b) => b.date.localeCompare(a.date));
});

const dailyMap = computed(() => new Map((stats.value?.daily ?? []).map((item) => [item.date, item])));
const trendMax = computed(() => Math.max(1, ...(stats.value?.daily ?? []).map((item) => item.minutes)));

const calendarDays = computed(() => {
  const base = new Date(`${to.value || businessToday()}T00:00:00`);
  const year = base.getFullYear();
  const month = base.getMonth();
  const first = new Date(year, month, 1);
  const daysInMonth = new Date(year, month + 1, 0).getDate();
  const offset = (first.getDay() + 6) % 7;
  const cells: (SessionDayStat & {day: number} | null)[] = Array.from({length: offset}, () => null);
  for (let day = 1; day <= daysInMonth; day += 1) {
    const date = `${year}-${String(month + 1).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
    const stat = dailyMap.value.get(date);
    cells.push({date, day, minutes: stat?.minutes ?? 0, count: stat?.count ?? 0});
  }
  return cells;
});

function defaultFrom(): string {
  const date = new Date(`${businessToday()}T00:00:00+08:00`);
  date.setDate(date.getDate() - 29);
  return date.toISOString().slice(0, 10);
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, sessionData, statsData] = await Promise.all([
      fetchProjects({page: 1, page_size: 100}),
      fetchSessions({
        page: 1,
        page_size: 100,
        primary_project_id: projectFilter.value || undefined,
        activity_type: typeFilter.value || undefined,
        min_duration_minutes: minDuration.value ? Number(minDuration.value) : undefined,
        max_duration_minutes: maxDuration.value ? Number(maxDuration.value) : undefined,
        q: keyword.value.trim() || undefined,
        from: from.value ? `${from.value}T00:00:00+08:00` : undefined,
        to: to.value ? `${to.value}T23:59:59+08:00` : undefined,
      }),
      fetchSessionStats({
        primary_project_id: projectFilter.value || undefined,
        activity_type: typeFilter.value || undefined,
        q: keyword.value.trim() || undefined,
        from: from.value ? `${from.value}T00:00:00+08:00` : undefined,
        to: to.value ? `${to.value}T23:59:59+08:00` : undefined,
      }),
    ]);
    projects.value = projectData.items;
    sessions.value = sessionData.items;
    stats.value = statsData;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function setRange(days: number): void {
  const date = new Date(`${businessToday()}T00:00:00+08:00`);
  date.setDate(date.getDate() - (days - 1));
  from.value = date.toISOString().slice(0, 10);
  to.value = businessToday();
  void load();
}

async function openDetail(item: SessionItem): Promise<void> {
  detailOpen.value = true;
  detailLoading.value = true;
  try {
    detail.value = await fetchSession(item.id);
    evidence.value = (await fetchEvidence({session_id: item.id, page: 1, page_size: 50})).items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    detailLoading.value = false;
  }
}

function openEdit(): void {
  if (!detail.value) return;
  editForm.value = {
    title: detail.value.title ?? "",
    summary: detail.value.summary ?? "",
    problems: detail.value.problems ?? "",
    duration: String(detail.value.duration_minutes),
  };
  editError.value = "";
  editOpen.value = true;
}

async function saveEdit(): Promise<void> {
  if (!detail.value || editSaving.value) return;
  editSaving.value = true;
  editError.value = "";
  try {
    detail.value = await updateSession(detail.value.id, {
      title: editForm.value.title.trim() || null,
      summary: editForm.value.summary.trim() || null,
      problems: editForm.value.problems.trim() || null,
      duration_minutes: Number(editForm.value.duration),
    });
    editOpen.value = false;
    showLrToast("学习记录已更新");
    await load();
  } catch (cause: unknown) {
    editError.value = describeError(cause);
  } finally {
    editSaving.value = false;
  }
}

async function archive(): Promise<void> {
  if (!detail.value) return;
  try {
    await deleteSession(detail.value.id);
    detailOpen.value = false;
    detail.value = null;
    showLrToast("学习记录已归档");
    await load();
  } catch (cause: unknown) {
    showLrToast(describeError(cause));
  }
}

async function submitManual(): Promise<void> {
  if (manualSaving.value) return;
  if (!manualForm.value.title.trim() || !manualForm.value.date) {
    manualError.value = "请填写学习主题和日期";
    return;
  }
  const duration = Math.max(1, Number(manualForm.value.duration) || 1);
  const startedAt = new Date(`${manualForm.value.date}T00:00:00+08:00`);
  const endedAt = new Date(startedAt.getTime() + duration * 60_000);
  manualSaving.value = true;
  manualError.value = "";
  try {
    await createSession({
      title: manualForm.value.title.trim(),
      activity_type: manualForm.value.activity_type,
      started_at: startedAt.toISOString(),
      ended_at: endedAt.toISOString(),
      duration_minutes: duration,
      primary_project_id: manualForm.value.project_id || null,
      summary: manualForm.value.summary.trim() || null,
      created_source: "user",
    });
    manualOpen.value = false;
    showLrToast("补录记录已保存");
    await load();
  } catch (cause: unknown) {
    manualError.value = describeError(cause);
  } finally {
    manualSaving.value = false;
  }
}

async function onEvidenceFile(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file || !detail.value) return;
  evidenceUploading.value = true;
  try {
    await uploadEvidence(file, detail.value.id, file.name);
    evidence.value = (await fetchEvidence({session_id: detail.value.id, page: 1, page_size: 50})).items;
    input.value = "";
    showLrToast("学习证据已上传");
  } catch (cause: unknown) {
    showLrToast(describeError(cause));
  } finally {
    evidenceUploading.value = false;
  }
}

async function downloadEvidenceFile(item: EvidenceItem): Promise<void> {
  try {
    await downloadEvidence(item);
  } catch (cause: unknown) {
    showLrToast(describeError(cause));
  }
}

function exportCsv(): void {
  const rows = [
    ["日期", "主题", "项目", "类型", "实际分钟", "来源"],
    ...sessions.value.map((item) => [
      businessDateOf(item.started_at),
      item.title ?? "学习活动",
      projects.value.find((project) => project.id === item.primary_project_id)?.name ?? "",
      item.activity_type,
      String(item.duration_minutes),
      item.created_source,
    ]),
  ];
  const csv = rows.map((row) => row.map((cell) => `"${cell.replace(/"/g, '""')}"`).join(",")).join("\n");
  const blob = new Blob([`\uFEFF${csv}`], {type: "text/csv;charset=utf-8"});
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = `学习记录-${businessToday()}.csv`;
  anchor.click();
  URL.revokeObjectURL(url);
}

watch(
  () => timerStore.lastFinished,
  (session) => {
    if (session) void load();
  },
);

onMounted(async () => {
  from.value = defaultFrom();
  await load();
  const sessionId = typeof route.query.session === "string" ? route.query.session : "";
  if (sessionId) {
    const found = sessions.value.find((item) => item.id === sessionId);
    if (found) await openDetail(found);
  }
  await timerStore.load();
});
</script>

<template>
  <div class="lr-page records-page">
    <LrPageHeader
      eyebrow="学习中心"
      title="学习记录"
      description="回顾真实学习过程，追踪投入，沉淀学习成果。"
    >
      <template #actions>
        <LrButton variant="ghost" @click="exportCsv">导出</LrButton>
        <LrButton variant="secondary" @click="manualOpen = true">+ 补录记录</LrButton>
        <LrButton variant="primary" @click="startOpen = true">开始学习</LrButton>
      </template>
    </LrPageHeader>

    <LrErrorState v-if="error && sessions.length === 0" :message="error" @retry="load"/>

    <div class="stat-grid">
      <LrCard padding="lg">
        <span class="stat-label">实际学习时长</span>
        <strong>{{ formatMinutes(stats?.total_minutes ?? 0) }}</strong>
      </LrCard>
      <LrCard padding="lg">
        <span class="stat-label">学习次数</span>
        <strong>{{ stats?.session_count ?? 0 }}</strong>
      </LrCard>
      <LrCard padding="lg">
        <span class="stat-label">学习天数</span>
        <strong>{{ stats?.day_count ?? 0 }}</strong>
      </LrCard>
      <LrCard padding="lg">
        <span class="stat-label">平均单次时长</span>
        <strong>{{ Math.round(stats?.average_minutes ?? 0) }}m</strong>
      </LrCard>
    </div>

    <LrCard padding="lg">
      <div class="trend-head"><h2>每日学习时长</h2><span>近段时间</span></div>
      <div v-if="stats?.daily.length" class="trend-bars">
        <div v-for="day in stats.daily" :key="day.date" class="trend-bar">
          <span :style="{height: `${Math.max(6, (day.minutes / trendMax) * 100)}%`}" :title="`${day.date} · ${day.minutes} 分钟`"/>
          <small>{{ day.date.slice(5) }}</small>
        </div>
      </div>
      <p v-else class="lr-caption">当前筛选范围内还没有学习记录。</p>
    </LrCard>

    <LrCard padding="lg">
      <div class="filters">
        <LrInput id="records-q" v-model="keyword" placeholder="搜索学习主题、任务、知识点或总结" @update="load"/>
        <LrSelect id="records-project" :model-value="projectFilter" :options="projectOptions" @update="projectFilter = $event; load()"/>
        <LrInput id="records-from" v-model="from" type="date" label="开始日期" @update="load"/>
        <LrInput id="records-to" v-model="to" type="date" label="结束日期" @update="load"/>
        <LrButton variant="ghost" @click="setRange(7)">近 7 天</LrButton>
        <LrButton variant="ghost" @click="setRange(30)">近 30 天</LrButton>
        <LrButton variant="ghost" @click="moreOpen = !moreOpen">更多筛选</LrButton>
      </div>
      <div v-if="moreOpen" class="filters filters--more">
        <LrSelect
          id="records-type"
          :model-value="typeFilter"
          :options="[{value: '', label: '全部类型'}, ...activityOptions]"
          @update="typeFilter = $event as '' | ActivityType; load()"
        />
        <LrInput id="records-min" v-model="minDuration" type="number" label="最短时长（分钟）" @update="load"/>
        <LrInput id="records-max" v-model="maxDuration" type="number" label="最长时长（分钟）" @update="load"/>
      </div>
    </LrCard>

    <div class="view-bar">
      <div class="view-tabs">
        <button :class="['view-tab', {active: view === 'timeline'}]" type="button" @click="view = 'timeline'">时间线</button>
        <button :class="['view-tab', {active: view === 'list'}]" type="button" @click="view = 'list'">列表</button>
        <button :class="['view-tab', {active: view === 'calendar'}]" type="button" @click="view = 'calendar'">日历</button>
      </div>
      <span class="lr-caption">{{ sessions.length }} 条记录</span>
    </div>

    <div v-if="loading" class="records-loading">
      <LrSkeleton :height="72" width="100%"/>
      <LrSkeleton :height="72" width="100%"/>
    </div>

    <template v-else-if="view === 'timeline'">
      <LrEmptyState v-if="timeline.length === 0" title="当前范围内没有学习记录" description="开始一次学习或补录记录后，会出现在这里。"/>
      <section v-for="day in timeline" :key="day.date" class="day-group">
        <div class="day-head">
          <h2>{{ day.date }}</h2>
          <span>{{ day.items.length }} 次 · {{ formatMinutes(day.minutes) }}</span>
        </div>
        <LrCard padding="lg">
          <button v-for="item in day.items" :key="item.id" class="record-row" type="button" @click="openDetail(item)">
            <span class="record-time">{{ new Date(item.started_at).toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"}) }}</span>
            <span class="record-copy">
              <strong>{{ item.title || "学习活动" }}</strong>
              <small>{{ projects.find((project) => project.id === item.primary_project_id)?.name ?? "未关联项目" }} · {{ activityOptions.find((option) => option.value === item.activity_type)?.label ?? item.activity_type }}</small>
            </span>
            <LrBadge tone="neutral">{{ formatMinutes(item.duration_minutes) }}</LrBadge>
          </button>
        </LrCard>
      </section>
    </template>

    <LrCard v-else-if="view === 'list'" padding="lg">
      <LrEmptyState v-if="filteredSessions.length === 0" title="没有匹配记录" description="调整筛选条件后再试。"/>
      <ul v-else class="record-list">
        <li v-for="item in filteredSessions" :key="item.id">
          <button type="button" class="list-row" @click="openDetail(item)">
            <span>{{ businessDateOf(item.started_at) }}</span>
            <strong>{{ item.title || "学习活动" }}</strong>
            <span>{{ projects.find((project) => project.id === item.primary_project_id)?.name ?? "未关联项目" }}</span>
            <span>{{ formatMinutes(item.duration_minutes) }}</span>
            <LrBadge tone="neutral">{{ item.created_source === "timer" ? "计时" : item.created_source === "user" ? "补录" : "导入" }}</LrBadge>
          </button>
        </li>
      </ul>
    </LrCard>

    <LrCard v-else padding="lg">
      <div class="calendar-head"><h2>{{ to.slice(0, 7) }}</h2><span>每日实际学习时长</span></div>
      <div class="calendar-grid">
        <span v-for="label in ['一', '二', '三', '四', '五', '六', '日']" :key="label" class="calendar-label">{{ label }}</span>
        <template v-for="(cell, index) in calendarDays" :key="index">
          <div v-if="!cell" class="calendar-cell calendar-cell--empty"/>
          <div v-else :class="['calendar-cell', {active: cell.minutes > 0}]">
            <strong>{{ cell.day }}</strong>
            <small v-if="cell.minutes > 0">{{ formatMinutes(cell.minutes) }}</small>
          </div>
        </template>
      </div>
    </LrCard>

    <LrDrawer :open="detailOpen" :title="detail?.title || '学习记录详情'" description="学习记录是真实发生过的学习事实。" @close="detailOpen = false">
      <div v-if="detailLoading" class="lr-caption">正在读取…</div>
      <div v-else-if="detail" class="detail-stack">
        <div class="detail-hero">
          <strong>{{ formatMinutes(detail.duration_minutes) }}</strong>
          <span>{{ businessDateOf(detail.started_at) }} · 实际有效学习时长</span>
        </div>
        <dl class="detail-list">
          <div><dt>项目</dt><dd>{{ projects.find((project) => project.id === detail?.primary_project_id)?.name ?? "未关联项目" }}</dd></div>
          <div><dt>学习类型</dt><dd>{{ activityOptions.find((option) => option.value === detail?.activity_type)?.label ?? detail?.activity_type }}</dd></div>
          <div><dt>来源</dt><dd>{{ detail.created_source === "timer" ? "计时学习" : detail.created_source === "user" ? "手动补录" : "导入" }}</dd></div>
          <div><dt>记录时间</dt><dd>{{ new Date(detail.started_at).toLocaleString("zh-CN") }}</dd></div>
        </dl>
        <section v-if="detail.contents.length" class="detail-section">
          <h3>关联学习内容</h3>
          <ul><li v-for="item in detail.contents" :key="item.content_id">{{ item.content_id }}</li></ul>
        </section>
        <section class="detail-section"><h3>学习总结</h3><p>{{ detail.summary || "未填写" }}</p></section>
        <section class="detail-section"><h3>遇到的问题</h3><p>{{ detail.problems || "未填写" }}</p></section>
        <section class="detail-section"><h3>学习成果</h3>
          <p v-if="evidence.length === 0" class="lr-caption">暂无学习证据</p>
          <ul v-else class="evidence-list">
            <li v-for="item in evidence" :key="item.id">
              <span>{{ item.title || item.description || item.external_url || item.file_name }}</span>
              <LrButton v-if="item.evidence_type === 'file'" variant="ghost" size="sm" @click="downloadEvidenceFile(item)">下载</LrButton>
            </li>
          </ul>
          <label class="evidence-upload">
            <span>{{ evidenceUploading ? "上传中…" : "+ 上传文件证据" }}</span>
            <input type="file" :disabled="evidenceUploading" @change="onEvidenceFile">
          </label>
        </section>
        <div class="detail-actions">
          <LrButton variant="secondary" @click="openEdit">编辑记录</LrButton>
          <LrButton variant="ghost" @click="archive">归档</LrButton>
        </div>
      </div>
    </LrDrawer>

    <LrDialog :open="editOpen" title="编辑学习记录" :prevent-close="editSaving" confirm-label="保存" @close="editOpen = false" @confirm="saveEdit">
      <div class="form-stack">
        <LrInput id="edit-title" v-model="editForm.title" label="标题"/>
        <LrInput id="edit-duration" v-model="editForm.duration" type="number" label="实际学习时长（分钟）"/>
        <label class="lr-field"><span class="lr-field__label">学习总结</span><textarea v-model="editForm.summary" class="records-textarea" rows="3"/></label>
        <label class="lr-field"><span class="lr-field__label">遇到的问题</span><textarea v-model="editForm.problems" class="records-textarea" rows="3"/></label>
        <p v-if="editError" class="form-error" role="alert">{{ editError }}</p>
      </div>
    </LrDialog>

    <LrDialog :open="manualOpen" title="补充学习记录" description="手动补录与计时学习一样参与真实统计。" :prevent-close="manualSaving" confirm-label="保存补录记录" @close="manualOpen = false" @confirm="submitManual">
      <div class="form-stack">
        <LrInput id="manual-title" v-model="manualForm.title" label="学习主题" required/>
        <LrInput id="manual-date" v-model="manualForm.date" type="date" label="学习日期" required/>
        <LrInput id="manual-duration" v-model="manualForm.duration" type="number" label="实际学习时长（分钟）" required/>
        <LrSelect id="manual-type" :model-value="manualForm.activity_type" label="学习类型" :options="activityOptions" @update="manualForm.activity_type = $event as ActivityType"/>
        <LrSelect id="manual-project" :model-value="manualForm.project_id" label="关联项目" :options="projectOptions" @update="manualForm.project_id = $event"/>
        <label class="lr-field"><span class="lr-field__label">学习总结</span><textarea v-model="manualForm.summary" class="records-textarea" rows="3"/></label>
        <p v-if="manualError" class="form-error" role="alert">{{ manualError }}</p>
      </div>
    </LrDialog>

    <SessionStartDialog :open="startOpen" @close="startOpen = false" @started="startOpen = false"/>
  </div>
</template>

<style scoped>
.records-page { display: flex; flex-direction: column; gap: 16px; }
.stat-grid { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; }
.stat-grid strong { display: block; margin-top: 6px; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: 1.8rem; }
.stat-label { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.trend-head, .calendar-head { display: flex; align-items: baseline; justify-content: space-between; }
.trend-head h2, .calendar-head h2 { margin: 0; font-size: var(--lr-text-base); }
.trend-head span, .calendar-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.trend-bars { display: flex; align-items: flex-end; gap: 6px; height: 96px; margin-top: 14px; }
.trend-bar { display: flex; min-width: 0; height: 100%; flex: 1; flex-direction: column; justify-content: flex-end; gap: 4px; text-align: center; }
.trend-bar span { display: block; min-height: 4px; border-radius: 4px 4px 0 0; background: var(--lr-brand); }
.trend-bar small { overflow: hidden; color: var(--lr-ink-tertiary); font-size: 9px; white-space: nowrap; }
.filters { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 8px; }
.filters--more { margin-top: 10px; padding-top: 10px; border-top: 1px solid var(--lr-border-soft); }
.view-bar { display: flex; align-items: center; justify-content: space-between; }
.view-tabs { display: flex; gap: 4px; }
.view-tab { padding: 6px 12px; border: 1px solid var(--lr-border); border-radius: 999px; background: var(--lr-surface); color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); cursor: pointer; }
.view-tab.active { border-color: var(--lr-brand); background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 600; }
.records-loading { display: flex; flex-direction: column; gap: 12px; }
.day-group { display: flex; flex-direction: column; gap: 8px; }
.day-head { display: flex; align-items: baseline; justify-content: space-between; }
.day-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-base); }
.day-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.record-row, .list-row { display: flex; width: 100%; align-items: center; gap: 12px; padding: 11px 6px; border: 0; border-bottom: 1px solid var(--lr-border-soft); background: transparent; text-align: left; cursor: pointer; }
.record-row:last-child, .list-row:last-child { border-bottom: 0; }
.record-time { width: 70px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.record-copy { display: flex; min-width: 0; flex: 1; flex-direction: column; gap: 2px; }
.record-copy strong { overflow: hidden; color: var(--lr-ink); font-size: var(--lr-text-sm); text-overflow: ellipsis; white-space: nowrap; }
.record-copy small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.record-list { padding: 0; margin: 0; list-style: none; }
.list-row span:first-child { width: 92px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.list-row strong { flex: 1; color: var(--lr-ink); font-size: var(--lr-text-sm); }
.list-row span:not(:first-child) { color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.calendar-grid { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 4px; margin-top: 12px; }
.calendar-label { padding: 4px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); text-align: center; }
.calendar-cell { display: flex; min-height: 48px; flex-direction: column; gap: 2px; padding: 6px; border: 1px solid var(--lr-border-soft); border-radius: 6px; }
.calendar-cell--empty { border: 0; }
.calendar-cell.active { background: var(--lr-brand-soft); }
.calendar-cell strong { color: var(--lr-ink); font-size: var(--lr-text-xs); }
.calendar-cell small { color: var(--lr-brand-strong); font-size: 10px; }
.detail-stack { display: flex; flex-direction: column; gap: 14px; }
.detail-hero { display: flex; flex-direction: column; gap: 4px; padding: 14px; border-radius: var(--lr-radius-sm); background: var(--lr-brand-soft); }
.detail-hero strong { color: var(--lr-brand-strong); font-size: var(--lr-text-xl); }
.detail-hero span { color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.detail-list { display: flex; flex-direction: column; gap: 2px; padding: 0; margin: 0; }
.detail-list div { display: flex; justify-content: space-between; gap: 10px; padding: 7px 0; border-bottom: 1px solid var(--lr-border-soft); }
.detail-list dt { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.detail-list dd { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-sm); text-align: right; }
.detail-section h3 { margin: 0 0 6px; color: var(--lr-ink); font-size: var(--lr-text-sm); }
.detail-section p { margin: 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); line-height: 1.7; white-space: pre-wrap; }
.detail-section ul { margin: 0; padding-left: 18px; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.evidence-list { padding: 0; margin: 0; list-style: none; }
.evidence-list li { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 6px 0; border-bottom: 1px solid var(--lr-border-soft); color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.evidence-upload { display: inline-flex; margin-top: 8px; padding: 5px 10px; border: 1px dashed var(--lr-border); border-radius: var(--lr-radius-sm); color: var(--lr-brand-strong); font-size: var(--lr-text-sm); cursor: pointer; }
.evidence-upload input { position: absolute; width: 1px; height: 1px; opacity: 0; }
.detail-actions { display: flex; gap: 8px; padding-top: 8px; border-top: 1px solid var(--lr-border-soft); }
.form-stack { display: flex; flex-direction: column; gap: 12px; }
.records-textarea { width: 100%; padding: 8px 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); font: inherit; font-size: var(--lr-text-sm); resize: vertical; }
.form-error { margin: 0; color: var(--lr-danger); font-size: var(--lr-text-sm); }
@media (max-width: 900px) { .stat-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); } .list-row span:nth-child(3) { display: none; } }
</style>