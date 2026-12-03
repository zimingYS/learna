<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {
  createLifeRecord,
  updateLifeRecord,
  type LifeRecord,
  type LifeRecordType,
} from "../../api/life";
import {describeError} from "../../api/http";
import ModalDialog from "../ui/ModalDialog.vue";
import {
  LIFE_TYPE_LABELS,
  MEAL_TYPE_OPTIONS,
  blankDraft,
  buildLifeRecordInput,
  draftFromRecord,
  validateLifeRecordDraft,
  type LifeRecordDraft,
} from "../../views/life/life-rules";

const props = defineProps<{
  open: boolean;
  recordType: LifeRecordType;
  record: LifeRecord | null;
}>();

const emit = defineEmits<{close: []; saved: []}>();

const draft = ref<LifeRecordDraft>(blankDraft(props.recordType));
const loading = ref(false);
const error = ref("");

const isEditing = computed(() => props.record !== null);

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    error.value = "";
    draft.value =
      props.record === null ? blankDraft(props.recordType) : draftFromRecord(props.record);
  },
);

watch(
  () => props.recordType,
  (recordType) => {
    if (props.open && props.record === null) {
      draft.value = blankDraft(recordType);
    }
  },
);

async function submit(): Promise<void> {
  error.value = "";
  const invalid = validateLifeRecordDraft(props.recordType, draft.value);
  if (invalid !== null) {
    error.value = invalid;
    return;
  }

  loading.value = true;
  try {
    const input = buildLifeRecordInput(props.recordType, draft.value);
    if (props.record === null) {
      await createLifeRecord(props.recordType, input);
    } else {
      await updateLifeRecord(props.record.id, props.recordType, input);
    }
    emit("saved");
    emit("close");
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <ModalDialog
    :open="open"
    :title="`${isEditing ? '编辑' : '新建'}${LIFE_TYPE_LABELS[recordType]}`"
    description="单位固定为分钟、米、千克；保存后由后端按类型校验。"
    @close="emit('close')"
  >
    <form class="pf-form" @submit.prevent="submit">
      <p v-if="error" class="form-error" role="alert">{{ error }}</p>

      <template v-if="recordType === 'sleep'">
        <div class="pf-row">
          <label class="pf-group">
            <span class="pf-label">入睡时间<span class="pf-required">*</span></span>
            <input v-model="draft.sleep_start_at" class="pf-input" type="datetime-local">
          </label>
          <label class="pf-group">
            <span class="pf-label">起床时间<span class="pf-required">*</span></span>
            <input v-model="draft.wake_at" class="pf-input" type="datetime-local">
          </label>
        </div>
        <label class="pf-group">
          <span class="pf-label">睡眠时长（分钟）<span class="pf-required">*</span></span>
          <input
            v-model="draft.duration_minutes"
            class="pf-input"
            type="number"
            min="1"
            max="1440"
            step="1"
          >
        </label>
      </template>

      <template v-else-if="recordType === 'exercise'">
        <div class="pf-row">
          <label class="pf-group">
            <span class="pf-label">日期<span class="pf-required">*</span></span>
            <input v-model="draft.record_date" class="pf-input" type="date">
          </label>
          <label class="pf-group">
            <span class="pf-label">运动类型<span class="pf-required">*</span></span>
            <input v-model="draft.exercise_type" class="pf-input" maxlength="40" placeholder="跑步 / 游泳 / 力量训练">
          </label>
        </div>
        <div class="pf-row">
          <label class="pf-group">
            <span class="pf-label">时长（分钟）<span class="pf-required">*</span></span>
            <input
              v-model="draft.duration_minutes"
              class="pf-input"
              type="number"
              min="1"
              max="1440"
              step="1"
            >
          </label>
          <label class="pf-group">
            <span class="pf-label">距离（米，可选）</span>
            <input v-model="draft.distance_meters" class="pf-input" type="number" min="0" step="1">
          </label>
        </div>
      </template>

      <template v-else-if="recordType === 'meal'">
        <div class="pf-row">
          <label class="pf-group">
            <span class="pf-label">日期<span class="pf-required">*</span></span>
            <input v-model="draft.record_date" class="pf-input" type="date">
          </label>
          <label class="pf-group">
            <span class="pf-label">餐次<span class="pf-required">*</span></span>
            <select v-model="draft.meal_type" class="pf-input">
              <option v-for="item in MEAL_TYPE_OPTIONS" :key="item.value" :value="item.value">
                {{ item.label }}
              </option>
            </select>
          </label>
        </div>
        <label class="pf-group">
          <span class="pf-label">饮食内容<span class="pf-required">*</span></span>
          <textarea v-model="draft.content" class="pf-input" rows="3" maxlength="2000" placeholder="例如：米饭、鸡胸肉、西兰花"/>
        </label>
      </template>

      <template v-else>
        <div class="pf-row">
          <label class="pf-group">
            <span class="pf-label">测量时间<span class="pf-required">*</span></span>
            <input v-model="draft.measured_at" class="pf-input" type="datetime-local">
          </label>
          <label class="pf-group">
            <span class="pf-label">体重（kg）<span class="pf-required">*</span></span>
            <input
              v-model="draft.weight_kg"
              class="pf-input"
              type="number"
              min="0.1"
              max="499.9"
              step="0.1"
            >
          </label>
        </div>
      </template>

      <label class="pf-group">
        <span class="pf-label">备注（可选，≤500 字）</span>
        <textarea v-model="draft.note" class="pf-input" rows="2" maxlength="500"/>
      </label>

      <div class="pf-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="emit('close')">取消</button>
        <button class="pf-btn pf-btn--primary" type="submit" :disabled="loading">
          {{ loading ? "保存中…" : "保存" }}
        </button>
      </div>
    </form>
  </ModalDialog>
</template>

<style scoped>
.form-error {
  margin: 0 0 12px;
  padding: 8px 10px;
  border: 1px solid var(--rose-line-soft);
  border-radius: var(--radius-sm);
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}
</style>
