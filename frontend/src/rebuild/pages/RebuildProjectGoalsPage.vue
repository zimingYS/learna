<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import {useRoute, useRouter} from "vue-router";
import {fetchMilestones, fetchGoals, fetchRoadmaps, fetchStages, fetchTasks, createGoal, updateGoal, deleteGoal, createStage, updateStage, deleteStage, applyStageAction, createMilestone, updateMilestone, deleteMilestone, confirmRoadmap, createRoadmap, type GoalItem, type GoalType, type MilestoneItem, type MilestoneStatus, type RoadmapItem, type StageItem, type TaskAction} from "../../api/planning";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import {GOAL_STATUS_LABELS, GOAL_TYPE_LABELS, MILESTONE_STATUS_LABELS, ROADMAP_SOURCE_LABELS, ROADMAP_STATUS_LABELS, STAGE_STATUS_LABELS, TASK_STATUS_LABELS, defaultGoalStageId, stageActions} from "../../views/planning/planning-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";
import LrStatCard from "../components/LrStatCard.vue";

type EditTarget =
  | {kind: "goal"; item: GoalItem | null}
  | {kind: "stage"; item: StageItem | null}
  | {kind: "milestone"; item: MilestoneItem | null};

const route = useRoute();
const router = useRouter();
const projectId = computed(() => String(route.params.projectId ?? ""));
const ADVANCED_KEY = "learna.goals.advanced";
const advancedMode = ref(localStorage.getItem(ADVANCED_KEY) === "1");
const project = ref<ProjectItem | null>(null);
const goals = ref<GoalItem[]>([]);

const roadmaps = ref<RoadmapItem[]>([]);
const stages = ref<StageItem[]>([]);
const milestones = ref<MilestoneItem[]>([]);
const tasks = ref<Awaited<ReturnType<typeof fetchTasks>>["items"]>([]);
const selectedRoadmapId = ref("");
const loading = ref(true);
const error = ref("");
const dialogError = ref("");
const actionId = ref("");
const editTarget = ref<EditTarget | null>(null);
const deleteTarget = ref<{kind: "goal" | "stage" | "milestone"; id: string; name: string} | null>(null);
const completeTarget = ref<StageItem | null>(null);
const goalForm = ref({title: "", description: "", goal_type: "performance" as GoalType, target_at: "", stage_id: ""});
const stageForm = ref({name: "", description: ""});
const milestoneForm = ref({title: "", description: "", status: "pending" as MilestoneStatus});

const selectedRoadmap = computed(() => roadmaps.value.find((item) => item.id === selectedRoadmapId.value) ?? roadmaps.value[0] ?? null);
const sortedStages = computed(() => [...stages.value].sort((left, right) => left.sequence_no - right.sequence_no));
const goalTypeOptions = Object.entries(GOAL_TYPE_LABELS).map(([value, label]) => ({value, label}));
const goalStatusOptions = Object.entries(GOAL_STATUS_LABELS).map(([value, label]) => ({value, label}));
const milestoneStatusOptions = Object.entries(MILESTONE_STATUS_LABELS).map(([value, label]) => ({value, label}));
const roadmapOptions = computed(() => roadmaps.value.map((item) => ({value: item.id, label: `v${item.version} · ${ROADMAP_STATUS_LABELS[item.status]}`})));
const activeGoals = computed(() => goals.value.filter((goal) => goal.status === "active"));
const achievedGoals = computed(() => goals.value.filter((goal) => goal.status === "achieved"));
const cancelledGoals = computed(() => goals.value.filter((goal) => goal.status === "cancelled"));
const pendingStageCount = computed(() => stages.value.filter((stage) => stage.status === "pending").length);
const goalGroups = computed(() => [
  {key: "active", label: "进行中目标", items: activeGoals.value},
  {key: "achieved", label: "完成目标", items: achievedGoals.value},
  ...(cancelledGoals.value.length > 0
    ? [{key: "cancelled", label: "已取消目标", items: cancelledGoals.value}]
    : []),
]);

function stageNameOfGoal(goal: GoalItem): string | null {
  return stages.value.find((stage) => stage.id === goal.stage_id)?.name ?? null;
}

function goalsForStage(stageId: string): GoalItem[] {
  return goals.value.filter(
    (goal) => goal.status === "active" && goal.stage_id === stageId,
  );
}

function openGoalForStage(stage: StageItem): void {
  editTarget.value = {kind: "goal", item: null};
  error.value = "";
  dialogError.value = "";
  goalForm.value = {
    title: "",
    description: "",
    goal_type: "performance",
    target_at: "",
    stage_id: stage.id,
  };
}

const editTitle = computed(() => {
  if (!editTarget.value) return "";
  if (editTarget.value.kind === "goal") return editTarget.value.item ? "编辑目标" : "新建目标";
  if (editTarget.value.kind === "stage") return editTarget.value.item ? "编辑阶段" : "新建阶段";
  return editTarget.value.item ? "编辑里程碑" : "添加里程碑";
});

