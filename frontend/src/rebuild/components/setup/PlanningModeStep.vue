<script setup lang="ts">
import {describeError} from "../../../api/http";
import {computed, onMounted, ref, watch} from "vue";

import {generateAiRoadmap, fetchAiStatus, type AiStatus} from "../../../api/ai";
import {
  createRoadmap,
  fetchRoadmaps,
  type RoadmapItem,
} from "../../../api/planning";
import {fetchProjectOutcomes} from "../../../api/projects";
import LrCard from "../../components/LrCard.vue";
import ProjectSetupFooter from "../../components/setup/ProjectSetupFooter.vue";

const props = defineProps<{projectId: string}>();
const emit = defineEmits<{back: []; next: []}>();

type PlanningMode = "ai" | "manual";

const mode = ref<PlanningMode | null>(null);
const aiStatus = ref<AiStatus | null>(null);
const checkingAi = ref(true);
const loading = ref(false);
const error = ref("");
const savedAt = ref<string | null>(null);

const baseLevel = ref("uncertain");
const learned = ref("");
const scope = ref("");
const constraints = ref("");

const draftKey = `learna:project-setup-draft:${props.projectId}:planning`;

function saveDraft(): void {
  try {
    localStorage.setItem(draftKey, JSON.stringify({
      mode: mode.value,
      baseLevel: baseLevel.value,
      learned: learned.value,
      scope: scope.value,
      constraints: constraints.value,
    }));
  } catch {
    // 存储不可用时不影响页面使用
  }
}

function restoreDraft(): void {
  try {
    const raw = localStorage.getItem(draftKey);
    if (!raw) return;
    const saved = JSON.parse(raw) as {
      mode?: PlanningMode | null;
      baseLevel?: string;
      learned?: string;
      scope?: string;
      constraints?: string;
    };
    if (saved.mode === "ai" || saved.mode === "manual") mode.value = saved.mode;
    if (typeof saved.baseLevel === "string") baseLevel.value = saved.baseLevel;
    if (typeof saved.learned === "string") learned.value = saved.learned;
    if (typeof saved.scope === "string") scope.value = saved.scope;
    if (typeof saved.constraints === "string") constraints.value = saved.constraints;
  } catch {
    // 忽略损坏草稿
  }
}

watch([mode, baseLevel, learned, scope, constraints], saveDraft, {deep: true});

const baseOptions = [
  {value: "zero", label: "零基础"},
  {value: "some", label: "有一定基础"},
  {value: "learned", label: "已经学过"},
  {value: "uncertain", label: "不确定"},
];

const aiReady = computed(() => aiStatus.value?.available === true);
const primaryLabel = computed(() =>
  mode.value === "ai" ? "生成阶段草案 →" : mode.value === "manual" ? "进入阶段编辑 →" : "保存并继续 →",
);

async function loadAiStatus(): Promise<void> {
  checkingAi.value = true;
  try {
    aiStatus.value = await fetchAiStatus();
  } catch {
    aiStatus.value = {available: false, model: null, reason: "AI 状态读取失败，可切换手动规划"};
  } finally {
    checkingAi.value = false;
  }
}

function chooseAi(): void {
  if (!aiReady.value) return;
  mode.value = "ai";
  error.value = "";
}

function chooseManual(): void {
  mode.value = "manual";
  error.value = "";
}

function buildGoalDescription(outcomes: {title: string; description: string | null}[]): string {
  const parts = outcomes.map((item) =>
    item.description ? `${item.title}：${item.description}` : item.title,
  );
  const level = baseOptions.find((item) => item.value === baseLevel.value)?.label ?? "不确定";
  parts.push(`当前基础：${level}`);
  if (learned.value.trim()) parts.push(`已开始学习：${learned.value.trim()}`);
  if (scope.value.trim()) parts.push(`已知考试科目或学习范围：${scope.value.trim()}`);
  if (constraints.value.trim()) parts.push(`其他特殊约束：${constraints.value.trim()}`);
  return parts.join("；").slice(0, 2000);
}

async function ensureDraftRoadmap(): Promise<RoadmapItem> {
  const roadmaps = await fetchRoadmaps(props.projectId, 1, 100);
  const draft = roadmaps.items.find((item) => item.status === "draft");
  if (draft) return draft;
  return createRoadmap(props.projectId, {
    source: "user",
    change_summary: "项目初始化手动规划",
  });
}

