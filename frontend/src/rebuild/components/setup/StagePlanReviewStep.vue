<script setup lang="ts">
import {describeError} from "../../../api/http";
import {computed, onMounted, ref} from "vue";

import {
  applyStageAction,
  confirmRoadmap,
  createStage,
  deleteRoadmap,
  deleteStage,
  fetchGoals,
  fetchMilestones,
  fetchRoadmaps,
  fetchStages,
  fetchTasks,
  updateStage,
  type RoadmapItem,
  type StageItem,
  type StageStatus,
} from "../../../api/planning";
import {fetchAiStatus, generateAiRoadmap} from "../../../api/ai";
import {fetchProjectOutcomes} from "../../../api/projects";
import LrButton from "../../components/LrButton.vue";
import LrCard from "../../components/LrCard.vue";
import LrDialog from "../../components/LrDialog.vue";
import LrDrawer from "../../components/LrDrawer.vue";
import LrEmptyState from "../../components/LrEmptyState.vue";
import LrInput from "../../components/LrInput.vue";
import ProjectSetupFooter from "../../components/setup/ProjectSetupFooter.vue";

const props = defineProps<{projectId: string}>();
const emit = defineEmits<{back: []; next: []}>();

interface StageDraft {
  id: string;
  name: string;
  description: string;
  sequence_no: number;
  status: StageStatus;
  planned_start_at: string;
  planned_end_at: string;
  planned_duration_minutes: string;
  completion_rule: string;
}

const roadmap = ref<RoadmapItem | null>(null);
const stages = ref<StageDraft[]>([]);
const selectedStageId = ref("");
const loading = ref(true);
const saving = ref(false);
const error = ref("");
const savedAt = ref<string | null>(null);
const deleteTarget = ref<StageDraft | null>(null);
const deleteImpact = ref("");
const deleteImpactLoading = ref(false);
const editorOpen = ref(false);
const editingStage = ref<StageDraft | null>(null);
const dragIndex = ref<number | null>(null);
const regenerateOpen = ref(false);
const regenerateLoading = ref(false);
const regenerateError = ref("");
const regeneratedRoadmap = ref<RoadmapItem | null>(null);
const regeneratedStages = ref<StageDraft[]>([]);
const diffAdded = ref<string[]>([]);
const diffRemoved = ref<string[]>([]);
const stageForm = ref({
  name: "",
  description: "",
  planned_start_at: "",
  planned_end_at: "",
  planned_duration_minutes: "",
  completion_rule: "",
});

const readonly = computed(() => roadmap.value?.status !== "draft");
const primaryLabel = computed(() =>
  readonly.value ? "继续下一步 →" : "确认阶段规划 →",
);
const sourceLabel = computed(() =>
  roadmap.value?.source === "ai" ? "AI 生成草案" : "手动规划",
);

function toDraft(stage: StageItem): StageDraft {
  const rule = stage.completion_rule as {draft?: unknown} | null;
  return {
    id: stage.id,
    name: stage.name,
    description: stage.description ?? "",
    sequence_no: stage.sequence_no,
    status: stage.status,
    planned_start_at: stage.planned_start_at?.slice(0, 10) ?? "",
    planned_end_at: stage.planned_end_at?.slice(0, 10) ?? "",
    planned_duration_minutes:
      stage.planned_duration_minutes == null ? "" : String(stage.planned_duration_minutes),
    completion_rule: typeof rule?.draft === "string" ? rule.draft : "",
  };
}

