<script setup lang="ts">
import {describeError} from "../../../api/http";
import {onMounted, ref} from "vue";

import {
  createProjectOutcome,
  deleteProjectOutcome,
  fetchProjectOutcomes,
  updateProjectOutcome,
  type ProjectOutcomeItem,
  type ProjectOutcomeType,
} from "../../../api/projects";
import LrButton from "../../components/LrButton.vue";
import LrCard from "../../components/LrCard.vue";
import LrDialog from "../../components/LrDialog.vue";
import LrEmptyState from "../../components/LrEmptyState.vue";
import LrInput from "../../components/LrInput.vue";
import LrSelect from "../../components/LrSelect.vue";
import ProjectSetupFooter from "../../components/setup/ProjectSetupFooter.vue";
import {useSetupDraft} from "../../composables/useSetupDraft";

const props = defineProps<{projectId: string}>();
const emit = defineEmits<{back: []; skip: []; next: []}>();

interface OutcomeForm {
  id?: string;
  title: string;
  description: string;
  target_at: string;
  outcome_type: ProjectOutcomeType;
  status: string;
  year: string;
  school: string;
  major: string;
  admission_type: string;
  subjects: string;
}

const forms = ref<OutcomeForm[]>([]);
const draft = useSetupDraft<OutcomeForm[]>(`${props.projectId}:outcome`, forms);
const loading = ref(true);
const saving = ref(false);
const error = ref("");
const savedAt = ref<string | null>(null);
const removeIndex = ref<number | null>(null);

const typeOptions: {value: ProjectOutcomeType; label: string}[] = [
  {value: "admission", label: "升学"},
  {value: "score", label: "考试分数"},
  {value: "skill", label: "技能"},
  {value: "certificate", label: "证书"},
  {value: "custom", label: "自定义"},
];

const admissionOptions = [
  {value: "academic", label: "学硕"},
  {value: "professional", label: "专硕"},
  {value: "undecided", label: "未确定"},
];

const statusOptions = [
  {value: "confirmed", label: "已确定"},
  {value: "partial", label: "部分确定"},
  {value: "draft", label: "待补充"},
  {value: "unknown", label: "暂未确定"},
];

function emptyForm(): OutcomeForm {
  return {
    title: "",
    description: "",
    target_at: "",
    outcome_type: "custom",
    status: "draft",
    year: "",
    school: "",
    major: "",
    admission_type: "undecided",
    subjects: "",
  };
}

function toForm(item: ProjectOutcomeItem): OutcomeForm {
  const metadata = (item.metadata ?? {}) as Record<string, unknown>;
  return {
    id: item.id,
    title: item.title,
    description: item.description ?? "",
    target_at: item.target_at?.slice(0, 10) ?? "",
    outcome_type: item.outcome_type,
    status: typeof metadata.status === "string" ? metadata.status : "draft",
    year: metadata.year == null ? "" : String(metadata.year),
    school: typeof metadata.school === "string" ? metadata.school : "",
    major: typeof metadata.major === "string" ? metadata.major : "",
    admission_type:
      typeof metadata.admission_type === "string" ? metadata.admission_type : "undecided",
    subjects: Array.isArray(metadata.subjects) ? metadata.subjects.join("、") : "",
  };
}

