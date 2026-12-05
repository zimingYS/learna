<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRoute} from "vue-router";
import {describeError} from "../../api/http";
import {
  applyProjectAction,
  fetchProject,
  updateProject,
  type DeadlineType,
  type ProjectAction,
  type ProjectItem,
  type ProjectStatus,
  type ProjectType,
} from "../../api/projects";
import {fetchPrioritySuggestion, type PrioritySuggestionData} from "../../api/ai";
import {fetchPolicies, upsertPolicy, type ReviewPolicy} from "../../api/review";
import {businessDateOf} from "../../lib/business-date";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import {showLrToast} from "../components/lrToast";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const loading = ref(true);
const saving = ref(false);
const error = ref("");

const name = ref("");
const description = ref("");
const outcomeTitle = ref("");
const outcomeDescription = ref("");
const outcomeTargetDate = ref("");
const weeklyMinMinutes = ref("0");
const theoryEnabled = ref(true);
const practiceEnabled = ref(true);
const projectType = ref<ProjectType>("study");
const importance = ref("3");
const importanceOverrideUntil = ref("");
const prioritySuggestion = ref<PrioritySuggestionData | null>(null);
const prioritySuggestionLoading = ref(false);
const prioritySuggestionError = ref("");
const deadlineType = ref<DeadlineType>("none");
const deadlineDate = ref("");

const outcomeSaving = ref(false);
const planSaving = ref(false);

const reviewPolicy = ref<ReviewPolicy | null>(null);
const reviewEnabled = ref(true);
const reviewSaving = ref(false);

const projectTypeOptions = [
  {value: "study", label: "学习"},
  {value: "skill_development", label: "技能提升"},
  {value: "challenge", label: "挑战"},
  {value: "deliverable", label: "成果交付"},
];
const importanceOptions = [1, 2, 3, 4, 5].map((level) => ({
  value: String(level),
  label: `${level} 级`,
}));
const confidenceLabels = {high: "高置信", medium: "中置信", low: "低置信"};

async function loadPrioritySuggestion(): Promise<void> {
  if (prioritySuggestionLoading.value) return;
  prioritySuggestionLoading.value = true;
  prioritySuggestionError.value = "";
  try {
    prioritySuggestion.value = await fetchPrioritySuggestion(projectId.value);
  } catch (cause: unknown) {
    prioritySuggestionError.value = describeError(cause);
  } finally {
    prioritySuggestionLoading.value = false;
  }
}

function applyPrioritySuggestion(): void {
  if (!prioritySuggestion.value) return;
  importance.value = String(prioritySuggestion.value.suggested_level);
  showLrToast("已填入建议等级，保存基本信息后生效");
}
const deadlineTypeOptions = [
  {value: "none", label: "无截止日期"},
  {value: "soft", label: "软截止（可调整）"},
  {value: "fixed", label: "固定截止（不可延期）"},
];

const statusLabels: Record<ProjectStatus, string> = {
  draft: "草稿",
  active: "进行中",
  paused: "已暂停",
  completed: "已完成",
  archived: "已归档",
};

const statusTone = computed(() => {
  switch (project.value?.status) {
    case "active":
      return "success" as const;
    case "paused":
      return "warning" as const;
    case "completed":
      return "info" as const;
    default:
      return "neutral" as const;
  }
});

interface LifecycleAction {
  action: ProjectAction;
  label: string;
  variant: "primary" | "secondary" | "danger";
}

const lifecycleActions = computed<LifecycleAction[]>(() => {
  const status = project.value?.status;
  if (!status) return [];
  const actions: LifecycleAction[] = [];
  if (status === "draft") actions.push({action: "activate", label: "启用项目", variant: "primary"});
  if (status === "active") actions.push({action: "pause", label: "暂停项目", variant: "secondary"});
  if (status === "paused") actions.push({action: "resume", label: "恢复项目", variant: "primary"});
  if (status === "completed" || status === "archived") {
    actions.push({action: "reopen", label: "重新开启", variant: "secondary"});
  }
  if (status !== "completed" && status !== "archived") {
    actions.push({action: "complete", label: "标记完成", variant: "secondary"});
  }
  if (status !== "archived") {
    actions.push({action: "archive", label: "归档项目", variant: "danger"});
  }
  return actions;
});

