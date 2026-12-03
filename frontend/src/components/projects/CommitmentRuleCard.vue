<script setup lang="ts">
import {confirmAction} from "../../lib/confirm";
import {computed, ref} from "vue";
import {describeError} from "../../api/http";
import {
  createCommitmentRule,
  deleteCommitmentRule,
  updateCommitmentRule,
  type CommitmentMetricType,
  type CommitmentPeriodType,
  type CommitmentProgressItem,
  type CommitmentRuleItem,
} from "../../api/projectScheduling";
import {formatDate} from "../../lib/datetime";
import {
  COMMITMENT_METRIC_LABELS,
  COMMITMENT_METRIC_OPTIONS,
  COMMITMENT_PERIOD_OPTIONS,
  COMMITMENT_RISK_LABELS,
  formatProgressValue,
  formatRuleTarget,
  progressPercent,
} from "../../views/projects/project-scheduling-rules";

const props = defineProps<{
  projectId: string;
  items: CommitmentRuleItem[];
  progress: CommitmentProgressItem[];
}>();

const emit = defineEmits<{changed: [message: string]}>();

const periodType = ref<CommitmentPeriodType>("weekly");
const metricType = ref<CommitmentMetricType>("learning_minutes");
const targetValue = ref(300);
const effectiveFrom = ref(new Date().toISOString().slice(0, 10));
const note = ref("");
const pending = ref(false);
const error = ref("");

const progressByRule = computed(() => {
  const map = new Map<string, CommitmentProgressItem>();
  for (const item of props.progress) {
    map.set(item.rule_id, item);
  }
  return map;
});

async function submit(): Promise<void> {
  if (!props.projectId || pending.value) {
    return;
  }

  pending.value = true;
  error.value = "";

  try {
    await createCommitmentRule(props.projectId, {
      period_type: periodType.value,
      metric_type: metricType.value,
      target_value: targetValue.value,
      effective_from: effectiveFrom.value,
      note: note.value.trim() || undefined,
    });
    note.value = "";
    emit("changed", "投入保障规则已创建");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    pending.value = false;
  }
}

async function toggle(rule: CommitmentRuleItem): Promise<void> {
  pending.value = true;
  error.value = "";

  try {
    await updateCommitmentRule(props.projectId, rule.id, {enabled: !rule.enabled});
    emit("changed", rule.enabled ? "规则已停用" : "规则已启用");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    pending.value = false;
  }
}

async function remove(rule: CommitmentRuleItem): Promise<void> {
  if (!await confirmAction({title: "删除确认", message: "删除该投入保障规则？该操作不可恢复。", tone: "danger"})) {
    return;
  }

  pending.value = true;
  error.value = "";

  try {
    await deleteCommitmentRule(props.projectId, rule.id);
    emit("changed", "投入保障规则已删除");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    pending.value = false;
  }
}
</script>

<template>
  <section class="card" aria-labelledby="commitment-title">
    <h2 id="commitment-title">投入保障</h2>
    <p class="hint">
      多条规则独立统计；学习天数首期按原始学习天数（当天有学习活动即计 1 天），不是 AI 有效学习日。
    </p>

    <p v-if="error" class="error" role="alert">{{ error }}</p>

    <ul v-if="items.length > 0" class="list">
      <li v-for="rule in items" :key="rule.id" class="rule">
        <div class="rule-head">
          <strong>{{ formatRuleTarget(rule.period_type, rule.metric_type, rule.target_value) }}</strong>
          <span :class="['enabled', rule.enabled ? 'enabled--on' : 'enabled--off']">
            {{ rule.enabled ? "启用中" : "已停用" }}
          </span>
        </div>
        <p class="rule-meta">
          生效：{{ formatDate(rule.effective_from) }} 起
          <template v-if="rule.effective_until">，至 {{ formatDate(rule.effective_until) }}</template>
        </p>
        <p v-if="rule.note" class="rule-note">{{ rule.note }}</p>

        <div v-if="progressByRule.get(rule.id)" class="progress-block">
          <div class="progress-line">
            <span>
              {{ formatProgressValue(rule.metric_type, progressByRule.get(rule.id)!.achieved_value) }}
              / {{ formatProgressValue(rule.metric_type, rule.target_value) }}
            </span>
            <span :class="['risk', `risk--${progressByRule.get(rule.id)!.risk}`]">
              {{ COMMITMENT_RISK_LABELS[progressByRule.get(rule.id)!.risk] }}
            </span>
          </div>
          <div class="progress-track">
            <div
              class="progress-fill"
              :style="{width: `${progressPercent(rule.target_value, progressByRule.get(rule.id)!.achieved_value)}%`}"
            />
          </div>
          <p class="progress-meta">
            {{ formatDate(progressByRule.get(rule.id)!.period_start) }} 至
            {{ formatDate(progressByRule.get(rule.id)!.period_end) }}
            <template v-if="progressByRule.get(rule.id)!.metric_basis === 'raw_activity_days'">
              · 原始学习天数
            </template>
          </p>
        </div>

        <div class="rule-actions">
          <button class="ghost-btn" :disabled="pending" type="button" @click="toggle(rule)">
            {{ rule.enabled ? "停用" : "启用" }}
          </button>
          <button class="ghost-btn ghost-btn--danger" :disabled="pending" type="button" @click="remove(rule)">
            删除
          </button>
        </div>
      </li>
    </ul>
    <p v-else class="empty">暂无投入保障规则。</p>

    <form class="form" @submit.prevent="submit">
      <h3>新增规则</h3>

      <div class="field-row">
        <label class="field">
          <span>统计周期</span>
          <select v-model="periodType">
            <option v-for="option in COMMITMENT_PERIOD_OPTIONS" :key="option.value" :value="option.value">
              {{ option.label }}
            </option>
          </select>
        </label>
        <label class="field">
          <span>投入指标</span>
          <select v-model="metricType">
            <option v-for="option in COMMITMENT_METRIC_OPTIONS" :key="option.value" :value="option.value">
              {{ option.label }}
            </option>
          </select>
        </label>
      </div>

      <div class="field-row">
        <label class="field">
          <span>目标值（{{ COMMITMENT_METRIC_LABELS[metricType] }}）</span>
          <input v-model.number="targetValue" min="1" type="number"/>
        </label>
        <label class="field">
          <span>生效日期</span>
          <input v-model="effectiveFrom" type="date"/>
        </label>
      </div>

      <label class="field">
        <span>备注（可空）</span>
        <input v-model="note" maxlength="500" placeholder="例如：每周至少 5 小时"/>
      </label>

      <button class="primary-btn" :disabled="pending" type="submit">
        {{ pending ? "保存中…" : "添加规则" }}
      </button>
    </form>
  </section>
