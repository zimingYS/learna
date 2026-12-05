<script setup lang="ts">
import {describeError} from "../../../api/http";
import {computed, onMounted, ref} from "vue";

import {
  createGoal,
  createMilestone,
  fetchGoals,
  fetchMilestones,
  fetchRoadmaps,
  fetchStages,
  updateGoal,
  type GoalItem,
  type MilestoneItem,
  type StageItem,
} from "../../../api/planning";
import {generateGoalSuggestions, type AiGoalDraftItem} from "../../../api/ai";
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
const selectedStageId = ref("");
const newMilestoneTitle = ref("");
const milestoneSaving = ref(false);
type GoalAiRow = AiGoalDraftItem & {selected: boolean; criteriaText: string};
const aiOpen = ref(false);
const aiLoading = ref(false);
const aiError = ref("");
const aiDrafts = ref<GoalAiRow[]>([]);
const loading = ref(true);
const saving = ref(false);
const error = ref("");
const savedAt = ref<string | null>(null);
const drawerOpen = ref(false);
const editing = ref<GoalItem | null>(null);
const contentGoalId = ref<string | null>(null);
const contentOpen = ref(false);
const goalForm = ref({
  title: "",
  description: "",
  expected_result: "",
  criteria: [""],
  target_at: "",
});

const currentStage = computed(
  () => stages.value.find((stage) => stage.id === selectedStageId.value) ?? null,
);
const stageGoals = computed(() =>
  goals.value.filter((goal) => goal.stage_id === selectedStageId.value && goal.status === "active"),
);
const stageMilestones = computed(() =>
  milestones.value.filter((item) => item.stage_id === selectedStageId.value),
);
const readOnly = computed(() => currentStage.value?.status === "completed");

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
    const activeStage = stages.value.find((stage) => stage.status === "active");
    selectedStageId.value = activeStage?.id ?? stages.value[0]?.id ?? "";
    const goalData = await fetchGoals(props.projectId, 1, 100);
    goals.value = goalData.items;
    const milestoneData = await fetchMilestones(props.projectId, {page: 1, page_size: 100});
    milestones.value = milestoneData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function openCreate(): void {
  editing.value = null;
  goalForm.value = {title: "", description: "", expected_result: "", criteria: [""], target_at: ""};
  drawerOpen.value = true;
  error.value = "";
}

function openEdit(goal: GoalItem): void {
  editing.value = goal;
  const definition = goal.target_definition;
  goalForm.value = {
    title: goal.title,
    description: goal.description ?? "",
    expected_result: definition?.expected_result ?? "",
    criteria:
      definition?.completion_criteria && definition.completion_criteria.length > 0
        ? [...definition.completion_criteria]
        : [""],
    target_at: goal.target_at?.slice(0, 10) ?? "",
  };
  drawerOpen.value = true;
}

function addCriterion(): void {
  goalForm.value.criteria.push("");
}

function openContent(goal: GoalItem): void {
  contentGoalId.value = goal.id;
  contentOpen.value = true;
}

async function openAiGoals(): Promise<void> {
  if (!selectedStageId.value) {
    error.value = "请先选择阶段";
    return;
  }
  aiOpen.value = true;
  aiLoading.value = true;
  aiError.value = "";
  aiDrafts.value = [];
  try {
    const data = await generateGoalSuggestions({
      project_id: props.projectId,
      stage_id: selectedStageId.value,
    });
    aiDrafts.value = data.goals.map((goal) => ({
      ...goal,
      selected: true,
      criteriaText: goal.completion_criteria.join("\n"),
    }));
  } catch (cause: unknown) {
    aiError.value = describeError(cause);
  } finally {
    aiLoading.value = false;
  }
}