function tasksOf(stageId: string): typeof tasks.value {
  return tasks.value.filter((task) => task.stage_id === stageId);
}

function tasksOfGoal(stageId: string, goalId: string): typeof tasks.value {
  return tasksOf(stageId).filter((task) => task.goal_id === goalId);
}

function unlinkedTasksOf(stageId: string): typeof tasks.value {
  return tasksOf(stageId).filter((task) => !task.goal_id);
}

function doneTasksOf(stageId: string): number {
  return tasksOf(stageId).filter((task) => task.status === "completed").length;
}

function milestonesOf(stageId: string): MilestoneItem[] {
  return milestones.value.filter((item) => item.stage_id === stageId);
}

function stageProgress(stage: StageItem): number {
  const total = tasksOf(stage.id).length;
  return total === 0 ? 0 : Math.round((doneTasksOf(stage.id) / total) * 100);
}

function stageAcceptance(stage: StageItem): {
  goalsDone: number;
  goalsTotal: number;
  milestonesDone: number;
  milestonesTotal: number;
  tasksDone: number;
  tasksTotal: number;
  tasksOpen: number;
} {
  const goals = goalsForStage(stage.id);
  const milestones = milestonesOf(stage.id);
  const tasks = tasksOf(stage.id);
  return {
    goalsDone: goals.filter((goal) => goal.status === "achieved").length,
    goalsTotal: goals.length,
    milestonesDone: milestones.filter((item) => item.status === "completed").length,
    milestonesTotal: milestones.length,
    tasksDone: tasks.filter((task) => task.status === "completed").length,
    tasksTotal: tasks.length,
    tasksOpen: tasks.filter((task) => task.status !== "completed" && task.status !== "cancelled").length,
  };
}

function requestStageAction(stage: StageItem, action: TaskAction): void {
  if (action === "complete") {
    completeTarget.value = stage;
    return;
  }
  void moveStage(stage, action);
}

async function confirmCompleteStage(): Promise<void> {
  const stage = completeTarget.value;
  if (!stage) return;
  completeTarget.value = null;
  await moveStage(stage, "complete");
}

function openGoalDialog(item: GoalItem | null): void {
  editTarget.value = {kind: "goal", item};
  error.value = "";
  dialogError.value = "";
  goalForm.value = {
    title: item?.title ?? "",
    description: item?.description ?? "",
    goal_type: item?.goal_type ?? "performance",
    target_at: item?.target_at?.slice(0, 10) ?? "",
    stage_id: item?.stage_id ?? defaultGoalStageId(sortedStages.value),
  };
}

function openStageDialog(item: StageItem | null): void {
  if (!selectedRoadmap.value) return;
  editTarget.value = {kind: "stage", item};
  stageForm.value = {name: item?.name ?? "", description: item?.description ?? ""};
}

function toggleAdvancedMode(): void {
  advancedMode.value = !advancedMode.value;
  localStorage.setItem(ADVANCED_KEY, advancedMode.value ? "1" : "0");
}

async function ensureRoadmap(): Promise<boolean> {
  if (selectedRoadmap.value) return true;
  try {
    const roadmap = await createRoadmap(projectId.value, {source: "user", change_summary: "默认路线"});
    selectedRoadmapId.value = roadmap.id;
    await load();
    return true;
  } catch (cause: unknown) {
    error.value = describeError(cause);
    return false;
  }
}

async function openStageDialogFromNormal(): Promise<void> {
  if (!(await ensureRoadmap())) return;
  openStageDialog(null);
}

function goCreateTask(): void {
  void router.push(`/projects/${projectId.value}/tasks?create=1`);
}

