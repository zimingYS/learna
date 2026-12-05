<script setup lang="ts">
import {describeError} from "../../../api/http";
import {computed, onMounted, ref} from "vue";

import {
  createMilestone,
  createTask,
  fetchGoals,
  fetchMilestones,
  fetchRoadmaps,
  fetchStages,
  fetchTasks,
  updateTask,
  type GoalItem,
  type MilestoneItem,
  type StageItem,
  type TaskItem,
} from "../../../api/planning";
import {generateTaskBreakdown, type AiTaskDraftItem, generateMilestoneSuggestions, type AiMilestoneDraftItem} from "../../../api/ai";
import LrButton from "../../components/LrButton.vue";
import LrCard from "../../components/LrCard.vue";
import LrDrawer from "../../components/LrDrawer.vue";
import LrEmptyState from "../../components/LrEmptyState.vue";
import LrInput from "../../components/LrInput.vue";
import ContentLinkDrawer from "../../components/setup/ContentLinkDrawer.vue";
import ProjectSetupFooter from "../../components/setup/ProjectSetupFooter.vue";

const props = defineProps<{projectId: string}>();
const emit = defineEmits<{back: []; skip: []; next: []}>();

const stages = ref<StageItem[]>([]);
const goals = ref<GoalItem[]>([]);
const milestones = ref<MilestoneItem[]>([]);
const tasks = ref<TaskItem[]>([]);
type MilestoneAiRow = AiMilestoneDraftItem & {selected: boolean};
const milestoneAiOpen = ref(false);
const milestoneAiLoading = ref(false);
const milestoneAiError = ref("");
const milestoneAiDrafts = ref<MilestoneAiRow[]>([]);
const selectedGoalId = ref("");
const newTaskTitle = ref("");
const newMilestoneTitle = ref("");
const showMore = ref(false);
const priority = ref("3");
const estimatedMinutes = ref("");
const contentTaskId = ref<string | null>(null);
const contentOpen = ref(false);
const taskDrawerOpen = ref(false);
const editingTask = ref<TaskItem | null>(null);
type AiDraftRow = AiTaskDraftItem & {selected: boolean};
const aiOpen = ref(false);
const aiLoading = ref(false);
const aiError = ref("");
const aiDrafts = ref<AiDraftRow[]>([]);
const taskForm = ref({
  title: "",
  description: "",
  priority: "3",
  estimated_minutes: "",
  due_at: "",
  status: "todo",
});
const loading = ref(true);
const saving = ref(false);
const error = ref("");
const savedAt = ref<string | null>(null);

const statusLabels: Record<string, string> = {
  todo: "待开始",
  in_progress: "进行中",
  blocked: "受阻",
  completed: "已完成",
  cancelled: "已取消",
};