async function loadStages(): Promise<void> {
  if (!roadmap.value) return;
  const data = await fetchStages(props.projectId, roadmap.value.id);
  stages.value = data.items.map(toDraft).sort((a, b) => a.sequence_no - b.sequence_no);
  const active = stages.value.find((stage) => stage.status === "active");
  selectedStageId.value = active?.id ?? stages.value[0]?.id ?? "";
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchRoadmaps(props.projectId, 1, 100);
    roadmap.value =
      data.items.find((item) => item.status === "draft") ??
      data.items.find((item) => item.status === "active") ??
      null;
    if (!roadmap.value) {
      error.value = "还没有阶段规划，请先返回上一步选择规划方式";
      return;
    }
    await loadStages();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function saveAllStages(): Promise<void> {
  if (!roadmap.value || readonly.value) return;
  const empty = stages.value.findIndex((stage) => !stage.name.trim());
  if (empty >= 0) {
    throw new Error(`请填写第 ${empty + 1} 个阶段的名称`);
  }
  for (const stage of stages.value) {
    const duration = stage.planned_duration_minutes.trim()
      ? Number(stage.planned_duration_minutes)
      : null;
    await updateStage(props.projectId, roadmap.value.id, stage.id, {
      name: stage.name.trim(),
      description: stage.description.trim() || null,
      planned_start_at: stage.planned_start_at
        ? `${stage.planned_start_at}T00:00:00+08:00`
        : null,
      planned_end_at: stage.planned_end_at
        ? `${stage.planned_end_at}T23:59:59+08:00`
        : null,
      planned_duration_minutes: duration,
      completion_rule: stage.completion_rule.trim()
        ? {draft: stage.completion_rule.trim()}
        : null,
    });
  }
  savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
}

async function addStage(): Promise<void> {
  if (!roadmap.value || readonly.value) return;
  saving.value = true;
  error.value = "";
  try {
    await saveAllStages();
    const nextSequence = stages.value.reduce((max, item) => Math.max(max, item.sequence_no), 0) + 1;
    await createStage(props.projectId, roadmap.value.id, {
      name: "新阶段",
      sequence_no: nextSequence,
    });
    await loadStages();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function moveStage(index: number, delta: number): Promise<void> {
  if (!roadmap.value || readonly.value) return;
  const targetIndex = index + delta;
  const current = stages.value[index];
  const target = stages.value[targetIndex];
  if (!current || !target) return;
  try {
    await saveAllStages();
    await updateStage(props.projectId, roadmap.value.id, current.id, {sequence_no: target.sequence_no});
    await updateStage(props.projectId, roadmap.value.id, target.id, {sequence_no: current.sequence_no});
    await loadStages();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function dropStage(targetIndex: number): Promise<void> {
  const from = dragIndex.value;
  dragIndex.value = null;
  if (from === null || from === targetIndex || !roadmap.value || readonly.value) return;
  const ordered = [...stages.value];
  const [moved] = ordered.splice(from, 1);
  if (!moved) return;
  ordered.splice(targetIndex, 0, moved);
  try {
    await saveAllStages();
    for (let index = 0; index < ordered.length; index += 1) {
      if (ordered[index]!.sequence_no !== index + 1) {
        await updateStage(props.projectId, roadmap.value.id, ordered[index]!.id, {sequence_no: index + 1});
      }
    }
    await loadStages();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function confirmDelete(): Promise<void> {
  if (!deleteTarget.value || !roadmap.value) return;
  try {
    await deleteStage(props.projectId, roadmap.value.id, deleteTarget.value.id);
    deleteTarget.value = null;
    deleteImpact.value = "";
    await loadStages();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

function openStageEditor(stage: StageDraft): void {
  editingStage.value = stage;
  stageForm.value = {
    name: stage.name,
    description: stage.description,
    planned_start_at: stage.planned_start_at,
    planned_end_at: stage.planned_end_at,
    planned_duration_minutes: stage.planned_duration_minutes,
    completion_rule: stage.completion_rule,
  };
  editorOpen.value = true;
}

async function saveStageEditor(): Promise<void> {
  if (!roadmap.value || !editingStage.value) return;
  if (!stageForm.value.name.trim()) {
    error.value = "阶段名称不能为空";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    await updateStage(props.projectId, roadmap.value.id, editingStage.value.id, {
      name: stageForm.value.name.trim(),
      description: stageForm.value.description.trim() || null,
      planned_start_at: stageForm.value.planned_start_at
        ? `${stageForm.value.planned_start_at}T00:00:00+08:00`
        : null,
      planned_end_at: stageForm.value.planned_end_at
        ? `${stageForm.value.planned_end_at}T23:59:59+08:00`
        : null,
      planned_duration_minutes: stageForm.value.planned_duration_minutes
        ? Number(stageForm.value.planned_duration_minutes)
        : null,
      completion_rule: stageForm.value.completion_rule.trim()
        ? {draft: stageForm.value.completion_rule.trim()}
        : null,
    });
    editorOpen.value = false;
    savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
    await loadStages();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function openRegenerate(): Promise<void> {
  regenerateOpen.value = true;
  regenerateLoading.value = true;
  regenerateError.value = "";
  regeneratedRoadmap.value = null;
  regeneratedStages.value = [];
  diffAdded.value = [];
  diffRemoved.value = [];
  try {
    const status = await fetchAiStatus();
    if (!status.available) {
      regenerateError.value = status.reason || "AI 当前不可用，请到设置中配置模型服务";
      return;
    }
    const outcomes = await fetchProjectOutcomes(props.projectId);
    if (outcomes.items.length === 0) {
      regenerateError.value = "尚未定义项目最终成果，无法重新生成阶段草案";
      return;
    }
    const description = outcomes.items
      .map((item) => item.description ? `${item.title}：${item.description}` : item.title)
      .join("；")
      .slice(0, 2000);
    const generated = await generateAiRoadmap({
      project_id: props.projectId,
      goal_description: description,
    });
    const currentNames = stages.value.map((stage) => stage.name.trim());
    const nextNames = generated.stages.map((stage) => stage.name.trim());
    diffAdded.value = nextNames.filter((name) => !currentNames.includes(name));
    diffRemoved.value = currentNames.filter((name) => !nextNames.includes(name));
    regeneratedRoadmap.value = generated.roadmap;
    regeneratedStages.value = generated.stages.map(toDraft);
  } catch (cause: unknown) {
    regenerateError.value = describeError(cause);
  } finally {
    regenerateLoading.value = false;
  }
}

async function cancelRegenerate(): Promise<void> {
  regenerateOpen.value = false;
  regenerateError.value = "";
  const created = regeneratedRoadmap.value;
  regeneratedRoadmap.value = null;
  regeneratedStages.value = [];
  if (created) {
    try {
      await deleteRoadmap(props.projectId, created.id);
    } catch {
      // 清理失败不阻塞用户
    }
  }
}

function adoptRegenerate(): void {
  if (!regeneratedRoadmap.value || regeneratedStages.value.length === 0) return;
  roadmap.value = regeneratedRoadmap.value;
  stages.value = regeneratedStages.value;
  selectedStageId.value = stages.value[0]?.id ?? "";
  regeneratedRoadmap.value = null;
  regeneratedStages.value = [];
  regenerateOpen.value = false;
}

async function prepareDelete(stage: StageDraft): Promise<void> {
  deleteTarget.value = stage;
  deleteImpact.value = "";
  deleteImpactLoading.value = true;
  try {
    const [goalData, milestoneData, taskData] = await Promise.all([
      fetchGoals(props.projectId, 1, 100),
      fetchMilestones(props.projectId, {page: 1, page_size: 200}),
      fetchTasks(props.projectId, {page: 1, page_size: 200}),
    ]);
    const goalsCount = goalData.items.filter((goal) => goal.stage_id === stage.id).length;
    const milestonesCount = milestoneData.items.filter((item) => item.stage_id === stage.id).length;
    const tasksCount = taskData.items.filter((task) => task.stage_id === stage.id).length;
    deleteImpact.value =
      `该阶段下：${goalsCount} 个目标、${milestonesCount} 个里程碑、${tasksCount} 个任务。` +
      "删除后目标将解除阶段，里程碑随阶段删除，任务保留但解除阶段。";
  } catch {
    deleteImpact.value = "无法读取影响范围，请稍后重试。";
  } finally {
    deleteImpactLoading.value = false;
  }
}

async function handleNext(): Promise<void> {
  if (!roadmap.value) {
    error.value = "还没有阶段规划";
    return;
  }
  if (readonly.value) {
    emit("next");
    return;
  }
  if (stages.value.length === 0) {
    error.value = "至少创建一个阶段，或返回上一步切换规划方式";
    return;
  }
  const empty = stages.value.findIndex((stage) => !stage.name.trim());
  if (empty >= 0) {
    error.value = `请填写第 ${empty + 1} 个阶段的名称`;
    return;
  }
  if (!selectedStageId.value) {
    error.value = "请选择当前进行的阶段";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    await saveAllStages();
    await confirmRoadmap(props.projectId, roadmap.value.id);
    const selected = stages.value.find((stage) => stage.id === selectedStageId.value);
    if (selected?.status === "pending") {
      await applyStageAction(props.projectId, roadmap.value.id, selected.id, "start");
    }
    savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
    emit("next");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="stage-review">
    <LrCard padding="lg">
      <div class="section-head">
        <div>
          <span class="plan-badge">{{ sourceLabel }}</span>
          <h2>学习阶段规划</h2>
          <p class="lr-caption">检查阶段名称、顺序和时间；确认后阶段规划才正式生效。</p>
        </div>
        <div class="section-actions">
          <LrButton v-if="!readonly && roadmap?.source === 'ai'" size="sm" variant="ghost" :loading="regenerateLoading" @click="openRegenerate">重新生成</LrButton>
          <LrButton v-if="!readonly" size="sm" variant="secondary" :loading="saving" @click="addStage">+ 添加阶段</LrButton>
        </div>
      </div>

      <details class="plan-basis">
        <summary>规划依据</summary>
        <p>目标年份、已提供的院校专业信息、用户基础及可用时间。未提供的信息不会被当作已知事实。</p>
      </details>

      <p v-if="loading" class="lr-caption">正在读取阶段规划…</p>
      <LrEmptyState
        v-else-if="stages.length === 0"
        title="还没有阶段"
        description="至少创建一个阶段，才能继续安排当前阶段目标。"
      >
        <template #actions>
          <LrButton v-if="!readonly" variant="primary" @click="addStage">添加阶段</LrButton>
        </template>
      </LrEmptyState>

      <div v-else class="stage-list">
        <div
          v-for="(stage, index) in stages"
          :key="stage.id"
          :class="['stage-card', {current: selectedStageId === stage.id}]"
          :draggable="!readonly"
          @dragstart="dragIndex = index"
          @dragover.prevent
          @drop="dropStage(index)"
        >
          <div class="stage-card__index">{{ String(index + 1).padStart(2, "0") }}</div>
          <div class="stage-card__body">
            <div class="stage-card__fields">
              <LrInput
                :id="`stage-name-${stage.id}`"
                v-model="stage.name"
                label="阶段名称"
                :disabled="readonly"
              />
              <LrInput
                :id="`stage-description-${stage.id}`"
                v-model="stage.description"
                label="阶段描述"
                :disabled="readonly"
              />
            </div>
            <details class="stage-extra">
              <summary>时间与完成条件（可选）</summary>
              <div class="stage-extra__grid">
                <LrInput
                  :id="`stage-start-${stage.id}`"
                  v-model="stage.planned_start_at"
                  label="计划开始日期"
                  type="date"
                  :disabled="readonly"
                />
                <LrInput
                  :id="`stage-end-${stage.id}`"
                  v-model="stage.planned_end_at"
                  label="计划结束日期"
                  type="date"
                  :disabled="readonly"
                />
                <LrInput
                  :id="`stage-duration-${stage.id}`"
                  v-model="stage.planned_duration_minutes"
                  label="预计时长（分钟）"
                  type="number"
                  :disabled="readonly"
                />
              </div>
              <label class="stage-rule">
                <span class="lr-field__label">阶段完成条件草案</span>
                <textarea v-model="stage.completion_rule" rows="2" placeholder="仅作为草案展示，不参与自动判定" :disabled="readonly"/>
              </label>
            </details>
            <div class="stage-card__meta">
              <label class="stage-current">
                <input v-model="selectedStageId" type="radio" :value="stage.id" :disabled="readonly">
                设为当前阶段
              </label>
              <span v-if="stage.status === 'active'" class="stage-status">进行中</span>
              <span v-else-if="stage.status === 'completed'" class="stage-status">已完成</span>
              <span v-else class="stage-status stage-status--pending">待开始</span>
            </div>
          </div>
          <div v-if="!readonly" class="stage-card__actions">
            <LrButton size="sm" variant="ghost" @click="openStageEditor(stage)">编辑</LrButton>
            <LrButton size="sm" variant="ghost" :disabled="index === 0" @click="moveStage(index, -1)">上移</LrButton>
            <LrButton size="sm" variant="ghost" :disabled="index === stages.length - 1" @click="moveStage(index, 1)">下移</LrButton>
            <LrButton size="sm" variant="ghost" @click="prepareDelete(stage)">删除</LrButton>
          </div>
        </div>
      </div>
    </LrCard>

    <ProjectSetupFooter
      :primary-label="primaryLabel"
      :can-skip="false"
      :saving="saving"
      :saved-at="savedAt"
      :error="error"
      @back="emit('back')"
      @next="handleNext"
    />
  </div>

  <LrDialog
    :open="deleteTarget !== null"
    title="删除这个阶段？"
    :description="deleteImpactLoading ? '正在统计影响范围…' : (deleteImpact || '删除后无法恢复。')"
    confirm-label="删除"
    danger
    @close="deleteTarget = null"
    @confirm="confirmDelete"
  />

  <LrDialog
    :open="regenerateOpen"
    title="重新生成阶段草案"
    description="AI 会生成一份新草案；采用后才会替换当前未确认阶段。"
    confirm-label="采用新草案"
    @close="cancelRegenerate"
    @confirm="adoptRegenerate"
  >
    <div class="regenerate-panel">
      <p v-if="regenerateLoading" class="lr-caption">正在生成新草案，请稍候…</p>
      <p v-else-if="regenerateError" class="regenerate-error" role="alert">{{ regenerateError }}</p>
      <template v-else-if="regeneratedRoadmap">
        <p>新草案包含 {{ regeneratedStages.length }} 个阶段。</p>
        <p v-if="diffAdded.length > 0"><strong>新增：</strong>{{ diffAdded.join("、") }}</p>
        <p v-if="diffRemoved.length > 0"><strong>删除：</strong>{{ diffRemoved.join("、") }}</p>
        <p v-if="diffAdded.length === 0 && diffRemoved.length === 0">阶段名称没有变化，将采用新草案的结构与描述。</p>
      </template>
    </div>
  </LrDialog>

  <LrDrawer
    :open="editorOpen"
    title="编辑阶段"
    description="阶段日期可以留空；后续可以调整、跳过或重新打开。"
    @close="editorOpen = false"
  >
    <div class="stage-editor">
      <LrInput id="stage-edit-name" v-model="stageForm.name" label="阶段名称" required/>
      <label class="stage-edit-textarea">
        <span class="lr-field__label">阶段描述</span>
        <textarea v-model="stageForm.description" rows="3"/>
      </label>
      <div class="stage-extra__grid">
        <LrInput id="stage-edit-start" v-model="stageForm.planned_start_at" label="开始日期" type="date"/>
        <LrInput id="stage-edit-end" v-model="stageForm.planned_end_at" label="结束日期" type="date"/>
        <LrInput id="stage-edit-duration" v-model="stageForm.planned_duration_minutes" label="预计时长（分钟）" type="number"/>
      </div>
      <label class="stage-edit-textarea">
        <span class="lr-field__label">阶段完成说明</span>
        <textarea v-model="stageForm.completion_rule" rows="3" placeholder="满足哪些条件，才认为本阶段完成？"/>
      </label>
    </div>
    <template #footer>
      <div class="stage-editor-actions">
        <LrButton variant="ghost" @click="editorOpen = false">取消</LrButton>
        <LrButton variant="primary" :loading="saving" @click="saveStageEditor">保存阶段</LrButton>
      </div>
    </template>
  </LrDrawer>
</template>

<style scoped>
.stage-review {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.section-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.section-head h2 {
  margin: 8px 0 4px;
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-xl);
  font-weight: 800;
}

.section-actions { display: flex; align-items: center; gap: 8px; }
.regenerate-panel { display: flex; flex-direction: column; gap: 8px; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.regenerate-error { margin: 0; color: var(--lr-danger); }

.plan-badge {
  display: inline-flex;
  padding: 2px 9px;
  border-radius: var(--lr-radius-pill);
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  font-weight: 700;
}

.plan-basis {
  padding: 10px 12px;
  margin-top: 14px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface-muted);
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
}

.plan-basis summary {
  cursor: pointer;
  font-weight: 600;
}

.plan-basis p {
  margin: 8px 0 0;
}

.stage-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 14px;
}

.stage-card {
  display: flex;
  align-items: flex-start;
  gap: 14px;
  padding: 14px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
}

.stage-card.current {
  border-color: var(--lr-brand);
  background: var(--lr-brand-soft);
}

.stage-card__index {
  color: var(--lr-brand-strong);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-xl);
  font-weight: 800;
  line-height: 1;
}

.stage-card__body {
  min-width: 0;
  flex: 1;
}

.stage-card__fields {
  display: grid;
  gap: 10px;
  grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
}

.stage-card__meta,
.stage-card__actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-top: 8px;
}

.stage-extra {
  margin-top: 10px;
  padding: 8px 10px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface-muted);
}

.stage-extra summary {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
  cursor: pointer;
}

.stage-extra__grid {
  display: grid;
  gap: 8px;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  margin-top: 8px;
}

.stage-rule {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin-top: 8px;
}

.stage-rule textarea {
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

.stage-editor {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.stage-edit-textarea {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.stage-edit-textarea textarea {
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

.stage-editor-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

.stage-current {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
}

.stage-status {
  padding: 2px 8px;
  border-radius: var(--lr-radius-pill);
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
}

.stage-status--pending {
  background: var(--lr-surface-muted);
  color: var(--lr-ink-tertiary);
}

.stage-card__actions {
  flex-direction: column;
  margin-top: 0;
}

@media (max-width: 820px) {
  .stage-card__fields {
    grid-template-columns: 1fr;
  }

  .stage-card__actions {
    flex-direction: row;
  }

  .stage-card {
    flex-wrap: wrap;
  }
}
</style>