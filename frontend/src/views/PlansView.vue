<script setup lang="ts">
import {onMounted, ref} from "vue";
import {describeError} from "../api/http";
import {fetchProjects, type ProjectItem} from "../api/projects";
import {
  deleteScheduledActivity,
  fetchDailyGoals,
  fetchScheduledActivities,
  updateScheduledActivity,
  type DailyGoal,
  type ScheduleActivityStatus,
  type ScheduledActivity,
} from "../api/schedule";
import ActivityFormDialog from "../components/schedule/ActivityFormDialog.vue";
import ActivityListPanel from "../components/schedule/ActivityListPanel.vue";
import DailyGoalPanel from "../components/schedule/DailyGoalPanel.vue";
import {formatDateLabel, todayShanghai} from "./schedule/schedule-rules";

const date = ref(todayShanghai());
const goal = ref<DailyGoal | null>(null);
const activities = ref<ScheduledActivity[]>([]);
const projects = ref<ProjectItem[]>([]);
const loading = ref(false);
const error = ref("");
const dialogOpen = ref(false);

onMounted(async () => {
  await Promise.all([loadProjects(), loadDay()]);
});

async function loadProjects(): Promise<void> {
  try {
    const data = await fetchProjects({page: 1, page_size: 100});
    projects.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function loadDay(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [goals, acts] = await Promise.all([
      fetchDailyGoals({from: date.value, to: date.value}),
      fetchScheduledActivities({from: date.value, to: date.value}),
    ]);
    goal.value = goals.items.find((item) => item.goal_date === date.value) ?? null;
    activities.value = acts.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

async function changeStatus(id: string, status: ScheduleActivityStatus): Promise<void> {
  try {
    await updateScheduledActivity(id, {status});
    await loadDay();
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function removeActivity(id: string): Promise<void> {
  if (!window.confirm("删除这条计划活动？")) {
    return;
  }
  try {
    await deleteScheduledActivity(id);
    await loadDay();
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function onSaved(): Promise<void> {
  dialogOpen.value = false;
  await loadDay();
}
</script>

<template>
  <main class="plans-page">
    <div class="plans-container">
      <header class="page-header">
        <div>
          <h1>学习计划</h1>
          <p>
            设置每日时间目标，手工安排今天的学习活动。计划与实际学习分开保存，
            完成计划不会自动生成学习记录；时间冲突会提示并可显式覆盖。
          </p>
        </div>
      </header>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>

      <section class="date-bar">
        <label class="date-field">
          <span>日期</span>
          <input v-model="date" class="pf-input" type="date" @change="loadDay">
        </label>
        <span class="date-label">{{ formatDateLabel(date) }}</span>
        <button class="pf-btn pf-btn--ghost" type="button" @click="loadDay">刷新</button>
      </section>

      <DailyGoalPanel :goal="goal" :date="date" :loading="loading" @saved="loadDay"/>
      <ActivityListPanel
        :items="activities"
        :loading="loading"
        @create="dialogOpen = true"
        @status="changeStatus"
        @delete="removeActivity"
      />
    </div>

    <ActivityFormDialog
      :open="dialogOpen"
      :date="date"
      :projects="projects"
      @close="dialogOpen = false"
      @saved="onSaved"
    />
  </main>
</template>

<style scoped>
.plans-page {
  min-height: 100%;
  color: var(--ink-1);
}

.plans-container {
  display: flex;
  flex-direction: column;
  gap: 16px;

  width: 100%;
  max-width: 1000px;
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
  max-width: 800px;
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.error-banner {
  margin: 0;
  padding: 10px 14px;
  border: 1px solid #f3c9cc;
  border-radius: var(--radius-md);
  background: var(--rose-soft);
  color: #bf3a40;
  font-size: 12.5px;
}

.date-bar {
  display: flex;
  align-items: flex-end;
  gap: 12px;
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

.date-label {
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 600;
}
</style>