async function handleNext(): Promise<void> {
  if (!mode.value) {
    error.value = "请选择一种规划方式";
    return;
  }
  loading.value = true;
  error.value = "";
  try {
    if (mode.value === "ai") {
      if (!aiReady.value) {
        error.value = "AI 当前不可用，请先到「设置 → AI 服务」配置，或切换手动规划";
        return;
      }
      const outcomes = await fetchProjectOutcomes(props.projectId);
      if (outcomes.items.length === 0) {
        error.value = "AI 规划需要至少一个项目最终成果，请先返回上一步填写，或切换手动规划";
        return;
      }
      const description = buildGoalDescription(outcomes.items);
      await generateAiRoadmap({project_id: props.projectId, goal_description: description});
    } else {
      await ensureDraftRoadmap();
    }
    savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
    localStorage.removeItem(draftKey);
    emit("next");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(() => {
  restoreDraft();
  void loadAiStatus();
});
</script>

<template>
  <div class="planning-mode">
    <div class="mode-grid">
      <button
        type="button"
        :class="['mode-card', {selected: mode === 'ai', disabled: !aiReady && !checkingAi}]"
        :disabled="!aiReady || checkingAi"
        @click="chooseAi"
      >
        <span class="mode-card__badge">推荐</span>
        <strong>AI 辅助生成规划</strong>
        <p>根据最终成果、目标时间和个人基础，生成阶段规划建议。</p>
        <ul>
          <li>学习阶段</li>
          <li>阶段重点与时间建议</li>
          <li>阶段完成条件草案</li>
        </ul>
        <span v-if="checkingAi" class="lr-caption">正在检查 AI 服务…</span>
        <span v-else-if="!aiReady" class="mode-card__unavailable">
          AI 未配置：{{ aiStatus?.reason || "请到设置中配置模型服务" }}
          <RouterLink class="lr-link" to="/settings/ai">去设置 AI 服务 →</RouterLink>
        </span>
        <span v-else class="mode-card__ready">AI 已就绪</span>
      </button>

      <button
        type="button"
        :class="['mode-card', {selected: mode === 'manual'}]"
        @click="chooseManual"
      >
        <strong>手动创建规划</strong>
        <p>从空白规划开始，自行添加阶段、目标和里程碑。</p>
        <ul>
          <li>完全自主控制</li>
          <li>不依赖 AI 配置</li>
          <li>可随时补充阶段</li>
        </ul>
        <span class="mode-card__ready">始终可用</span>
      </button>
    </div>

    <LrCard v-if="mode === 'ai'" padding="lg" class="extra-card">
      <h2>补充信息（可选）</h2>
      <p class="lr-caption">这些信息只用于本次 AI 规划，不会重复询问成果步骤里的年份、院校和专业。</p>
      <label class="field-block">
        <span class="lr-field__label">当前基础</span>
        <select v-model="baseLevel" class="setup-select">
          <option v-for="option in baseOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
        </select>
      </label>
      <label class="field-block">
        <span class="lr-field__label">已开始学习的内容</span>
        <textarea v-model="learned" rows="2" placeholder="例如：已学完高数基础第一章"/>
      </label>
      <label class="field-block">
        <span class="lr-field__label">已知考试科目或学习范围</span>
        <textarea v-model="scope" rows="2" placeholder="例如：数学一、英语一、政治、专业课 408"/>
      </label>
      <label class="field-block">
        <span class="lr-field__label">其他特殊约束</span>
        <textarea v-model="constraints" rows="2" placeholder="例如：工作日每天只有 2 小时"/>
      </label>
    </LrCard>

    <LrCard v-if="mode === 'manual'" padding="lg" class="extra-card">
      <h2>手动规划</h2>
      <p class="lr-caption">下一步会创建一个空白草稿路线，你可以添加阶段并调整顺序，确认后阶段规划才生效。</p>
    </LrCard>

    <ProjectSetupFooter
      :primary-label="primaryLabel"
      :can-skip="false"
      :saving="loading"
      :saved-at="savedAt"
      :error="error"
      @back="emit('back')"
      @next="handleNext"
    />
  </div>
</template>

<style scoped>
.planning-mode {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.mode-grid {
  display: grid;
  gap: 16px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.mode-card {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 20px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition: border-color var(--lr-transition), box-shadow var(--lr-transition);
}

.mode-card:hover:not(:disabled),
.mode-card.selected {
  border-color: var(--lr-brand);
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.mode-card:disabled {
  cursor: not-allowed;
  opacity: 0.62;
}

.mode-card strong {
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-lg);
  font-weight: 700;
}

.mode-card p,
.mode-card li,
.mode-card__unavailable,
.mode-card__ready {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.mode-card ul {
  padding-left: 18px;
  margin: 0;
}

.mode-card__badge {
  align-self: flex-start;
  padding: 2px 9px;
  border-radius: var(--lr-radius-pill);
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  font-weight: 700;
}

.mode-card__ready {
  color: var(--lr-brand-strong);
}

.mode-card__unavailable {
  color: var(--lr-warning);
}

.extra-card h2 {
  margin: 0 0 4px;
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.field-block {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin-top: 12px;
}

.field-block textarea,
.setup-select {
  width: 100%;
  padding: 9px 11px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-sm);
}

.field-block textarea {
  resize: vertical;
}

@media (max-width: 760px) {
  .mode-grid {
    grid-template-columns: 1fr;
  }
}
</style>