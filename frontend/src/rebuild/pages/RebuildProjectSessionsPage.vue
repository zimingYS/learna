<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRoute} from "vue-router";
import {fetchSessions, type SessionItem} from "../../api/sessions";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import {businessDate, businessDateTimeText} from "../../lib/business-date";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import {ACTIVITY_TYPE_LABELS} from "../../views/sessions/session-rules";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrStatCard from "../components/LrStatCard.vue";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const sessions = ref<SessionItem[]>([]);
const from = ref(businessDate(-30));
const to = ref(businessDate(0));
const loading = ref(true);
const error = ref("");

const totalMinutes = computed(() => sessions.value.reduce((sum, item) => sum + item.duration_minutes, 0));
const grouped = computed(() => {
  const groups = new Map<string, SessionItem[]>();
  sessions.value.forEach((item) => {
    const date = businessDateTimeText(item.started_at).slice(0, 10);
    const list = groups.get(date) ?? [];
    list.push(item);
    groups.set(date, list);
  });
  return Array.from(groups.entries()).sort(([left], [right]) => right.localeCompare(left));
});

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, sessionData] = await Promise.all([
      fetchProject(projectId.value),
      fetchSessions({page: 1, page_size: 100, primary_project_id: projectId.value}),
    ]);
    project.value = projectData;
    sessions.value = sessionData.items
      .filter((item) => {
        const date = businessDateTimeText(item.started_at).slice(0, 10);
        return date >= from.value && date <= to.value;
      })
      .sort((left, right) => right.started_at.localeCompare(left.started_at));
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <div v-if="loading" class="records-loading"><LrSkeleton :height="22" width="220px"/><LrSkeleton :height="120" width="100%"/><LrSkeleton :height="260" width="100%"/></div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else-if="project">
      <RebuildProjectHeader :project="project" section="学习执行 · 学习记录" description="查看当前项目实际发生的学习行为、投入时间与学习成果。">
        <template #actions>
          <RouterLink class="lr-btn lr-btn--primary" :to="`/projects/${project.id}/execute`">记录一次学习</RouterLink>
        </template>
      </RebuildProjectHeader>

      <div class="record-stats">
        <LrStatCard label="学习记录" :value="sessions.length" hint="所选日期范围内的活动数"/>
        <LrStatCard label="累计学习" :value="formatMinutes(totalMinutes)" hint="所选日期范围内的真实投入" tone="info"/>
        <LrStatCard label="覆盖天数" :value="grouped.length" hint="有学习活动的日期数" tone="success"/>
      </div>

      <LrCard padding="lg">
        <div class="record-toolbar">
          <div class="section-head"><div><h2>学习活动</h2><p>学习记录是掌握度与复习评价的核心数据来源。</p></div></div>
          <div class="record-filters"><label>从</label><LrInput id="record-from" v-model="from" type="date" @update="load"/><label>到</label><LrInput id="record-to" v-model="to" type="date" @update="load"/></div>
        </div>

        <LrEmptyState v-if="sessions.length === 0" title="还没有学习记录" description="完成一次学习后，学习行为、投入时间和成果证据会出现在这里。">
          <template #actions><LrButton variant="primary" @click="$router.push(`/projects/${project.id}/execute`)">记录一次学习</LrButton></template>
        </LrEmptyState>

        <div v-else class="record-groups">
          <section v-for="[date, items] in grouped" :key="date" class="record-group">
            <div class="record-group-head"><h3>{{ date }}</h3><span>{{ items.length }} 条 · {{ formatMinutes(items.reduce((sum, item) => sum + item.duration_minutes, 0)) }}</span></div>
            <article v-for="item in items" :key="item.id" class="record-row">
              <span :class="['record-icon', `record-icon--${item.activity_type}`]" aria-hidden="true">●</span>
              <div class="record-main"><strong>{{ item.title || ACTIVITY_TYPE_LABELS[item.activity_type] }}</strong><p>{{ ACTIVITY_TYPE_LABELS[item.activity_type] }} · {{ formatMinutes(item.duration_minutes) }}</p></div>
              <span class="lr-caption">{{ businessDateTimeText(item.started_at).slice(11, 16) }}</span>
            </article>
          </section>
        </div>
      </LrCard>
    </template>
  </div>
</template>

<style scoped>
.records-loading { display: flex; flex-direction: column; gap: 14px; }
.record-stats { display: grid; gap: 12px; grid-template-columns: repeat(3, minmax(0, 1fr)); }
.record-toolbar { display: flex; align-items: flex-start; justify-content: space-between; gap: 15px; flex-wrap: wrap; }
.section-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-head p { margin: 4px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.record-filters { display: flex; align-items: center; gap: 7px; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.record-filters :deep(.lr-field) { width: 142px; }
.record-groups { display: flex; flex-direction: column; gap: 18px; margin-top: 16px; }
.record-group-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding-bottom: 6px; border-bottom: 1px solid var(--lr-border-soft); }
.record-group-head h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.record-group-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.record-row { display: flex; align-items: center; gap: 9px; padding: 10px 3px; border-bottom: 1px solid var(--lr-border-soft); }
.record-row:last-child { border-bottom: 0; }
.record-icon { color: var(--lr-brand); font-size: var(--lr-text-2xs); }
.record-icon--practice { color: var(--lr-success); }
.record-icon--review { color: var(--lr-warning); }
.record-main { min-width: 0; flex: 1; }
.record-main strong { display: block; overflow: hidden; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; text-overflow: ellipsis; white-space: nowrap; }
.record-main p { margin: 2px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
@media (max-width: 700px) { .record-stats { grid-template-columns: 1fr; } .record-filters { width: 100%; } }
</style>