function openMilestoneDialog(item: MilestoneItem | null, stageId?: string): void {
  editTarget.value = {kind: "milestone", item};
  milestoneForm.value = {
    title: item?.title ?? "",
    description: item?.description ?? "",
    status: item?.status ?? "pending",
  };
  editTarget.value = {kind: "milestone", item: item ?? ({stage_id: stageId ?? ""} as MilestoneItem)};
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, goalData, roadmapData, taskData, milestoneData] = await Promise.all([
      fetchProject(projectId.value),
      fetchGoals(projectId.value, 1, 50),
      fetchRoadmaps(projectId.value, 1, 30),
      fetchTasks(projectId.value, {page: 1, page_size: 200}),
      fetchMilestones(projectId.value, {page: 1, page_size: 200}),
    ]);
    project.value = projectData;
    goals.value = goalData.items;
    roadmaps.value = roadmapData.items;
    tasks.value = taskData.items;
    milestones.value = milestoneData.items;

    if (!selectedRoadmapId.value) {
      selectedRoadmapId.value = (roadmapData.items.find((item) => item.status === "active") ?? roadmapData.items[0])?.id ?? "";
    }
    if (selectedRoadmap.value) {
      stages.value = (await fetchStages(projectId.value, selectedRoadmap.value.id)).items;
    } else {
      stages.value = [];
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

watch(selectedRoadmapId, async () => {
  if (!selectedRoadmap.value) return;
  try {
    stages.value = (await fetchStages(projectId.value, selectedRoadmap.value.id)).items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
});

function closeEditDialog(): void {
  editTarget.value = null;
  dialogError.value = "";
}

async function saveEdit(): Promise<void> {
  if (!editTarget.value) return;
  const target = editTarget.value;
  dialogError.value = "";
  try {
    if (target.kind === "goal") {
      if (!goalForm.value.stage_id) {
        dialogError.value = "请选择目标归属的阶段；每个阶段目标只能属于一个阶段";
        return;
      }
      const input = {
        title: goalForm.value.title.trim(),
        description: goalForm.value.description.trim() || undefined,
        goal_type: goalForm.value.goal_type,
        target_at: goalForm.value.target_at ? `${goalForm.value.target_at}T23:59:00+08:00` : undefined,
        stage_id: goalForm.value.stage_id,
      };

      if (target.item) await updateGoal(projectId.value, target.item.id, input);
      else await createGoal(projectId.value, input);
    } else if (target.kind === "stage" && selectedRoadmap.value) {
      const input = {name: stageForm.value.name.trim(), description: stageForm.value.description.trim() || undefined};
      if (target.item) await updateStage(projectId.value, selectedRoadmap.value.id, target.item.id, input);
      else await createStage(projectId.value, selectedRoadmap.value.id, {...input, sequence_no: stages.value.length + 1});
    } else if (target.kind === "milestone") {
      const stageId = target.item?.stage_id ?? "";
      const input = {title: milestoneForm.value.title.trim(), description: milestoneForm.value.description.trim() || undefined, status: milestoneForm.value.status};
      if (target.item?.id) await updateMilestone(projectId.value, target.item.id, input);
      else if (stageId) await createMilestone(projectId.value, {stage_id: stageId, title: input.title, description: input.description});
    }
    editTarget.value = null;
    await load();
  } catch (cause: unknown) {
    dialogError.value = describeError(cause);
  }
}

async function updateGoalStatus(item: GoalItem, status: string): Promise<void> {
  if (actionId.value !== "") return;
  actionId.value = item.id;
  try {
    await updateGoal(projectId.value, item.id, {status: status as GoalItem["status"]});
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function moveStage(stage: StageItem, action: TaskAction): Promise<void> {
  if (actionId.value !== "" || !selectedRoadmap.value) return;
  actionId.value = stage.id;
  try {
    await applyStageAction(projectId.value, selectedRoadmap.value.id, stage.id, action);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function confirmCurrentRoadmap(): Promise<void> {
  if (!selectedRoadmap.value || stages.value.length === 0) return;
  try {
    await confirmRoadmap(projectId.value, selectedRoadmap.value.id);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function createNewRoadmap(): Promise<void> {
  try {
    const roadmap = await createRoadmap(projectId.value, {source: "user", change_summary: "新建路线版本"});
    selectedRoadmapId.value = roadmap.id;
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function saveMilestoneStatus(item: MilestoneItem, status: string): Promise<void> {
  try {
    await updateMilestone(projectId.value, item.id, {status: status as MilestoneStatus});
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

function requestDelete(kind: "goal" | "stage" | "milestone", id: string, name: string): void {
  deleteTarget.value = {kind, id, name};
}

async function confirmDelete(): Promise<void> {
  if (!deleteTarget.value) return;
  const target = deleteTarget.value;
  try {
    if (target.kind === "goal") await deleteGoal(projectId.value, target.id, true);
    else if (target.kind === "stage" && selectedRoadmap.value) await deleteStage(projectId.value, selectedRoadmap.value.id, target.id);
    else await deleteMilestone(projectId.value, target.id);
    deleteTarget.value = null;
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page goals-page">
    <div v-if="loading" class="goals-loading">
      <LrSkeleton :height="22" width="240px"/>
      <LrSkeleton :height="100" width="100%"/>
      <LrSkeleton :height="180" width="100%"/>
    </div>
    <LrErrorState v-else-if="error && !project" :message="error" @retry="load"/>
    <template v-else-if="project">
      <RebuildProjectHeader
        :project="project"
        section="规划"
        description="项目最终成果 → 阶段 → 阶段目标 → 里程碑 → 学习任务。"
        :current-stage="sortedStages.find((stage) => stage.status === 'active')?.name"
      >
        <template #actions>
          <LrButton size="sm" variant="secondary" @click="goCreateTask">+ 学习任务</LrButton>
          <LrButton size="sm" variant="ghost" @click="toggleAdvancedMode">{{ advancedMode ? "普通模式" : "高级模式" }}</LrButton>
        </template>
      </RebuildProjectHeader>
      <p v-if="error" class="goals-error" role="alert">{{ error }}</p>
      <p v-if="!advancedMode" class="mode-hint">阶段是目标的归属容器；普通模式隐藏路线版本与里程碑细节，可在「高级模式」中管理。</p>

      <div class="goal-stats">
        <LrStatCard label="目标总数" :value="goals.length" hint="当前项目全部目标"/>
        <LrStatCard label="进行中目标" :value="activeGoals.length" hint="正在推进的目标" tone="info"/>
        <LrStatCard label="待开始阶段" :value="pendingStageCount" hint="当前路线尚未开始的阶段" tone="warning"/>
      </div>

      <div :class="['goals-columns', {'goals-columns--single': !advancedMode}]">
        <LrCard padding="lg" class="goal-panel">
          <div class="section-head">
            <div><h2>目标</h2><p>目标定义方向，阶段负责推进。</p></div>
            <LrButton size="sm" variant="primary" @click="stages.length > 0 ? openGoalDialog(null) : openStageDialogFromNormal()">{{ stages.length > 0 ? "+ 新建目标" : "先建阶段" }}</LrButton>
          </div>
          <LrEmptyState v-if="goals.length === 0" title="还没有目标" description="先写下一个你想达成的结果。" compact/>
          <div v-else class="goal-groups">
            <section v-for="group in goalGroups" :key="group.key" class="goal-group">
              <div class="goal-group-head">
                <h3>{{ group.label }}</h3>
                <span>{{ group.items.length }}</span>
              </div>
              <p v-if="group.items.length === 0" class="goal-group-empty">
                {{ group.key === "active" ? "暂无进行中目标。" : "暂无完成目标。" }}
              </p>
              <article v-for="goal in group.items" :key="goal.id" class="goal-item">
                <div class="goal-main">
                  <div class="goal-title-row"><strong>{{ goal.title }}</strong><LrBadge :tone="goal.status === 'active' ? 'success' : goal.status === 'achieved' ? 'info' : 'neutral'">{{ GOAL_STATUS_LABELS[goal.status] }}</LrBadge></div>
                  <p>{{ goal.description || "暂无目标描述" }}</p>
                  <span class="lr-caption">{{ GOAL_TYPE_LABELS[goal.goal_type] }}<template v-if="goal.target_at"> · 目标日期 {{ goal.target_at.slice(0, 10) }}</template></span>
                  <div class="goal-stage-plan">
                    <span class="goal-stage-label">归属阶段</span>
                    <span v-if="stageNameOfGoal(goal)" class="goal-stage-chip">{{ stageNameOfGoal(goal) }}</span>
                    <span v-else class="lr-caption">未归属阶段</span>
                    <button class="text-action" type="button" @click="openGoalDialog(goal)">调整阶段</button>
                  </div>
                </div>
                <div class="goal-actions">
                  <select :value="goal.status" class="mini-select" aria-label="目标状态" @change="updateGoalStatus(goal, ($event.target as HTMLSelectElement).value)">
                    <option v-for="option in goalStatusOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
                  </select>
                  <LrButton size="sm" variant="ghost" @click="openGoalDialog(goal)">编辑</LrButton>
                  <LrButton size="sm" variant="ghost" @click="requestDelete('goal', goal.id, goal.title)">删除</LrButton>
                </div>
              </article>
            </section>
          </div>
        </LrCard>

        <LrCard v-if="advancedMode" padding="lg" class="roadmap-panel">
          <div class="section-head">
            <div><h2>路线版本</h2><p>阶段和里程碑挂在路线版本下。</p></div>
            <LrButton size="sm" variant="secondary" @click="createNewRoadmap">+ 新版本</LrButton>
          </div>
          <div v-if="roadmaps.length === 0" class="roadmap-empty">
            <p class="lr-muted">还没有路线版本。</p>
            <LrButton size="sm" variant="primary" @click="createNewRoadmap">创建第一版路线</LrButton>
          </div>
          <template v-else>
            <div class="roadmap-switcher">
              <select v-model="selectedRoadmapId" class="roadmap-select" aria-label="选择路线版本">
                <option v-for="option in roadmapOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
              </select>
              <LrBadge v-if="selectedRoadmap" :tone="selectedRoadmap.status === 'active' ? 'success' : selectedRoadmap.status === 'draft' ? 'warning' : 'neutral'">{{ ROADMAP_STATUS_LABELS[selectedRoadmap.status] }}</LrBadge>
            </div>
            <p v-if="selectedRoadmap" class="lr-caption">
              {{ ROADMAP_SOURCE_LABELS[selectedRoadmap.source] }} · {{ selectedRoadmap.change_summary || `路线版本 v${selectedRoadmap.version}` }}
            </p>
            <LrButton v-if="selectedRoadmap?.status === 'draft'" size="sm" variant="primary" :disabled="stages.length === 0" @click="confirmCurrentRoadmap">确认此路线</LrButton>
          </template>
        </LrCard>
      </div>

      <LrCard padding="lg" class="stages-panel">
        <div class="section-head">
          <div><h2>阶段规划</h2><p>阶段承载目标、里程碑与任务；按阶段推进整个项目。</p></div>
          <LrButton size="sm" variant="primary" @click="openStageDialogFromNormal">+ 新建阶段</LrButton>
        </div>

        <LrEmptyState v-if="!selectedRoadmap && advancedMode" title="先创建路线版本" description="有路线版本后才能添加阶段。" compact/>
        <LrEmptyState v-else-if="stages.length === 0" title="还没有阶段" description="添加第一个阶段，把目标拆成可执行的步骤。">
          <template #actions><LrButton variant="primary" @click="openStageDialogFromNormal">新建阶段</LrButton></template>
        </LrEmptyState>
        <div v-else class="stage-timeline">
          <article v-for="(stage, index) in sortedStages" :key="stage.id" class="stage-card">
            <div class="stage-rail">
              <span :class="['stage-number', `stage-number--${stage.status}`]">{{ index + 1 }}</span>
              <span v-if="index < sortedStages.length - 1" class="stage-line" aria-hidden="true"/>
            </div>
            <div class="stage-body">
              <div class="stage-head">
                <div>
                  <h3>{{ stage.name }}</h3>
                  <p>{{ stage.description || "暂无阶段说明" }}</p>
                </div>
                <LrBadge :tone="stage.status === 'completed' ? 'success' : stage.status === 'active' ? 'info' : stage.status === 'skipped' ? 'neutral' : 'warning'">{{ STAGE_STATUS_LABELS[stage.status] }}</LrBadge>
              </div>
              <div class="stage-progress-row">
                <span class="lr-caption">任务 {{ doneTasksOf(stage.id) }}/{{ tasksOf(stage.id).length }} 完成</span>
                <span class="stage-progress"><span :style="{width: `${stageProgress(stage)}%`}"/></span>
                <span class="lr-caption">{{ stageProgress(stage) }}%</span>
              </div>
              <div class="stage-goals">
                <div class="stage-goals-head">
                  <span class="lr-caption">阶段目标 {{ goalsForStage(stage.id).length }}</span>
                  <button v-if="selectedRoadmap?.status !== 'superseded'" class="text-action" type="button" @click="openGoalForStage(stage)">+ 添加目标</button>
                </div>
                <ul v-if="goalsForStage(stage.id).length > 0" class="stage-goal-list">
                  <li v-for="goal in goalsForStage(stage.id)" :key="goal.id" class="stage-goal-item">
                    <span class="stage-goal-dot" aria-hidden="true"/>
                    <div class="stage-goal-copy">
                      <div class="stage-goal-title-row">
                        <strong>{{ goal.title }}</strong>
                        <span class="lr-caption">{{ GOAL_TYPE_LABELS[goal.goal_type] }} · {{ tasksOfGoal(stage.id, goal.id).length }} 个任务</span>
                      </div>
                      <div v-if="tasksOfGoal(stage.id, goal.id).length > 0" class="goal-task-list">
                        <span v-for="task in tasksOfGoal(stage.id, goal.id).slice(0, 4)" :key="task.id" :class="['goal-task-chip', `goal-task-chip--${task.status}`]">
                          {{ task.title }}
                        </span>
                        <span v-if="tasksOfGoal(stage.id, goal.id).length > 4" class="lr-caption">还有 {{ tasksOfGoal(stage.id, goal.id).length - 4 }} 个</span>
                      </div>
                    </div>
                  </li>
                </ul>
                <p v-else class="lr-caption">这个阶段还没有目标，先定义本阶段要取得的能力或结果。</p>
              </div>

              <div v-if="unlinkedTasksOf(stage.id).length > 0" class="stage-task-list">
                <p class="stage-task-list__title">未关联目标的任务</p>
                <div v-for="task in unlinkedTasksOf(stage.id).slice(0, 5)" :key="task.id" class="stage-task-row">
                  <span :class="['task-status-dot', `task-status-dot--${task.status}`]" aria-hidden="true"/>
                  <span class="stage-task-name">{{ task.title }}</span>
                  <span class="lr-caption">{{ TASK_STATUS_LABELS[task.status] }} · P{{ task.priority }}</span>
                </div>
                <p v-if="unlinkedTasksOf(stage.id).length > 5" class="lr-caption">还有 {{ unlinkedTasksOf(stage.id).length - 5 }} 个任务</p>
              </div>
              <p v-else-if="tasksOf(stage.id).length === 0" class="lr-caption stage-task-empty">暂无任务，可在「任务」页补充。</p>
              <div v-if="advancedMode" class="milestone-block">
                <div class="milestone-head"><span class="lr-caption">里程碑 {{ milestonesOf(stage.id).length }}</span><button v-if="selectedRoadmap?.status !== 'superseded'" class="text-action" type="button" @click="openMilestoneDialog(null, stage.id)">+ 添加</button></div>
                <div v-for="milestone in milestonesOf(stage.id)" :key="milestone.id" class="milestone-row">
                  <span class="milestone-title">{{ milestone.title }}</span>
                  <select :value="milestone.status" class="mini-select" aria-label="里程碑状态" @change="saveMilestoneStatus(milestone, ($event.target as HTMLSelectElement).value)">
                    <option v-for="option in milestoneStatusOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
                  </select>
                  <button class="text-action" type="button" @click="openMilestoneDialog(milestone)">编辑</button>
                  <button class="text-action text-action--danger" type="button" @click="requestDelete('milestone', milestone.id, milestone.title)">删除</button>
                </div>
              </div>
              <div class="stage-actions">
                <LrButton v-for="action in stageActions(stage.status)" v-show="advancedMode || action === 'start' || action === 'complete'" :key="action" size="sm" variant="secondary" :disabled="actionId === stage.id" @click="requestStageAction(stage, action)">{{ action === 'start' ? '开始阶段' : action === 'complete' ? '完成阶段' : action === 'skip' ? '跳过' : '重新激活' }}</LrButton>
                <button v-if="selectedRoadmap?.status !== 'superseded'" class="text-action" type="button" @click="openStageDialog(stage)">编辑</button>
                <button v-if="advancedMode && selectedRoadmap?.status !== 'superseded'" class="text-action text-action--danger" type="button" @click="requestDelete('stage', stage.id, stage.name)">删除</button>
              </div>
            </div>
          </article>
        </div>
      </LrCard>
    </template>

    <LrDialog :open="editTarget !== null" :title="editTitle" :description="editTarget?.kind === 'goal' ? '目标定义要达成的结果；不会自动生成任务。' : editTarget?.kind === 'stage' ? '阶段从属于当前路线版本，按顺序推进。' : '里程碑用于标记阶段内的关键节点。'" confirm-label="保存" @close="closeEditDialog" @confirm="saveEdit">
      <p v-if="dialogError" class="dialog-error" role="alert">{{ dialogError }}</p>
      <div v-if="editTarget?.kind === 'goal'" class="dialog-form">
        <LrInput id="goal-title" v-model="goalForm.title" label="目标标题" required placeholder="例如：2027 考研数学达到 120+"/>
        <label class="lr-field"><span class="lr-field__label">目标说明</span><textarea v-model="goalForm.description" class="dialog-textarea" rows="3" placeholder="描述目标的衡量标准"/></label>
        <label class="lr-field"><span class="lr-field__label">目标类型</span><select v-model="goalForm.goal_type" class="dialog-select"><option v-for="option in goalTypeOptions" :key="option.value" :value="option.value">{{ option.label }}</option></select></label>
        <LrInput id="goal-target" v-model="goalForm.target_at" label="目标日期（可选）" type="date"/>
        <div class="goal-stage-options">
          <span class="lr-field__label">归属阶段（每个目标只属于一个阶段）</span>
          <select v-if="stages.length > 0" v-model="goalForm.stage_id" class="dialog-select">
            <option value="" disabled>请选择阶段</option>
            <option v-for="stage in sortedStages" :key="stage.id" :value="stage.id">{{ stage.name }} · {{ STAGE_STATUS_LABELS[stage.status] }}</option>
          </select>
          <p v-else class="lr-caption">当前路线还没有阶段，请先在下方创建阶段。</p>
        </div>
      </div>
      <div v-else-if="editTarget?.kind === 'stage'" class="dialog-form">
        <LrInput id="stage-name" v-model="stageForm.name" label="阶段名称" required placeholder="例如：基础阶段"/>
        <label class="lr-field"><span class="lr-field__label">阶段说明</span><textarea v-model="stageForm.description" class="dialog-textarea" rows="3" placeholder="说明这个阶段要完成什么"/></label>
      </div>
      <div v-else-if="editTarget?.kind === 'milestone'" class="dialog-form">
        <LrInput id="milestone-title" v-model="milestoneForm.title" label="里程碑标题" required placeholder="例如：完成第一章"/>
        <label class="lr-field"><span class="lr-field__label">说明</span><textarea v-model="milestoneForm.description" class="dialog-textarea" rows="3" placeholder="可选说明"/></label>
        <label v-if="editTarget.item?.id" class="lr-field"><span class="lr-field__label">状态</span><select v-model="milestoneForm.status" class="dialog-select"><option v-for="option in milestoneStatusOptions" :key="option.value" :value="option.value">{{ option.label }}</option></select></label>
      </div>
    </LrDialog>

    <LrDialog :open="deleteTarget !== null" title="确认删除" :description="deleteTarget ? `删除「${deleteTarget.name}」后不可恢复。` : ''" confirm-label="删除" danger @close="deleteTarget = null" @confirm="confirmDelete"/>

    <LrDialog
      :open="completeTarget !== null"
      title="完成阶段验收"
      description="完成阶段前请确认阶段的真实完成情况；未完成的任务不会自动消失。"
      confirm-label="确认完成阶段"
      @close="completeTarget = null"
      @confirm="confirmCompleteStage"
    >
      <div v-if="completeTarget" class="stage-acceptance">
        <p class="stage-acceptance__stage">{{ completeTarget.name }}</p>
        <ul>
          <li>阶段目标：{{ stageAcceptance(completeTarget).goalsDone }}/{{ stageAcceptance(completeTarget).goalsTotal }} 已达成</li>
          <li>里程碑：{{ stageAcceptance(completeTarget).milestonesDone }}/{{ stageAcceptance(completeTarget).milestonesTotal }} 已完成</li>
          <li>学习任务：{{ stageAcceptance(completeTarget).tasksDone }}/{{ stageAcceptance(completeTarget).tasksTotal }} 已完成，{{ stageAcceptance(completeTarget).tasksOpen }} 项未完成</li>
        </ul>
        <p v-if="stageAcceptance(completeTarget).tasksOpen > 0 || stageAcceptance(completeTarget).goalsDone < stageAcceptance(completeTarget).goalsTotal" class="stage-acceptance__warning">
          仍有未达成目标或未完成任务，确认后将完成该阶段并进入后续阶段。
        </p>
      </div>
    </LrDialog>
  </div>
</template>

<style scoped>
.goals-loading { display: flex; flex-direction: column; gap: 14px; }
.goals-tabs { display: flex; flex-wrap: wrap; gap: 2px; padding: 4px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); }
.goals-tabs a { padding: 7px 11px; border-radius: 6px; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); text-decoration: none; }
.goals-tabs a:hover { background: var(--lr-surface-muted); }
.goals-tabs a.router-link-active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 500; }
.goals-columns { display: grid; align-items: start; gap: 16px; grid-template-columns: minmax(0, 1.35fr) minmax(280px, 0.8fr); }
.goals-columns--single { grid-template-columns: minmax(0, 1fr); }
.mode-hint { margin: -4px 0 14px; padding: 8px 10px; border-radius: var(--lr-radius-sm); background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-size: var(--lr-text-xs); }
.goal-stats { display: grid; gap: 12px; grid-template-columns: repeat(3, minmax(0, 1fr)); }
.goal-groups { display: flex; flex-direction: column; gap: 16px; margin-top: 14px; }
.goal-group-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding-bottom: 6px; border-bottom: 1px solid var(--lr-border-soft); }
.goal-group-head h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.goal-group-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.goal-group-empty { margin: 12px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.goal-stage-plan { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; margin-top: 8px; }
.goal-stage-label { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.goal-stage-chips { display: flex; flex-wrap: wrap; gap: 5px; }
.goal-stage-chip { display: inline-flex; align-items: center; gap: 4px; padding: 2px 7px; border-radius: var(--lr-radius-pill); background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.goal-stage-chip em { color: var(--lr-ink-tertiary); font-style: normal; }
.goal-stage-options { display: flex; flex-direction: column; gap: 7px; }
.goal-stage-option-list { display: flex; flex-wrap: wrap; gap: 7px 14px; }
.goal-stage-option { display: inline-flex; align-items: center; gap: 5px; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.goal-stage-option input { accent-color: var(--lr-brand); }
.goal-stage-option em { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); font-style: normal; }
.section-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
.section-head h2 { margin: 0 0 4px; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-head p { margin: 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.goal-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 16px 0 0; list-style: none; }
.goal-item { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; padding: 12px 0; border-bottom: 1px solid var(--lr-border-soft); }
.goal-item:last-child { border-bottom: 0; }
.goal-main { min-width: 0; flex: 1; }
.goal-title-row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.goal-title-row strong { color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 500; }
.goal-main p { margin: 4px 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); line-height: 1.55; }
.goal-actions { display: flex; flex-shrink: 0; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 5px; }
.mini-select, .roadmap-select, .dialog-select { min-height: 28px; padding: 0 7px; border: 1px solid var(--lr-border); border-radius: 6px; background: var(--lr-surface); color: var(--lr-ink-secondary); font: inherit; font-size: var(--lr-text-xs); }
.roadmap-switcher { display: flex; align-items: center; gap: 8px; margin-top: 14px; }
.roadmap-select { flex: 1; min-height: 34px; }
.roadmap-empty { padding: 8px 0; }
.roadmap-empty .lr-btn { margin-top: 10px; }
.roadmap-panel > .lr-btn { margin-top: 10px; }
.stages-panel { margin-top: 16px; }
.stage-timeline { display: flex; flex-direction: column; margin-top: 18px; }
.stage-card { display: flex; gap: 14px; }
.stage-rail { display: flex; width: 28px; flex-direction: column; align-items: center; }
.stage-number { display: flex; width: 26px; height: 26px; align-items: center; justify-content: center; border-radius: 50%; background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); font-weight: 500; }
.stage-number--active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); }
.stage-number--completed { background: var(--lr-success-soft); color: var(--lr-success); }
.stage-line { width: 1px; flex: 1; min-height: 26px; background: var(--lr-border-soft); }
.stage-body { flex: 1; min-width: 0; padding: 0 0 22px; }
.stage-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; }
.stage-head h3 { margin: 1px 0 4px; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 700; }
.stage-head p { margin: 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.stage-progress-row { display: flex; align-items: center; gap: 9px; margin-top: 10px; }
.stage-progress { overflow: hidden; height: 5px; flex: 1; border-radius: 99px; background: var(--lr-surface-muted); }
.stage-progress span { display: block; height: 100%; border-radius: inherit; background: var(--lr-brand); }
.stage-task-list { display: flex; flex-direction: column; gap: 3px; padding: 10px 11px; margin-top: 10px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); }
.stage-task-row { display: flex; align-items: center; gap: 7px; font-size: var(--lr-text-xs); }
.task-status-dot { width: 6px; height: 6px; flex-shrink: 0; border-radius: 50%; background: var(--lr-ink-tertiary); }
.task-status-dot--completed { background: var(--lr-success); }
.task-status-dot--in_progress { background: var(--lr-brand); }
.task-status-dot--blocked { background: var(--lr-warning); }
.stage-task-name { overflow: hidden; flex: 1; color: var(--lr-ink); text-overflow: ellipsis; white-space: nowrap; }
.milestone-block { margin-top: 9px; }
.milestone-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.milestone-row { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; padding: 6px 0; }
.milestone-title { flex: 1; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.text-action { padding: 0; border: 0; background: transparent; color: var(--lr-brand-strong); font-size: var(--lr-text-xs); cursor: pointer; }
.text-action--danger { color: var(--lr-danger); }
.stage-actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 11px; }
.dialog-form { display: flex; flex-direction: column; gap: 12px; }
.lr-field { display: flex; flex-direction: column; gap: 5px; }
.lr-field__label { color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.dialog-textarea { width: 100%; padding: 9px 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-base); resize: vertical; }
.dialog-textarea:focus, .dialog-select:focus, .mini-select:focus, .roadmap-select:focus { border-color: var(--lr-brand); outline: none; box-shadow: 0 0 0 3px var(--lr-focus); }
@media (max-width: 1000px) { .goals-columns { grid-template-columns: 1fr; } }
@media (max-width: 700px) { .goal-item { flex-direction: column; } .goal-actions { justify-content: flex-start; } .stage-card { gap: 9px; } }

.goals-error { margin: 0 0 12px; padding: 8px 10px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); color: var(--lr-danger); font-size: var(--lr-text-sm); }
.dialog-error { margin: 0 0 10px; padding: 8px 10px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); color: var(--lr-danger); font-size: var(--lr-text-xs); }
.goals-page > .stages-panel { order: 1; }
.goals-page > .goals-columns { order: 2; }
.stage-goals { margin: 12px 0; padding: 10px 12px; border-radius: 14px; background: var(--lr-brand-soft); }
.stage-goals-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.stage-goal-list { display: flex; flex-direction: column; gap: 5px; padding: 0; margin: 8px 0 0; list-style: none; }
.stage-goal-list li { display: flex; align-items: center; gap: 8px; }
.stage-goal-item { align-items: flex-start !important; }
.stage-goal-copy { min-width: 0; flex: 1; }
.stage-goal-title-row { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; }
.stage-goal-dot { width: 7px; height: 7px; flex-shrink: 0; margin-top: 6px; border-radius: 50%; background: var(--lr-brand); }
.stage-goal-list strong { flex: 1; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.goal-task-list { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 5px; }
.goal-task-chip { padding: 2px 7px; border-radius: var(--lr-radius-pill); background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.goal-task-chip--completed { background: var(--lr-brand-soft); color: var(--lr-brand-strong); }
.stage-task-list__title { margin: 0 0 3px; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); font-weight: 700; }
.stage-task-empty { margin-top: 10px; }
.stage-acceptance { display: flex; flex-direction: column; gap: 10px; }
.stage-acceptance__stage { margin: 0; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-lg); font-weight: 700; }
.stage-acceptance ul { display: flex; flex-direction: column; gap: 6px; padding: 0; margin: 0; list-style: none; }
.stage-acceptance li { padding: 8px 10px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.stage-acceptance__warning { margin: 0; padding: 8px 10px; border-radius: var(--lr-radius-sm); background: var(--lr-warning-soft); color: var(--lr-warning); font-size: var(--lr-text-xs); }
</style>
