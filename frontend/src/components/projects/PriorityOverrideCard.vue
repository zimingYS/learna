<script setup lang="ts">
import {confirmAction} from "../../lib/confirm";
import {ref} from "vue";
import {describeError} from "../../api/http";
import {
  cancelPriorityOverride,
  createPriorityOverride,
  type PriorityMarkerType,
  type PriorityOverrideItem,
  type SchedulingConflict,
} from "../../api/projectScheduling";
import {formatDateTime, toIso, toLocalInput} from "../../lib/datetime";
import {
  PRIORITY_MARKER_HINTS,
  PRIORITY_MARKER_LABELS,
  PRIORITY_MARKER_OPTIONS,
  PRIORITY_STATUS_LABELS,
} from "../../views/projects/project-scheduling-rules";

const props = defineProps<{
  projectId: string;
  items: PriorityOverrideItem[];
  conflicts: SchedulingConflict[];
}>();

const emit = defineEmits<{changed: [message: string]}>();

const markerType = ref<PriorityMarkerType>("this_week_focus");
const effectiveFrom = ref(toLocalInput(new Date().toISOString()));
const effectiveUntil = ref("");
const note = ref("");
const pending = ref(false);
const error = ref("");

async function submit(): Promise<void> {
  if (!props.projectId || pending.value) {
    return;
  }

  const start = toIso(effectiveFrom.value);
  if (!start) {
    error.value = "请填写生效开始时间";
    return;
  }

  pending.value = true;
  error.value = "";

  try {
    const result = await createPriorityOverride(props.projectId, {
      marker_type: markerType.value,
      effective_from: start,
      effective_until: toIso(effectiveUntil.value),
      note: note.value.trim() || undefined,
    });

    note.value = "";
    const warning = result.conflicts.length > 0 ? "（存在冲突提示，请检查）" : "";
    emit("changed", `临时标记已创建${warning}`);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    pending.value = false;
  }
}

async function cancel(item: PriorityOverrideItem): Promise<void> {
  if (!await confirmAction({title: "取消确认", message: `取消「${PRIORITY_MARKER_LABELS[item.marker_type]}」标记？历史记录会保留。`, tone: "danger"})) {
    return;
  }

  pending.value = true;
  error.value = "";

  try {
    await cancelPriorityOverride(props.projectId, item.id);
    emit("changed", "临时标记已取消");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    pending.value = false;
  }
}
</script>

<template>
  <section class="card" aria-labelledby="priority-title">
    <h2 id="priority-title">临时标记</h2>
    <p class="hint">标记只影响调度建议，不覆盖项目的基础重要程度。</p>

    <p v-if="error" class="error" role="alert">{{ error }}</p>

    <ul v-if="items.length > 0" class="list">
      <li v-for="item in items" :key="item.id" class="list-item">
        <div class="item-main">
          <strong>{{ PRIORITY_MARKER_LABELS[item.marker_type] }}</strong>
          <span :class="['status', `status--${item.status}`]">
            {{ PRIORITY_STATUS_LABELS[item.status] }}
          </span>
        </div>
        <p class="item-meta">
          {{ formatDateTime(item.effective_from) }} 至
          {{ item.effective_until ? formatDateTime(item.effective_until) : "持续生效" }}
        </p>
        <p v-if="item.note" class="item-note">{{ item.note }}</p>
        <button
          v-if="item.status === 'active'"
          class="ghost-btn"
          :disabled="pending"
          type="button"
          @click="cancel(item)"
        >
          取消标记
        </button>
      </li>
    </ul>
    <p v-else class="empty">暂无临时标记。</p>

    <div v-if="conflicts.length > 0" class="conflict-box" role="status">
      <strong>发现调度冲突（不阻断保存）</strong>
      <p v-for="conflict in conflicts" :key="`${conflict.kind}-${conflict.related_id}`">
        {{ conflict.message }}
      </p>
    </div>

    <form class="form" @submit.prevent="submit">
      <h3>新增标记</h3>

      <label class="field">
        <span>标记类型</span>
        <select v-model="markerType">
          <option v-for="option in PRIORITY_MARKER_OPTIONS" :key="option.value" :value="option.value">
            {{ option.label }}
          </option>
        </select>
        <small>{{ PRIORITY_MARKER_HINTS[markerType] }}</small>
      </label>

      <div class="field-row">
        <label class="field">
          <span>生效开始</span>
          <input v-model="effectiveFrom" type="datetime-local"/>
        </label>
        <label class="field">
          <span>生效截止（可空）</span>
          <input v-model="effectiveUntil" type="datetime-local"/>
        </label>
      </div>

      <label class="field">
        <span>备注（可空）</span>
        <input v-model="note" maxlength="500" placeholder="例如：本周主攻极限"/>
      </label>

      <button class="primary-btn" :disabled="pending" type="submit">
        {{ pending ? "保存中…" : "添加标记" }}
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

.list-item {
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: #fafbfe;
}

.item-main {
  display: flex;
  align-items: center;
  gap: 8px;
}

.item-main strong {
  font-size: 13.5px;
}

.status {
  padding: 1px 8px;
  border-radius: 999px;
  font-size: 11px;
}

.status--active {
  background: #e8f8ef;
  color: var(--success-ink);
}

.status--expired {
  background: #f1f2f6;
  color: var(--ink-3);
}

.status--cancelled {
  background: #fdf0f0;
  color: var(--rose-ink);
}

.item-meta,
.item-note {
  margin: 6px 0 0;
  color: var(--ink-3);
  font-size: 12px;
}

.item-note {
  color: var(--ink-2);
}

.conflict-box {
  padding: 12px 14px;
  margin: 0 0 16px;
  border: 1px solid #f4d9a8;
  border-radius: 10px;
  background: #fff9ec;
  color: #8f5c14;
  font-size: 12.5px;
  line-height: 1.7;
}

.conflict-box p {
  margin: 4px 0 0;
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

.field small {
  color: var(--ink-3);
}

.primary-btn,
.ghost-btn {
  min-height: 36px;
  padding: 0 14px;
  border-radius: var(--radius-pill);
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}

.primary-btn {
  border: 1px solid transparent;
  background: var(--brand);
  color: #fff;
}

.ghost-btn {
  margin-top: 8px;
  border: 1px solid var(--line-strong);
  background: var(--surface);
  color: var(--ink-2);
}

.primary-btn:disabled,
.ghost-btn:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}
</style>