function fillForm(item: ProjectItem): void {
  name.value = item.name;
  description.value = item.description ?? "";
  outcomeTitle.value = item.outcome_title ?? "";
  outcomeDescription.value = item.outcome_description ?? "";
  outcomeTargetDate.value = item.outcome_target_at ? businessDateOf(item.outcome_target_at) : "";
  weeklyMinMinutes.value = String(item.weekly_min_minutes);
  theoryEnabled.value = item.theory_enabled;
  practiceEnabled.value = item.practice_enabled;
  projectType.value = item.project_type;
  importance.value = String(item.importance_level);
  importanceOverrideUntil.value = item.importance_override_until ? businessDateOf(item.importance_override_until) : "";
  deadlineType.value = item.deadline_type;
  deadlineDate.value = item.deadline_at ? businessDateOf(item.deadline_at) : "";
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, policies] = await Promise.all([
      fetchProject(projectId.value),
      fetchPolicies().catch(() => [] as ReviewPolicy[]),
    ]);
    project.value = projectData;
    fillForm(projectData);
    reviewPolicy.value =
      policies.find(
        (policy) => policy.scope_type === "project" && policy.project_id === projectId.value,
      ) ?? null;
    reviewEnabled.value = reviewPolicy.value?.enabled ?? true;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function saveBasic(): Promise<void> {
  if (saving.value) return;
  if (!name.value.trim()) {
    error.value = "项目名称不能为空";
    return;
  }
  if (deadlineType.value !== "none" && !deadlineDate.value) {
    error.value = "请选择截止日期，或将截止类型改为无截止日期";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    const updated = await updateProject(projectId.value, {
      name: name.value.trim(),
      description: description.value.trim() || null,
      project_type: projectType.value,
      importance_level: Number(importance.value),
      importance_override_until: importanceOverrideUntil.value
        ? `${importanceOverrideUntil.value}T23:59:00+08:00`
        : null,
      deadline_type: deadlineType.value,
      deadline_at:
        deadlineType.value === "none"
          ? null
          : `${deadlineDate.value}T23:59:00+08:00`,
    });
    project.value = updated;
    fillForm(updated);
    showLrToast("项目信息已保存");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function saveOutcome(): Promise<void> {
  if (outcomeSaving.value) return;
  if (outcomeTitle.value.trim().length > 300) {
    error.value = "项目最终成果标题不能超过 300 个字符";
    return;
  }
  outcomeSaving.value = true;
  error.value = "";
  try {
    const updated = await updateProject(projectId.value, {
      outcome_title: outcomeTitle.value.trim() || null,
      outcome_description: outcomeDescription.value.trim() || null,
      outcome_target_at: outcomeTargetDate.value ? `${outcomeTargetDate.value}T23:59:00+08:00` : null,
    });
    project.value = updated;
    fillForm(updated);
    showLrToast("项目最终成果已保存");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    outcomeSaving.value = false;
  }
}

async function savePlan(): Promise<void> {
  if (planSaving.value) return;
  const minutes = Number(weeklyMinMinutes.value);
  if (!Number.isInteger(minutes) || minutes < 0 || minutes > 10080) {
    error.value = "每周最低学习投入需为 0–10080 之间的整数分钟";
    return;
  }
  planSaving.value = true;
  error.value = "";
  try {
    const updated = await updateProject(projectId.value, {
      weekly_min_minutes: minutes,
      theory_enabled: theoryEnabled.value,
      practice_enabled: practiceEnabled.value,
    });
    project.value = updated;
    fillForm(updated);
    showLrToast("投入与模块设置已保存");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    planSaving.value = false;
  }
}

async function runAction(action: ProjectAction): Promise<void> {
  if (!project.value) return;
  try {
    const updated = await applyProjectAction(project.value.id, action);
    project.value = updated;
    fillForm(updated);
    showLrToast("项目状态已更新");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function saveReviewPolicy(): Promise<void> {
  if (reviewSaving.value) return;
  reviewSaving.value = true;
  error.value = "";
  try {
    const saved = await upsertPolicy({
      scope_type: "project",
      project_id: projectId.value,
      enabled: reviewEnabled.value,
      algorithm_type: reviewPolicy.value?.algorithm_type,
      policy_config: reviewPolicy.value?.policy_config,
    });
    reviewPolicy.value = saved;
    reviewEnabled.value = saved.enabled;
    showLrToast("复习设置已保存");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    reviewSaving.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <LrErrorState v-if="error && !project" :message="error" @retry="load"/>
    <p v-if="loading" class="lr-caption">正在读取项目设置…</p>
    <template v-else-if="project">
      <RebuildProjectHeader :project="project" section="项目设置" description="管理项目资料、优先级、复习策略与生命周期；与全局账号设置严格分开。" hide-settings-link>
        <template #actions>
          <RouterLink class="lr-link" :to="`/projects/${project.id}`">返回项目 →</RouterLink>
        </template>
      </RebuildProjectHeader>

      <p v-if="error" class="settings-error" role="alert">{{ error }}</p>

      <div class="settings-layout">
        <nav class="settings-nav" aria-label="项目设置分区">
          <a href="#basic">基本信息</a>
          <a href="#outcome">最终成果</a>
          <a href="#plan">投入与模块</a>
          <a href="#review">复习设置</a>
          <a href="#lifecycle">项目状态</a>
        </nav>
        <div class="settings-content">

      <LrCard padding="lg" id="basic">
        <div class="settings-head">
          <div>
            <h2>基本信息</h2>
            <p class="lr-caption">名称与描述会显示在项目列表和工作台。</p>
          </div>
          <LrBadge :tone="statusTone">{{ statusLabels[project.status] }}</LrBadge>
        </div>
        <div class="settings-grid">
          <LrInput id="project-name" v-model="name" label="项目名称" required placeholder="例如：Rust 异步编程"/>
          <LrSelect id="project-type" v-model="projectType" label="项目类型" :options="projectTypeOptions"/>
          <LrSelect id="project-importance" v-model="importance" label="重要程度" :options="importanceOptions"/>
          <LrInput
            id="project-importance-override"
            v-model="importanceOverrideUntil"
            label="手动优先级有效期（可选）"
            type="date"
            hint="到期后恢复使用常规重要程度"
          />
          <LrSelect id="project-deadline-type" v-model="deadlineType" label="截止类型" :options="deadlineTypeOptions"/>
          <LrInput
            v-if="deadlineType !== 'none'"
            id="project-deadline"
            v-model="deadlineDate"
            label="截止日期"
            type="date"
          />
        </div>
        <div class="priority-suggestion">
          <div class="priority-suggestion__head">
            <LrButton size="sm" variant="secondary" :loading="prioritySuggestionLoading" @click="loadPrioritySuggestion">获取 AI 优先级建议</LrButton>
            <span v-if="prioritySuggestion" class="lr-caption">建议 I{{ prioritySuggestion.suggested_level }} · {{ confidenceLabels[prioritySuggestion.confidence] }}</span>
          </div>
          <p v-if="prioritySuggestionError" class="priority-suggestion__error" role="alert">{{ prioritySuggestionError }}</p>
          <template v-if="prioritySuggestion">
            <p class="priority-suggestion__reason">{{ prioritySuggestion.rationale }}</p>
            <LrButton size="sm" variant="ghost" @click="applyPrioritySuggestion">应用建议</LrButton>
          </template>
        </div>
        <label class="settings-textarea">
          <span class="lr-caption">项目描述</span>
          <textarea v-model="description" rows="3" placeholder="这个项目想达成什么？"/>
        </label>
        <div class="settings-actions">
          <LrButton variant="primary" :loading="saving" @click="saveBasic">保存基本信息</LrButton>
        </div>
      </LrCard>

      <LrCard padding="lg" id="outcome">
        <div class="settings-head">
          <div>
            <h2>项目最终成果</h2>
            <p class="lr-caption">项目的长期方向，横跨所有阶段；阶段目标应服务于它。</p>
          </div>
          <LrBadge :tone="outcomeTitle ? 'success' : 'neutral'">{{ outcomeTitle ? "已定义" : "待定义" }}</LrBadge>
        </div>
        <div class="settings-grid">
          <LrInput
            id="project-outcome-title"
            v-model="outcomeTitle"
            label="最终成果"
            placeholder="例如：能独立完成一个 Rust 异步服务并部署"
          />
          <LrInput
            id="project-outcome-target"
            v-model="outcomeTargetDate"
            label="期望达成日期（可选）"
            type="date"
          />
        </div>
        <label class="settings-textarea">
          <span class="lr-caption">成果说明</span>
          <textarea v-model="outcomeDescription" rows="3" placeholder="描述达成时的具体表现或验收标准"/>
        </label>
        <div class="settings-actions">
          <LrButton variant="primary" :loading="outcomeSaving" @click="saveOutcome">保存最终成果</LrButton>
          <RouterLink class="lr-link" :to="`/projects/${projectId}/initialize?step=outcome`">管理全部最终成果 →</RouterLink>
        </div>
      </LrCard>

      <LrCard padding="lg" id="plan">
        <div class="settings-head">
          <div>
            <h2>投入与模块</h2>
            <p class="lr-caption">每周最低投入用于生成学习计划；理论与实践的开关决定项目提供哪些学习方式。</p>
          </div>
        </div>
        <div class="settings-grid">
          <LrInput
            id="project-weekly-min"
            v-model="weeklyMinMinutes"
            label="每周最低学习投入（分钟）"
            type="number"
            hint="0 表示不设最低投入，上限 10080 分钟"
          />
        </div>
        <div class="settings-switches">
          <label class="settings-switch">
            <input v-model="theoryEnabled" type="checkbox"/>
            <span>启用理论学习</span>
          </label>
          <label class="settings-switch">
            <input v-model="practiceEnabled" type="checkbox"/>
            <span>启用实践练习</span>
          </label>
        </div>
        <div class="settings-actions">
          <LrButton variant="primary" :loading="planSaving" @click="savePlan">保存投入与模块</LrButton>
        </div>
      </LrCard>

      <LrCard padding="lg" id="review">
        <div class="settings-head">
          <div>
            <h2>复习设置</h2>
            <p class="lr-caption">复习策略按项目独立；此处只控制本项目是否启用自动复习。</p>
          </div>
          <LrBadge :tone="reviewEnabled ? 'success' : 'neutral'">{{ reviewEnabled ? "已启用" : "已停用" }}</LrBadge>
        </div>
        <label class="settings-switch">
          <input v-model="reviewEnabled" type="checkbox"/>
          <span>为本项目启用自动复习调度</span>
        </label>
        <p class="lr-caption">
          {{ reviewPolicy ? `当前算法：${reviewPolicy.algorithm_type}` : "尚未创建项目级策略，保存后使用默认算法。" }}
        </p>
        <div class="settings-actions">
          <LrButton variant="primary" :loading="reviewSaving" @click="saveReviewPolicy">保存复习设置</LrButton>
          <RouterLink class="lr-link" :to="`/projects/${project.id}/reviews`">查看复习队列 →</RouterLink>
        </div>
      </LrCard>

      <LrCard padding="lg" id="lifecycle">
        <h2>项目状态</h2>
        <p class="lr-caption">完成或归档不会删除学习记录；需要时仍可重新开启。</p>
        <div class="settings-actions">
          <LrButton
            v-for="action in lifecycleActions"
            :key="action.action"
            :variant="action.variant"
            @click="runAction(action.action)"
          >
            {{ action.label }}
          </LrButton>
        </div>
      </LrCard>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.settings-layout { display: grid; align-items: start; gap: 16px; grid-template-columns: 200px minmax(0, 1fr); }
.settings-nav { position: sticky; top: 84px; display: flex; flex-direction: column; gap: 3px; padding: 8px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-md); background: var(--lr-surface); }
.settings-nav a { padding: 8px 10px; border-radius: var(--lr-radius-sm); color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); text-decoration: none; }
.settings-nav a:hover { background: var(--lr-brand-soft); color: var(--lr-brand-strong); }
.settings-content { display: flex; min-width: 0; flex-direction: column; gap: 16px; }
.priority-suggestion { padding: 12px; margin-top: 12px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); }
.priority-suggestion__head { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px; }
.priority-suggestion__reason { margin: 8px 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); }
.priority-suggestion__error { margin: 8px 0 0; color: var(--lr-danger); font-size: var(--lr-text-xs); }
@media (max-width: 900px) { .settings-layout { grid-template-columns: 1fr; } .settings-nav { position: static; flex-direction: row; overflow-x: auto; } }
.settings-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 14px;
}

.settings-head h2,
.lr-card h2 {
  margin: 0 0 4px;
  color: var(--lr-ink);
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.settings-grid {
  display: grid;
  gap: 12px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.settings-textarea {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin-top: 12px;
}

.settings-textarea textarea {
  width: 100%;
  padding: 9px 10px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-base);
  resize: vertical;
}

.settings-textarea textarea:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.settings-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-top: 14px;
}

.settings-switches {
  display: flex;
  flex-wrap: wrap;
  gap: 10px 22px;
  margin-top: 12px;
}

.settings-switch {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
}

.settings-error {
  margin: 0 0 12px;
  color: var(--lr-danger);
  font-size: var(--lr-text-sm);
}

@media (max-width: 720px) {
  .settings-grid {
    grid-template-columns: 1fr;
  }
}
</style>
