<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {fetchSession, fetchSessions, type SessionDetailItem, type SessionItem} from "../../api/sessions";
import {describeError} from "../../api/http";
import {businessDateOf, businessToday} from "../../lib/business-date";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";

const sessions = ref<SessionItem[]>([]);
const projects = ref<ProjectItem[]>([]);
const projectFilter = ref("");
const from = ref("");
const to = ref(businessToday());
const loading = ref(true);
const error = ref("");
const detail = ref<SessionDetailItem | null>(null);
const detailLoading = ref(false);

const projectOptions = computed(() => [
  {value: "", label: "全部项目"},
  ...projects.value.map((project) => ({value: project.id, label: project.name})),
]);
const projectNames = computed(() => new Map(projects.value.map((project) => [project.id, project.name])));

function defaultFrom(): string {
  const date = new Date(`${businessToday()}T00:00:00+08:00`);
  date.setDate(date.getDate() - 30);
  return date.toISOString().slice(0, 10);
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, sessionData] = await Promise.all([
      fetchProjects({page: 1, page_size: 100}),
      fetchSessions({
        page: 1,
        page_size: 100,
        primary_project_id: projectFilter.value || undefined,
        from: from.value ? `${from.value}T00:00:00+08:00` : undefined,
        to: to.value ? `${to.value}T23:59:59+08:00` : undefined,
      }),
    ]);
    projects.value = projectData.items;
    sessions.value = sessionData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function openDetail(item: SessionItem): Promise<void> {
  detailLoading.value = true;
  error.value = "";
  try {
    detail.value = await fetchSession(item.id);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    detailLoading.value = false;
  }
}

function resetRange(): void {
  from.value = defaultFrom();
  to.value = businessToday();
  void load();
}

onMounted(() => {
  from.value = defaultFrom();
  void load();
});
</script>

<template>
  <div class="lr-page">
    <LrPageHeader eyebrow="学习中心" title="学习记录" description="跨项目查看已完成的学习活动与笔记。"/>
    <LrErrorState v-if="error && sessions.length === 0" :message="error" @retry="load"/>

    <LrCard padding="lg">
      <div class="filters">
        <LrSelect id="session-project" v-model="projectFilter" :options="projectOptions" placeholder="全部项目" @update="load"/>
        <LrInput id="session-from" v-model="from" label="开始日期" type="date" @update="load"/>
        <LrInput id="session-to" v-model="to" label="结束日期" type="date" @update="load"/>
        <LrButton variant="ghost" @click="resetRange">近 30 天</LrButton>
      </div>
    </LrCard>

    <div v-if="loading" class="sessions-loading"><LrSkeleton :height="60" width="100%"/><LrSkeleton :height="60" width="100%"/></div>
    <LrEmptyState v-else-if="sessions.length === 0" title="该范围内没有学习记录" description="完成一次学习后，记录会出现在这里。"/>
    <LrCard v-else padding="lg">
      <div class="group-head"><h2>学习活动</h2><span>{{ sessions.length }} 条</span></div>
      <ul class="session-list">
        <li v-for="item in sessions" :key="item.id">
          <button type="button" class="session-item" @click="openDetail(item)">
            <span class="session-date">{{ businessDateOf(item.started_at) }}</span>
            <span class="session-copy">
              <strong>{{ item.title || "学习活动" }}</strong>
              <small>{{ projectNames.get(item.primary_project_id ?? "") ?? "未关联项目" }} · {{ item.activity_type }}</small>
            </span>
            <span class="session-duration">{{ formatMinutes(item.duration_minutes) }}</span>
          </button>
        </li>
      </ul>
    </LrCard>

    <LrDialog :open="detail !== null" :title="detail?.title || '学习记录详情'" :description="detail ? `${businessDateOf(detail.started_at)} · ${formatMinutes(detail.duration_minutes)}` : ''" confirm-label="关闭" @close="detail = null" @confirm="detail = null">
      <p v-if="detailLoading" class="lr-caption">正在读取…</p>
      <div v-else-if="detail" class="detail-body">
        <section v-if="detail.summary"><h3>总结</h3><p>{{ detail.summary }}</p></section>
        <section v-if="detail.what_done"><h3>完成内容</h3><p>{{ detail.what_done }}</p></section>
        <section v-if="detail.problems"><h3>问题</h3><p>{{ detail.problems }}</p></section>
        <section v-if="detail.next_steps"><h3>下一步</h3><p>{{ detail.next_steps }}</p></section>
        <p v-if="!detail.summary && !detail.what_done && !detail.problems && !detail.next_steps" class="lr-caption">本次学习没有文字记录。</p>
      </div>
    </LrDialog>
  </div>
</template>

<style scoped>
.filters { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 10px; }
.filters > :first-child { min-width: 180px; }
.sessions-loading { display: flex; flex-direction: column; gap: 12px; margin-top: 14px; }
.group-head { display: flex; align-items: baseline; justify-content: space-between; padding-bottom: 6px; border-bottom: 1px solid var(--lr-border-soft); }
.group-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 700; }
.group-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.session-list { padding: 0; margin: 8px 0 0; list-style: none; }
.session-item { display: flex; width: 100%; align-items: baseline; gap: 12px; padding: 10px 6px; border: 0; border-bottom: 1px solid var(--lr-border-soft); background: transparent; text-align: left; cursor: pointer; }
.session-item:hover { background: var(--lr-surface-muted); }
.session-date { flex-shrink: 0; width: 84px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.session-copy { display: flex; min-width: 0; flex: 1; flex-direction: column; gap: 2px; }
.session-copy strong { overflow: hidden; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; text-overflow: ellipsis; white-space: nowrap; }
.session-copy small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.session-duration { flex-shrink: 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.detail-body h3 { margin: 10px 0 4px; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.detail-body p { margin: 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); line-height: 1.65; }
</style>