const selectedGoal = computed(() => goals.value.find((goal) => goal.id === selectedGoalId.value) ?? null);
const currentStage = computed(() =>
  stages.value.find((stage) => stage.id === selectedGoal.value?.stage_id) ??
  stages.value.find((stage) => stage.status === "active") ??
  stages.value[0] ??
  null,
);
const stageMilestones = computed(() =>
  milestones.value.filter((item) => item.stage_id === currentStage.value?.id),
);
const goalTasks = computed(() => tasks.value.filter((item) => item.goal_id === selectedGoalId.value));

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const roadmaps = await fetchRoadmaps(props.projectId, 1, 100);
    const activeRoadmap = roadmaps.items.find((item) => item.status === "active");
    if (!activeRoadmap) {
      error.value = "还没有已确认的阶段规划，请返回上一步完成阶段确认";
      return;
    }
    const stageData = await fetchStages(props.projectId, activeRoadmap.id);
    stages.value = stageData.items.slice().sort((a, b) => a.sequence_no - b.sequence_no);

    const goalData = await fetchGoals(props.projectId, 1, 100);
    goals.value = goalData.items.filter((goal) => goal.status === "active" && goal.stage_id);
    selectedGoalId.value = goals.value[0]?.id ?? "";

    const [milestoneData, taskData] = await Promise.all([
      fetchMilestones(props.projectId, {page: 1, page_size: 100}),
      fetchTasks(props.projectId, {page: 1, page_size: 100}),
    ]);
    milestones.value = milestoneData.items;
    tasks.value = taskData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function addTask(): Promise<void> {
  if (!selectedGoal.value) {
    error.value = "请先选择一个阶段目标";
    return;
  }
  if (!newTaskTitle.value.trim()) {
    error.value = "请输入任务名称";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    await createTask(props.projectId, {
      title: newTaskTitle.value.trim(),
      stage_id: selectedGoal.value.stage_id,
      goal_id: selectedGoal.value.id,
      priority: Number(priority.value) || 3,
      estimated_minutes: estimatedMinutes.value ? Number(estimatedMinutes.value) : undefined,
    });
    newTaskTitle.value = "";
    estimatedMinutes.value = "";
    const taskData = await fetchTasks(props.projectId, {page: 1, page_size: 100});
    tasks.value = taskData.items;
    savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function addMilestone(): Promise<void> {
  if (!currentStage.value) {
    error.value = "请先选择阶段";
    return;
  }
  if (!newMilestoneTitle.value.trim()) {
    error.value = "请输入里程碑名称";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    await createMilestone(props.projectId, {
      stage_id: currentStage.value.id,
      goal_id: selectedGoal.value?.id ?? null,
      title: newMilestoneTitle.value.trim(),
    });
    newMilestoneTitle.value = "";
    const data = await fetchMilestones(props.projectId, {page: 1, page_size: 100});
    milestones.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function openAiMilestones(): Promise<void> {
  if (!currentStage.value) {
    error.value = "请先选择阶段";
    return;
  }
  milestoneAiOpen.value = true;
  milestoneAiLoading.value = true;
  milestoneAiError.value = "";
  milestoneAiDrafts.value = [];
  try {
    const data = await generateMilestoneSuggestions({
      project_id: props.projectId,
      stage_id: currentStage.value.id,
      goal_id: selectedGoal.value?.id ?? null,
    });
    milestoneAiDrafts.value = data.milestones.map((item) => ({...item, selected: true}));
  } catch (cause: unknown) {
    milestoneAiError.value = describeError(cause);
  } finally {
    milestoneAiLoading.value = false;
  }
}

async function createAiMilestones(): Promise<void> {
  if (!currentStage.value) return;
  const selected = milestoneAiDrafts.value.filter((draft) => draft.selected && draft.title.trim());
  if (selected.length === 0) {
    milestoneAiError.value = "请至少选择一个里程碑";
    return;
  }
  saving.value = true;
  milestoneAiError.value = "";
  try {
    for (const draft of selected) {
      await createMilestone(props.projectId, {
        stage_id: currentStage.value.id,
        goal_id: selectedGoal.value?.id ?? null,
        title: draft.title.trim(),
        description: draft.description?.trim() || undefined,
      });
    }
    milestoneAiOpen.value = false;
    const data = await fetchMilestones(props.projectId, {page: 1, page_size: 100});
    milestones.value = data.items;
  } catch (cause: unknown) {
    milestoneAiError.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

function openContent(task: TaskItem): void {
  contentTaskId.value = task.id;
  contentOpen.value = true;
}

async function openAiBreakdown(): Promise<void> {
  if (!selectedGoal.value) {
    error.value = "请先选择一个阶段目标";
    return;
  }
  aiOpen.value = true;
  aiLoading.value = true;
  aiError.value = "";
  aiDrafts.value = [];
  try {
    const data = await generateTaskBreakdown({
      project_id: props.projectId,
      goal_id: selectedGoal.value.id,
    });
    aiDrafts.value = data.tasks.map((task) => ({...task, selected: true}));
  } catch (cause: unknown) {
    aiError.value = describeError(cause);
  } finally {
    aiLoading.value = false;
  }
}

async function createAiTasks(): Promise<void> {
  if (!selectedGoal.value) return;
  const selected = aiDrafts.value.filter((draft) => draft.selected && draft.title.trim());
  if (selected.length === 0) {
    aiError.value = "请至少选择一个任务";
    return;
  }
  saving.value = true;
  aiError.value = "";
  try {
    for (const draft of selected) {
      await createTask(props.projectId, {
        title: draft.title.trim(),
        description: draft.description?.trim() || undefined,
        stage_id: selectedGoal.value.stage_id,
        goal_id: selectedGoal.value.id,
        priority: draft.priority,
        estimated_minutes: draft.estimated_minutes ?? undefined,
      });
    }
    const taskData = await fetchTasks(props.projectId, {page: 1, page_size: 100});
    tasks.value = taskData.items;
    aiOpen.value = false;
    savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
  } catch (cause: unknown) {
    aiError.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

function openTaskEditor(task: TaskItem): void {
  editingTask.value = task;
  taskForm.value = {
    title: task.title,
    description: task.description ?? "",
    priority: String(task.priority),
    estimated_minutes: task.estimated_minutes == null ? "" : String(task.estimated_minutes),
    due_at: task.due_at?.slice(0, 10) ?? "",
    status: task.status,
  };
  taskDrawerOpen.value = true;
}

async function saveTaskEditor(): Promise<void> {
  if (!editingTask.value) return;
  if (!taskForm.value.title.trim()) {
    error.value = "任务名称不能为空";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    await updateTask(props.projectId, editingTask.value.id, {
      title: taskForm.value.title.trim(),
      description: taskForm.value.description.trim() || null,
      priority: Number(taskForm.value.priority) || 3,
      estimated_minutes: taskForm.value.estimated_minutes
        ? Number(taskForm.value.estimated_minutes)
        : null,
      due_at: taskForm.value.due_at ? `${taskForm.value.due_at}T23:59:00+08:00` : null,
      status: taskForm.value.status as TaskItem["status"],
    });
    taskDrawerOpen.value = false;
    const data = await fetchTasks(props.projectId, {page: 1, page_size: 100});
    tasks.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function handleNext(): Promise<void> {
  if (tasks.value.length === 0) {
    error.value = "还没有创建学习任务；可以添加一个，或选择跳过此步";
    return;
  }
  emit("next");
}

onMounted(load);
</script>

<template>
  <div class="task-step">
    <LrCard padding="lg">
      <div class="section-head">
        <div>
          <h2>把阶段目标拆解为行动</h2>
          <p class="lr-caption">任务应该直接服务于目标。任务默认只需要名称，其他信息可以后续补充。</p>
        </div>
      </div>

      <p v-if="loading" class="lr-caption">正在读取目标、里程碑与任务…</p>
      <LrEmptyState
        v-else-if="goals.length === 0"
        title="当前阶段还没有目标"
        description="先返回上一步创建阶段目标，才能把目标拆解为任务。"
      />
      <div v-else class="task-layout">
        <aside class="goal-column" aria-label="阶段目标">
          <p class="column-title">阶段目标</p>
          <button
            v-for="goal in goals"
            :key="goal.id"
            type="button"
            :class="['goal-item', {active: goal.id === selectedGoalId}]"
            @click="selectedGoalId = goal.id"
          >
            <span>{{ goal.title }}</span>
            <small>{{ tasks.filter((task) => task.goal_id === goal.id).length }} 个任务</small>
          </button>
        </aside>

        <section class="milestone-column">
          <div class="column-head">
            <p class="column-title">里程碑（可选）</p>
            <LrButton size="sm" variant="secondary" :loading="milestoneAiLoading" @click="openAiMilestones">AI 建议里程碑</LrButton>
          </div>
          <ul v-if="stageMilestones.length > 0" class="milestone-list">
            <li v-for="milestone in stageMilestones" :key="milestone.id">{{ milestone.title }}</li>
          </ul>
          <p v-else class="lr-caption">还没有里程碑，小型项目可以跳过。</p>
          <div class="inline-add">
            <input v-model="newMilestoneTitle" type="text" placeholder="添加里程碑名称" aria-label="里程碑名称" @keydown.enter="addMilestone">
            <LrButton size="sm" variant="secondary" :loading="saving" @click="addMilestone">添加</LrButton>
          </div>
        </section>

        <section class="task-column">
          <div class="column-head">
            <p class="column-title">学习任务</p>
            <LrButton size="sm" variant="secondary" :loading="aiLoading" @click="openAiBreakdown">AI 拆解任务</LrButton>
          </div>
          <div class="task-quick-add">
            <input v-model="newTaskTitle" type="text" placeholder="输入任务名称，按 Enter 添加" aria-label="任务名称" @keydown.enter="addTask">
            <LrButton size="sm" variant="primary" :loading="saving" @click="addTask">添加</LrButton>
          </div>
          <button class="more-toggle" type="button" @click="showMore = !showMore">{{ showMore ? "收起更多设置" : "更多设置（可选）" }}</button>
          <div v-if="showMore" class="more-settings">
            <LrInput id="task-priority" v-model="priority" label="优先级（1–5）" type="number"/>
            <LrInput id="task-minutes" v-model="estimatedMinutes" label="预计时长（分钟）" type="number"/>
          </div>

          <LrEmptyState v-if="goalTasks.length === 0" title="这个目标还没有任务" description="从上方输入任务名称即可创建。" compact/>
          <ul v-else class="task-list">
            <li v-for="task in goalTasks" :key="task.id">
              <div class="task-copy">
                <strong>{{ task.title }}</strong>
                <small>{{ statusLabels[task.status] }} · {{ currentStage?.name ?? "未归属阶段" }}</small>
              </div>
              <LrButton size="sm" variant="ghost" @click="openTaskEditor(task)">编辑</LrButton>
              <LrButton size="sm" variant="ghost" @click="openContent(task)">关联内容</LrButton>
            </li>
          </ul>
        </section>
      </div>
    </LrCard>

    <ProjectSetupFooter
      :can-skip="true"
      :saving="saving"
      :saved-at="savedAt"
      :error="error"
      @back="emit('back')"
      @skip="emit('skip')"
      @next="handleNext"
    />
  </div>

  <ContentLinkDrawer
    :open="contentOpen"
    :project-id="projectId"
    :task-id="contentTaskId"
    @close="contentOpen = false"
  />

  <LrDrawer
    :open="taskDrawerOpen"
    title="编辑学习任务"
    description="任务状态可从详情调整；卡片主操作仍以勾选完成为准。"
    @close="taskDrawerOpen = false"
  >
    <div class="task-editor">
      <LrInput id="task-edit-title" v-model="taskForm.title" label="任务名称" required/>
      <label class="task-edit-textarea">
        <span class="lr-field__label">任务描述</span>
        <textarea v-model="taskForm.description" rows="3"/>
      </label>
      <div class="task-edit-grid">
        <LrInput id="task-edit-priority" v-model="taskForm.priority" label="优先级（1–5）" type="number"/>
        <LrInput id="task-edit-minutes" v-model="taskForm.estimated_minutes" label="预计用时（分钟）" type="number"/>
        <LrInput id="task-edit-due" v-model="taskForm.due_at" label="截止日期（可选）" type="date"/>
        <label class="lr-field">
          <span class="lr-field__label">任务状态</span>
          <select v-model="taskForm.status" class="task-edit-select">
            <option value="todo">待开始</option>
            <option value="in_progress">进行中</option>
            <option value="blocked">受阻</option>
            <option value="completed">已完成</option>
            <option value="cancelled">已取消</option>
          </select>
        </label>
      </div>
    </div>
    <template #footer>
      <div class="task-editor-actions">
        <LrButton variant="ghost" @click="taskDrawerOpen = false">取消</LrButton>
        <LrButton variant="primary" :loading="saving" @click="saveTaskEditor">保存任务</LrButton>
      </div>
    </template>
  </LrDrawer>

  <LrDrawer
    :open="aiOpen"
    title="AI 任务草案"
    description="AI 只生成草案；勾选并确认后才会创建正式学习任务。"
    @close="aiOpen = false"
  >
    <div class="ai-task-drafts">
      <p v-if="aiLoading" class="lr-caption">正在根据目标、完成条件和已有任务生成草案…</p>
      <p v-if="aiError" class="ai-error" role="alert">{{ aiError }}</p>
      <LrEmptyState v-if="!aiLoading && aiDrafts.length === 0" title="没有生成任务草案" description="可以重试，或关闭后手动添加任务。">
        <template #actions>
          <LrButton size="sm" variant="secondary" @click="openAiBreakdown">重新生成</LrButton>
        </template>
      </LrEmptyState>
      <div v-else class="ai-draft-list">
        <label v-for="(draft, index) in aiDrafts" :key="index" :class="['ai-draft-row', {selected: draft.selected}]">
          <input v-model="draft.selected" type="checkbox">
          <div class="ai-draft-copy">
            <input v-model="draft.title" type="text" aria-label="AI 任务名称">
            <textarea v-model="draft.description" rows="2" aria-label="AI 任务说明"/>
            <small>
              <template v-if="draft.rationale">{{ draft.rationale }} · </template>
              P{{ draft.priority }}<template v-if="draft.estimated_minutes"> · {{ draft.estimated_minutes }} 分钟</template>
            </small>
          </div>
        </label>
      </div>
    </div>
    <template #footer>
      <div class="drawer-actions">
        <LrButton variant="ghost" @click="aiOpen = false">取消</LrButton>
        <LrButton variant="primary" :loading="saving" :disabled="aiDrafts.length === 0" @click="createAiTasks">创建选中任务</LrButton>
      </div>
    </template>
  </LrDrawer>

  <LrDrawer
    :open="milestoneAiOpen"
    title="AI 里程碑草案"
    description="AI 只生成草案；勾选并确认后才会创建正式里程碑。"
    @close="milestoneAiOpen = false"
  >
    <div class="ai-task-drafts">
      <p v-if="milestoneAiLoading" class="lr-caption">正在根据阶段与目标生成里程碑草案…</p>
      <p v-if="milestoneAiError" class="ai-error" role="alert">{{ milestoneAiError }}</p>
      <LrEmptyState v-if="!milestoneAiLoading && milestoneAiDrafts.length === 0" title="没有生成里程碑草案" description="可以重试，或关闭后手动添加。">
        <template #actions>
          <LrButton size="sm" variant="secondary" @click="openAiMilestones">重新生成</LrButton>
        </template>
      </LrEmptyState>
      <div v-else class="ai-draft-list">
        <label v-for="(draft, index) in milestoneAiDrafts" :key="index" :class="['ai-draft-row', {selected: draft.selected}]">
          <input v-model="draft.selected" type="checkbox">
          <div class="ai-draft-copy">
            <input v-model="draft.title" type="text" aria-label="AI 里程碑名称">
            <textarea v-model="draft.description" rows="2" aria-label="AI 里程碑说明"/>
            <small v-if="draft.rationale">{{ draft.rationale }}</small>
          </div>
        </label>
      </div>
    </div>
    <template #footer>
      <div class="drawer-actions">
        <LrButton variant="ghost" @click="milestoneAiOpen = false">取消</LrButton>
        <LrButton variant="primary" :loading="saving" :disabled="milestoneAiDrafts.length === 0" @click="createAiMilestones">创建选中里程碑</LrButton>
      </div>
    </template>
  </LrDrawer>
</template>

<style scoped>
.task-step {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.section-head h2 {
  margin: 0 0 4px;
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-xl);
  font-weight: 800;
}

.task-layout {
  display: grid;
  align-items: start;
  gap: 14px;
  grid-template-columns: minmax(190px, 0.8fr) minmax(220px, 1fr) minmax(0, 1.6fr);
  margin-top: 14px;
}

.goal-column,
.milestone-column,
.task-column {
  min-width: 0;
  padding: 12px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface-muted);
}

.task-column {
  background: var(--lr-surface);
}

.column-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.column-title {
  margin: 0 0 8px;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
  font-weight: 700;
}

.goal-item {
  display: flex;
  width: 100%;
  flex-direction: column;
  gap: 2px;
  padding: 9px 10px;
  margin-bottom: 4px;
  border: 0;
  border-radius: var(--lr-radius-sm);
  background: transparent;
  color: var(--lr-ink-secondary);
  font: inherit;
  font-size: var(--lr-text-sm);
  text-align: left;
  cursor: pointer;
}

.goal-item:hover,
.goal-item.active {
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
}

.goal-item small {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.milestone-list {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 0;
  margin: 0 0 10px;
  list-style: none;
}

.milestone-list li {
  padding: 7px 8px;
  border-left: 2px solid var(--lr-brand);
  background: var(--lr-surface);
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.inline-add,
.task-quick-add {
  display: flex;
  gap: 6px;
}

.inline-add input,
.task-quick-add input,
.more-settings input {
  min-width: 0;
  flex: 1;
  min-height: 34px;
  padding: 0 9px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-sm);
}

.more-toggle {
  padding: 0;
  margin: 8px 0;
  border: 0;
  background: transparent;
  color: var(--lr-brand-strong);
  font: inherit;
  font-size: var(--lr-text-xs);
  cursor: pointer;
}

.more-settings {
  display: grid;
  gap: 8px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  margin-bottom: 8px;
}

.task-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 0;
  margin: 10px 0 0;
  list-style: none;
}

.task-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 9px 8px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.task-copy {
  min-width: 0;
}

.task-copy strong {
  display: block;
  overflow: hidden;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.task-copy small {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.task-editor {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.task-edit-textarea {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.task-edit-textarea textarea,
.task-edit-select {
  width: 100%;
  padding: 8px 10px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-sm);
  resize: vertical;
}

.task-edit-grid {
  display: grid;
  gap: 10px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.task-editor-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

@media (max-width: 1000px) {
  .task-layout {
    grid-template-columns: 1fr;
  }

  .goal-column {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .goal-column .column-title {
    width: 100%;
  }

  .goal-item {
    width: auto;
  }
}
</style>