</template>

<style scoped>
.card {
  padding: 22px 24px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.card h2 {
  margin: 0 0 6px;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 650;
}

.hint,
.empty {
  margin: 0 0 14px;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.error {
  padding: 9px 12px;
  margin: 0 0 12px;
  border-radius: 8px;
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.list {
  display: grid;
  gap: 10px;
  padding: 0;
  margin: 0 0 16px;
  list-style: none;
}

.rule {
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: #fafbfe;
}

.rule-head,
.progress-line,
.rule-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.rule-head {
  justify-content: space-between;
}

.rule-head strong {
  font-size: 13.5px;
}

.enabled,
.risk {
  padding: 1px 8px;
  border-radius: 999px;
  font-size: 11px;
}

.enabled--on,
.risk--met {
  background: #e8f8ef;
  color: var(--success-ink);
}

.enabled--off {
  background: #f1f2f6;
  color: var(--ink-3);
}

.risk--on_track {
  background: #eef3fd;
  color: #2b5aa8;
}

.risk--at_risk {
  background: #fff4e5;
  color: #9a5b0a;
}

.rule-meta,
.rule-note,
.progress-meta {
  margin: 6px 0 0;
  color: var(--ink-3);
  font-size: 12px;
}

.progress-block {
  margin-top: 10px;
}

.progress-line {
  justify-content: space-between;
  color: var(--ink-2);
  font-size: 12px;
}

.progress-track {
  height: 6px;
  margin-top: 6px;
  overflow: hidden;
  border-radius: 999px;
  background: #eef0f5;
}

.progress-fill {
  height: 100%;
  border-radius: inherit;
  background: var(--brand);
}

.rule-actions {
  margin-top: 10px;
}

.ghost-btn,
.primary-btn {
  min-height: 32px;
  padding: 0 12px;
  border-radius: var(--radius-pill);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.ghost-btn {
  border: 1px solid var(--line-strong);
  background: var(--surface);
  color: var(--ink-2);
}

.ghost-btn--danger {
  border-color: #f0cccc;
  color: var(--rose-ink);
}

.primary-btn {
  border: 1px solid transparent;
  background: var(--brand);
  color: #fff;
}

.form {
  padding-top: 14px;
  border-top: 1px dashed var(--line);
}

.form h3 {
  margin: 0 0 10px;
  font-size: 13.5px;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin-bottom: 10px;
  color: var(--ink-2);
  font-size: 12.5px;
}

.field-row {
  display: grid;
  gap: 10px;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
}

@media (max-width: 600px) {
  .field-row {
    grid-template-columns: 1fr;
  }
}

.field input,
.field select {
  min-height: 36px;
  padding: 0 10px;
  border: 1px solid var(--line-strong);
  border-radius: 8px;
  background: var(--surface);
  color: var(--ink-1);
  font: inherit;
}

.primary-btn:disabled,
.ghost-btn:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}
</style>