function buildMetadata(form: OutcomeForm): Record<string, unknown> {
  const metadata: Record<string, unknown> = {status: form.status};
  if (form.outcome_type !== "admission") return metadata;
  if (form.year.trim()) metadata.year = Number(form.year);
  if (form.school.trim()) metadata.school = form.school.trim();
  if (form.major.trim()) metadata.major = form.major.trim();
  if (form.admission_type !== "undecided") metadata.admission_type = form.admission_type;
  const subjects = form.subjects
    .split(/[、,，\n]/)
    .map((item) => item.trim())
    .filter(Boolean);
  if (subjects.length > 0) metadata.subjects = subjects;
  return metadata;
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchProjectOutcomes(props.projectId);
    forms.value = data.items.map(toForm);
    if (data.items.length === 0) {
      const savedDraft = draft.read();
      if (savedDraft && savedDraft.length > 0) forms.value = savedDraft;
    }
    draft.markReady();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function addForm(): void {
  forms.value.push(emptyForm());
}

function confirmRemove(): void {
  if (removeIndex.value === null) return;
  const target = forms.value[removeIndex.value];
  if (!target) return;
  if (target.id) {
    void deleteProjectOutcome(props.projectId, target.id)
      .then(() => {
        forms.value.splice(removeIndex.value!, 1);
        savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
      })
      .catch((cause: unknown) => {
        error.value = describeError(cause);
      })
      .finally(() => {
        removeIndex.value = null;
      });
  } else {
    forms.value.splice(removeIndex.value, 1);
    removeIndex.value = null;
  }
}

function validate(): boolean {
  if (forms.value.length === 0) {
    error.value = "至少添加一个成果，或选择暂时跳过";
    return false;
  }
  const emptyIndex = forms.value.findIndex((form) => !form.title.trim());
  if (emptyIndex >= 0) {
    error.value = `请填写第 ${emptyIndex + 1} 个成果的名称`;
    return false;
  }
  return true;
}

async function save(): Promise<boolean> {
  if (!validate()) return false;
  saving.value = true;
  error.value = "";
  try {
    const saved: OutcomeForm[] = [];
    for (const form of forms.value) {
      const payload = {
        title: form.title.trim(),
        description: form.description.trim() || undefined,
        target_at: form.target_at ? `${form.target_at}T23:59:00+08:00` : undefined,
        outcome_type: form.outcome_type,
        metadata: buildMetadata(form),
      };
      const item = form.id
        ? await updateProjectOutcome(props.projectId, form.id, payload)
        : await createProjectOutcome(props.projectId, payload);
      saved.push(toForm(item));
    }
    forms.value = saved;
    draft.clear();
    savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
    return true;
  } catch (cause: unknown) {
    error.value = describeError(cause);
    return false;
  } finally {
    saving.value = false;
  }
}

async function handleNext(): Promise<void> {
  if (await save()) emit("next");
}

onMounted(load);
</script>

<template>
  <div class="outcome-step">
    <LrCard padding="lg">
      <div class="section-head">
        <div>
          <h2>项目最终成果</h2>
          <p class="lr-caption">项目级、跨阶段的长期方向，可以添加多个成果；未确定的字段留空即可。</p>
        </div>
        <LrButton size="sm" variant="secondary" @click="addForm">+ 添加最终成果</LrButton>
      </div>

      <p v-if="loading" class="lr-caption">正在读取项目成果…</p>
      <LrEmptyState
        v-else-if="forms.length === 0"
        title="还没有定义项目最终成果"
        description="例如：考取目标院校计算机相关专业硕士。也可以先跳过，之后再补。"
      >
        <template #actions>
          <LrButton variant="primary" @click="addForm">添加第一个成果</LrButton>
        </template>
      </LrEmptyState>

      <div v-else class="outcome-list">
        <LrCard v-for="(form, index) in forms" :key="form.id ?? `new-${index}`" padding="md" variant="muted">
          <div class="outcome-card-head">
            <strong>成果 {{ index + 1 }}</strong>
            <LrButton size="sm" variant="ghost" @click="removeIndex = index">删除</LrButton>
          </div>

          <div class="outcome-grid">
            <LrInput
              :id="`outcome-title-${index}`"
              v-model="form.title"
              label="成果名称"
              required
              placeholder="例如：考取目标院校计算机相关专业硕士"
            />
            <LrSelect
              :id="`outcome-type-${index}`"
              v-model="form.outcome_type"
              label="成果类型"
              :options="typeOptions"
            />
            <LrSelect
              :id="`outcome-status-${index}`"
              v-model="form.status"
              label="成果状态"
              :options="statusOptions"
            />
            <LrInput
              :id="`outcome-target-${index}`"
              v-model="form.target_at"
              label="期望达成日期（可选）"
              type="date"
            />
          </div>

          <label class="setup-textarea">
            <span class="lr-field__label">成果说明</span>
            <textarea
              v-model="form.description"
              rows="2"
              placeholder="描述达成时的具体表现或验收标准"
            />
          </label>

          <div v-if="form.outcome_type === 'admission'" class="admission-box">
            <p class="admission-title">升学信息</p>
            <div class="outcome-grid">
              <LrInput :id="`outcome-year-${index}`" v-model="form.year" label="考研年份" type="number" placeholder="例如：2028"/>
              <LrInput :id="`outcome-school-${index}`" v-model="form.school" label="目标院校（可空）" placeholder="暂未确定可以留空"/>
              <LrInput :id="`outcome-major-${index}`" v-model="form.major" label="目标专业（可空）" placeholder="暂未确定可以留空"/>
              <LrSelect :id="`outcome-admission-${index}`" v-model="form.admission_type" label="报考类型" :options="admissionOptions"/>
            </div>
            <LrInput
              :id="`outcome-subjects-${index}`"
              v-model="form.subjects"
              label="考试科目（可选，用顿号或逗号分隔）"
              placeholder="例如：数学一、英语一、政治、专业课"
              hint="未确定科目可以留空，之后完善"
            />
            <p class="unconfirmed-note">未确定的院校、专业和科目不会被自动补全，也不会被当作事实。</p>
          </div>
        </LrCard>
      </div>
    </LrCard>

    <ProjectSetupFooter
      primary-label="保存并继续 →"
      :saving="saving"
      :saved-at="savedAt"
      :error="error"
      @back="emit('back')"
      @skip="emit('skip')"
      @next="handleNext"
    />
  </div>

  <LrDialog
    :open="removeIndex !== null"
    title="删除这个最终成果？"
    description="删除后该成果不会出现在项目概览中，已关联的其他数据不受影响。"
    confirm-label="删除"
    danger
    @close="removeIndex = null"
    @confirm="confirmRemove"
  />
</template>

<style scoped>
.outcome-step {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.section-head,
.outcome-card-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.section-head h2,
.admission-title {
  margin: 0 0 4px;
  color: var(--lr-ink);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.outcome-list {
  display: flex;
  flex-direction: column;
  gap: 14px;
  margin-top: 14px;
}

.outcome-grid {
  display: grid;
  gap: 12px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  margin-top: 12px;
}

.setup-textarea {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin-top: 12px;
}

.setup-textarea textarea {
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

.admission-box {
  padding: 12px;
  margin-top: 14px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
}

.admission-title {
  margin-bottom: 0;
  font-size: var(--lr-text-base);
}

.unconfirmed-note {
  margin: 10px 0 0;
  color: var(--lr-warning);
  font-size: var(--lr-text-xs);
}

@media (max-width: 760px) {
  .outcome-grid {
    grid-template-columns: 1fr;
  }
}
</style>