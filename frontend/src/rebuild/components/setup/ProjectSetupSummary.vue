<script setup lang="ts">
import {describeError} from "../../../api/http";
import {computed, onMounted, ref} from "vue";

import {fetchProjectOutcomes, type ProjectOutcomeItem} from "../../../api/projects";
import {
  fetchGoals,
  fetchMilestones,
  fetchRoadmaps,
  fetchStages,
  fetchTasks,
  type GoalItem,
  type MilestoneItem,
  type StageItem,
  type TaskItem,
} from "../../../api/planning";
import {fetchScheduledActivities, type ScheduledActivity} from "../../../api/schedule";

import LrCard from "../../components/LrCard.vue";
import LrStatCard from "../../components/LrStatCard.vue";
import ProjectSetupFooter from "../../components/setup/ProjectSetupFooter.vue";

const props = defineProps<{projectId: string}>();
const emit = defineEmits<{back: []; enter: []}>();

const outcomes = ref<ProjectOutcomeItem[]>([]);
const stages = ref<StageItem[]>([]);
const goals = ref<GoalItem[]>([]);
const milestones = ref<MilestoneItem[]>([]);
const tasks = ref<TaskItem[]>([]);
const activities = ref<ScheduledActivity[]>([]);
const loading = ref(true);
const error = ref("");

const primaryOutcome = computed(() => outcomes.value[0] ?? null);
const currentStage = computed(
  () => stages.value.find((stage) => stage.status === "active") ?? stages.value[0] ?? null,
);
const currentGoals = computed(() =>
  goals.value.filter((goal) => goal.stage_id === currentStage.value?.id && goal.status === "active"),
);
const stageMilestones = computed(() =>
  milestones.value.filter((item) => item.stage_id === currentStage.value?.id),
);
const firstActivity = computed(() => activities.value[0] ?? null);

function outcomeSubtitle(outcome: ProjectOutcomeItem | null): string {
  if (!outcome) return "未设置最终成果";
  const metadata = (outcome.metadata ?? {}) as Record<string, unknown>;
  const bits: string[] = [];
  if (metadata.year) bits.push(`${metadata.year} 年`);
  if (typeof metadata.school === "string" && metadata.school) bits.push(metadata.school);
  if (typeof metadata.major === "string" && metadata.major) bits.push(metadata.major);
  return bits.length > 0 ? bits.join(" · ") : "最终成果";
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [outcomeData, roadmapData, goalData, milestoneData, taskData, activityData] =
      await Promise.all([
        fetchProjectOutcomes(props.projectId),
        fetchRoadmaps(props.projectId, 1, 100),
        fetchGoals(props.projectId, 1, 100),
        fetchMilestones(props.projectId, {page: 1, page_size: 100}),
        fetchTasks(props.projectId, {page: 1, page_size: 100}),
        fetchScheduledActivities({project_id: props.projectId}),
      ]);
    outcomes.value = outcomeData.items;
    const activeRoadmap =
      roadmapData.items.find((item) => item.status === "active") ??
      roadmapData.items.find((item) => item.status === "draft") ??
      null;
    if (activeRoadmap) {
      stages.value = (await fetchStages(props.projectId, activeRoadmap.id)).items;
    }
    goals.value = goalData.items;
    milestones.value = milestoneData.items;
    tasks.value = taskData.items;
    activities.value = activityData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="summary-step">
    <LrCard padding="lg">
      <h2>规划总览</h2>
      <p class="lr-caption">你的项目已经建立了基本学习规划，接下来可以开始执行。</p>

      <p v-if="loading" class="lr-caption">正在汇总初始化结果…</p>
      <LrEmptyState v-else-if="error" title="读取初始化结果失败" :description="error"/>

      <template v-else>
        <div class="summary-hero">
          <span class="summary-kicker">项目最终成果</span>
          <strong>{{ primaryOutcome?.title ?? "未设置最终成果" }}</strong>
          <p>{{ outcomeSubtitle(primaryOutcome) }}</p>
        </div>

        <div class="lr-grid-3 summary-stats">
          <LrStatCard label="阶段目标" :value="currentGoals.length" :hint="currentStage ? `当前阶段：${currentStage.name}` : '尚未设置当前阶段'"/>
          <LrStatCard label="里程碑" :value="stageMilestones.length" hint="当前阶段按需创建"/>
          <LrStatCard label="学习任务" :value="tasks.length" hint="项目全部任务"/>
        </div>

        <div class="summary-columns">
          <section>
            <h3>项目阶段</h3>
            <ul class="stage-list">
              <li v-for="stage in stages" :key="stage.id">
                <span>{{ stage.name }}</span>
                <em>{{ stage.id === currentStage?.id ? "当前阶段" : stage.status === "completed" ? "已完成" : "已建立" }}</em>
              </li>
            </ul>
          </section>
          <section>
            <h3>第一次学习安排</h3>
            <p v-if="firstActivity" class="activity-copy">
              <strong>{{ firstActivity.title ?? tasks.find((task) => task.id === firstActivity?.task_id)?.title ?? "学习任务" }}</strong>
              <span>{{ firstActivity.scheduled_date }} · 预计 {{ firstActivity.planned_minutes }} 分钟 · {{ firstActivity.status === "scheduled" ? "已安排" : firstActivity.status }}</span>
            </p>
            <p v-else class="lr-caption">尚未安排第一次学习，可在项目概览中继续安排。</p>
          </section>
        </div>

        <p class="summary-note">尚未完成的设置：其他阶段的目标、更多学习内容关联和每周投入保障，可以之后继续配置。</p>
      </template>
    </LrCard>

    <ProjectSetupFooter
      primary-label="进入项目工作空间 →"
      :can-skip="false"
      :saved-at="null"
      :error="error"
      @back="emit('back')"
      @next="emit('enter')"
    />
  </div>
</template>

<style scoped>
.summary-step {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.summary-step h2 {
  margin: 0 0 4px;
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-2xl);
  font-weight: 800;
}

.summary-hero {
  padding: 18px;
  margin-top: 16px;
  border-radius: var(--lr-radius-md);
  background: var(--lr-brand-soft);
}

.summary-kicker {
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  font-weight: 700;
}

.summary-hero strong {
  display: block;
  margin-top: 4px;
  color: var(--lr-ink);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-xl);
  font-weight: 800;
}

.summary-hero p {
  margin: 4px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.summary-stats {
  margin-top: 16px;
}

.summary-columns {
  display: grid;
  gap: 18px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  margin-top: 18px;
}

.summary-columns h3 {
  margin: 0 0 8px;
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.stage-list {
  padding: 0;
  margin: 0;
  list-style: none;
}

.stage-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 8px 2px;
  border-bottom: 1px solid var(--lr-border-soft);
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.stage-list em {
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  font-style: normal;
}

.activity-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
  margin: 0;
}

.activity-copy strong {
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
}

.activity-copy span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.summary-note {
  margin: 18px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

@media (max-width: 760px) {
  .summary-columns {
    grid-template-columns: 1fr;
  }
}
</style>