async function createAiGoals(): Promise<void> {
  const selected = aiDrafts.value.filter((draft) => draft.selected && draft.title.trim());
  if (selected.length === 0) {
    aiError.value = "请至少选择一个目标";
    return;
  }
  saving.value = true;
  aiError.value = "";
  try {
    for (const draft of selected) {
      const criteria = draft.criteriaText
        .split("\n")
        .map((item) => item.trim())
        .filter(Boolean);
      await createGoal(props.projectId, {
        title: draft.title.trim(),
        description: draft.description?.trim() || undefined,
        stage_id: selectedStageId.value,
        goal_type: "performance",
        target_definition:
          draft.expected_result?.trim() || criteria.length > 0
            ? {
                expected_result: draft.expected_result?.trim() || undefined,
                completion_criteria: criteria,
                evidence_required: criteria.length > 0,
              }
            : undefined,
      });
    }
    aiOpen.value = false;
    const goalData = await fetchGoals(props.projectId, 1, 100);
    goals.value = goalData.items;
    savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
  } catch (cause: unknown) {
    aiError.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function addMilestone(): Promise<void> {
  if (!selectedStageId.value || !newMilestoneTitle.value.trim()) return;
  milestoneSaving.value = true;
  error.value = "";
  try {
    await createMilestone(props.projectId, {
      stage_id: selectedStageId.value,
      goal_id: stageGoals.value.length === 1 ? stageGoals.value[0]?.id : null,
      title: newMilestoneTitle.value.trim(),
    });
    newMilestoneTitle.value = "";
    const data = await fetchMilestones(props.projectId, {page: 1, page_size: 100});
    milestones.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    milestoneSaving.value = false;
  }
}

function removeCriterion(index: number): void {
  goalForm.value.criteria.splice(index, 1);
  if (goalForm.value.criteria.length === 0) goalForm.value.criteria.push("");
}

async function saveGoal(): Promise<void> {
  if (!selectedStageId.value) {
    error.value = "请先选择阶段";
    return;
  }
  if (!goalForm.value.title.trim()) {
    error.value = "请填写目标名称";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    const criteria = goalForm.value.criteria
      .map((item) => item.trim())
      .filter(Boolean);
    const targetDefinition =
      goalForm.value.expected_result.trim() || criteria.length > 0
        ? {
            expected_result: goalForm.value.expected_result.trim() || undefined,
            completion_criteria: criteria,
            evidence_required: criteria.length > 0,
          }
        : undefined;
    const payload = {
      title: goalForm.value.title.trim(),
      description: goalForm.value.description.trim() || undefined,
      stage_id: selectedStageId.value,
      target_definition: targetDefinition,
      target_at: goalForm.value.target_at
        ? `${goalForm.value.target_at}T23:59:00+08:00`
        : undefined,
    };
    if (editing.value) {
      await updateGoal(props.projectId, editing.value.id, payload);
    } else {
      await createGoal(props.projectId, payload);
    }
    drawerOpen.value = false;
    savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
    const goalData = await fetchGoals(props.projectId, 1, 100);
    goals.value = goalData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function handleNext(): Promise<void> {
  if (stageGoals.value.length === 0) {
    error.value = "当前阶段还没有目标；可以添加一个，或选择跳过此步稍后完善";
    return;
  }
  emit("next");
}

onMounted(load);
</script>

<template>
  <div class="goal-step">
    <LrCard padding="lg">
      <div class="section-head">
        <div>
          <h2>先完善当前阶段</h2>
          <p class="lr-caption">选择阶段，为它设定具体的学习目标；其他阶段可以稍后完善。</p>
        </div>
        <div class="section-actions">
          <LrButton size="sm" variant="secondary" :loading="aiLoading" :disabled="readOnly" @click="openAiGoals">AI 生成阶段目标</LrButton>
          <LrButton size="sm" variant="primary" :disabled="readOnly" @click="openCreate">+ 添加阶段目标</LrButton>
        </div>
      </div>

      <p v-if="loading" class="lr-caption">正在读取阶段与目标…</p>
      <LrEmptyState
        v-else-if="stages.length === 0"
        title="还没有阶段"
        description="请先返回上一步完成阶段规划。"
      />
      <div v-else class="goal-layout">
        <aside class="stage-nav" aria-label="项目阶段">
          <p class="stage-nav__title">项目阶段</p>
          <button
            v-for="stage in stages"
            :key="stage.id"
            type="button"
            :class="['stage-nav__item', {active: selectedStageId === stage.id}]"
            @click="selectedStageId = stage.id"
          >
            <span>{{ stage.name }}</span>
            <em v-if="stage.status === 'active'">当前</em>
            <em v-else-if="stage.status === 'completed'">已完成</em>
          </button>
        </aside>

        <section class="goal-panel">
          <div class="goal-panel__head">
            <div>
              <h3>{{ currentStage?.name ?? "选择阶段" }}</h3>
              <p class="lr-caption">本阶段需要取得哪些学习成果？完成条件用于判断是否达成，不强制使用百分比。</p>
            </div>
          </div>

          <LrEmptyState
            v-if="stageGoals.length === 0"
            title="这个阶段还没有目标"
            description="添加第一个目标，让它成为阶段内所有任务的共同方向。"
            compact
          >
            <template #actions>
              <LrButton v-if="!readOnly" size="sm" variant="primary" @click="openCreate">添加阶段目标</LrButton>
            </template>
          </LrEmptyState>

          <div v-else class="goal-list">
            <article v-for="goal in stageGoals" :key="goal.id" class="goal-card">
              <div class="goal-card__head">
                <strong>{{ goal.title }}</strong>
                <div class="goal-card__actions">
                  <LrButton size="sm" variant="ghost" @click="openContent(goal)">关联内容</LrButton>
                  <LrButton size="sm" variant="ghost" @click="openEdit(goal)">编辑</LrButton>
                </div>
              </div>
              <p v-if="goal.description" class="goal-description">{{ goal.description }}</p>
              <p v-if="goal.target_definition?.expected_result" class="goal-line">
                <span>预期成果</span>{{ goal.target_definition.expected_result }}
              </p>
              <div v-if="goal.target_definition?.completion_criteria?.length" class="criteria">
                <span class="criteria__label">完成条件</span>
                <ul>
                  <li v-for="(criterion, index) in goal.target_definition.completion_criteria" :key="index">{{ criterion }}</li>
                </ul>
              </div>
              <p v-if="goal.target_at" class="goal-date">目标日期：{{ goal.target_at.slice(0, 10) }}</p>
            </article>
          </div>

          <details class="milestone-fold">
            <summary>里程碑（可选）</summary>
            <ul v-if="stageMilestones.length > 0" class="milestone-list">
              <li v-for="milestone in stageMilestones" :key="milestone.id">{{ milestone.title }}</li>
            </ul>
            <div class="milestone-add">
              <input v-model="newMilestoneTitle" type="text" placeholder="添加里程碑名称" aria-label="里程碑名称" @keydown.enter="addMilestone">
              <LrButton size="sm" variant="secondary" :loading="milestoneSaving" @click="addMilestone">添加</LrButton>
            </div>
          </details>

          <p class="later-note">稍后完善其他阶段目标：可在「规划」页随时补充。</p>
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

  <LrDrawer
    :open="drawerOpen"
    :title="editing ? '编辑阶段目标' : '添加阶段目标'"
    description="完成条件用于判断目标是否达成，不强制使用百分比。"
    @close="drawerOpen = false"
  >
    <div class="drawer-form">
      <LrInput id="goal-title" v-model="goalForm.title" label="目标名称" required placeholder="例如：建立高等数学基础知识体系"/>
      <label class="drawer-textarea">
        <span class="lr-field__label">目标描述</span>
        <textarea v-model="goalForm.description" rows="2" placeholder="描述本阶段要取得的学习成果"/>
      </label>
      <LrInput id="goal-expected" v-model="goalForm.expected_result" label="预期成果（可选）" placeholder="描述达成时的具体表现"/>
      <div class="criteria-editor">
        <span class="lr-field__label">完成条件</span>
        <div v-for="(criterion, index) in goalForm.criteria" :key="index" class="criterion-row">
          <input
            :value="criterion"
            type="text"
            :placeholder="`完成条件 ${index + 1}`"
            @input="goalForm.criteria[index] = ($event.target as HTMLInputElement).value"
          >
          <LrButton size="sm" variant="ghost" @click="removeCriterion(index)">移除</LrButton>
        </div>
        <LrButton size="sm" variant="secondary" @click="addCriterion">+ 添加条件</LrButton>
      </div>
      <LrInput id="goal-target" v-model="goalForm.target_at" label="目标日期（可选）" type="date"/>
    </div>
    <template #footer>
      <div class="drawer-actions">
        <LrButton variant="ghost" @click="drawerOpen = false">取消</LrButton>
        <LrButton variant="primary" :loading="saving" @click="saveGoal">保存目标</LrButton>
      </div>
    </template>
  </LrDrawer>

  <ContentLinkDrawer
    :open="contentOpen"
    :project-id="projectId"
    :goal-id="contentGoalId"
    @close="contentOpen = false"
  />

  <LrDrawer
    :open="aiOpen"
    title="AI 阶段目标草案"
    description="AI 只生成草案；勾选并确认后才会创建正式阶段目标。"
    @close="aiOpen = false"
  >
    <div class="ai-goal-list">
      <p v-if="aiLoading" class="lr-caption">正在根据项目最终成果与当前阶段生成目标草案…</p>
      <p v-if="aiError" class="ai-goal-error" role="alert">{{ aiError }}</p>
      <LrEmptyState v-if="!aiLoading && aiDrafts.length === 0" title="没有生成阶段目标草案" description="可以重试，或关闭后手动添加。">
        <template #actions>
          <LrButton size="sm" variant="secondary" @click="openAiGoals">重新生成</LrButton>
        </template>
      </LrEmptyState>
      <label v-for="(draft, index) in aiDrafts" :key="index" :class="['ai-goal-row', {selected: draft.selected}]">
        <input v-model="draft.selected" type="checkbox">
        <div class="ai-goal-copy">
          <input v-model="draft.title" type="text" aria-label="AI 阶段目标名称">
          <textarea v-model="draft.description" rows="2" aria-label="AI 阶段目标描述" placeholder="目标描述（可选）"/>
          <input v-model="draft.expected_result" type="text" aria-label="AI 预期成果" placeholder="预期成果（可选）">
          <textarea v-model="draft.criteriaText" rows="3" aria-label="AI 完成条件" placeholder="每行一条完成条件"/>
          <small v-if="draft.rationale">{{ draft.rationale }}</small>
        </div>
      </label>
    </div>
    <template #footer>
      <div class="drawer-actions">
        <LrButton variant="ghost" @click="aiOpen = false">取消</LrButton>
        <LrButton variant="primary" :loading="saving" :disabled="aiDrafts.length === 0" @click="createAiGoals">创建选中目标</LrButton>
      </div>
    </template>
  </LrDrawer>
</template>

<style scoped>
.goal-step {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.section-head,
.goal-card__head,
.goal-panel__head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.goal-card__actions {
  display: flex;
  align-items: center;
  gap: 4px;
}

.section-actions { display: flex; align-items: center; gap: 8px; }
.ai-goal-list { display: flex; flex-direction: column; gap: 10px; }
.ai-goal-row { display: flex; align-items: flex-start; gap: 9px; padding: 12px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); cursor: pointer; }
.ai-goal-row.selected { border-color: var(--lr-brand); background: var(--lr-brand-soft); }
.ai-goal-copy { display: flex; min-width: 0; flex: 1; flex-direction: column; gap: 7px; }
.ai-goal-copy input,
.ai-goal-copy textarea { width: 100%; padding: 8px 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-sm); resize: vertical; }
.ai-goal-copy small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.ai-goal-error { margin: 0; color: var(--lr-danger); font-size: var(--lr-text-sm); }

.section-head h2,
.goal-panel h3 {
  margin: 0 0 4px;
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.goal-layout {
  display: grid;
  gap: 18px;
  grid-template-columns: 220px minmax(0, 1fr);
  margin-top: 14px;
}

.stage-nav {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 10px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface-muted);
}

.stage-nav__title {
  margin: 2px 6px 6px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
  font-weight: 600;
}

.stage-nav__item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  padding: 8px 9px;
  border: 0;
  border-radius: var(--lr-radius-sm);
  background: transparent;
  color: var(--lr-ink-secondary);
  font: inherit;
  font-size: var(--lr-text-sm);
  text-align: left;
  cursor: pointer;
}

.stage-nav__item:hover {
  background: var(--lr-surface);
}

.stage-nav__item.active {
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-weight: 600;
}

.stage-nav__item em {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
  font-style: normal;
}

.goal-panel {
  min-width: 0;
}

.goal-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 12px;
}

.goal-card {
  padding: 14px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
}

.goal-card strong {
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
}

.goal-description,
.goal-line,
.goal-date,
.criteria {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.goal-description {
  margin: 6px 0;
}

.goal-line {
  margin: 4px 0;
}

.goal-line span,
.criteria__label {
  margin-right: 8px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.criteria ul {
  margin: 4px 0 0;
  padding-left: 18px;
}

.goal-date {
  margin: 6px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.later-note {
  margin: 12px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.milestone-fold {
  padding: 10px 12px;
  margin-top: 14px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface-muted);
}

.milestone-fold summary {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
  font-weight: 600;
  cursor: pointer;
}

.milestone-list {
  padding: 0;
  margin: 8px 0;
  list-style: none;
}

.milestone-list li {
  padding: 6px 0;
  border-bottom: 1px solid var(--lr-border-soft);
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.milestone-add {
  display: flex;
  gap: 6px;
  margin-top: 8px;
}

.milestone-add input {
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

.drawer-form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.drawer-textarea {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.drawer-textarea textarea,
.criterion-row input {
  width: 100%;
  padding: 9px 11px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-sm);
  resize: vertical;
}

.criteria-editor {
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.criterion-row {
  display: flex;
  gap: 8px;
}

.drawer-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

@media (max-width: 800px) {
  .goal-layout {
    grid-template-columns: 1fr;
  }

  .stage-nav {
    flex-direction: row;
    overflow-x: auto;
  }

  .stage-nav__title {
    display: none;
  }

  .stage-nav__item {
    flex: 0 0 auto;
  }
}
</style>