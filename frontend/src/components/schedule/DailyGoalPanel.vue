<script setup lang="ts">
import {ref, watch} from "vue";
import type {DailyGoal} from "../../api/schedule";
import {upsertDailyGoal} from "../../api/schedule";
import {describeError} from "../../api/http";
import {formatMinutes} from "../../views/schedule/schedule-rules";

const props = defineProps<{
  goal: DailyGoal | null;
  date: string;
  loading: boolean;
}>();

const emit = defineEmits<{saved: []}>();

const target = ref(0);
const note = ref("");
const saving = ref(false);
const error = ref("");

watch(
  () => [props.goal, props.date] as const,
  () => {
    target.value = props.goal?.target_minutes ?? 0;
    note.value = props.goal?.note ?? "";
    error.value = "";
  },
  {immediate: true},
);

async function save(): Promise<void> {
  error.value = "";
  saving.value = true;
  try {
    await upsertDailyGoal(props.date, {
      target_minutes: target.value,
      note: note.value.trim() || null,
    });
    emit("saved");
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <section class="goal-panel">
    <header class="panel-head">
      <div>
        <h2>每日目标</h2>
        <p v-if="goal">当前目标 {{ formatMinutes(goal.target_minutes) }} · 目标不是硬上限</p>
        <p v-else>还没有设置 {{ date }} 的目标。</p>
      </div>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <form v-else class="goal-form" @submit.prevent="save">
      <label class="pf-group">
        <span class="pf-label">目标分钟数</span>
        <input v-model.number="target" class="pf-input" type="number" min="0" max="1440">
      </label>
      <label class="pf-group goal-note">
        <span class="pf-label">备注（可选）</span>
        <input v-model="note" class="pf-input" maxlength="500" placeholder="例如：晚上 19:00–21:00">
      </label>
      <button class="pf-btn pf-btn--primary" type="submit" :disabled="saving">
        {{ saving ? "保存中…" : "保存目标" }}
      </button>
    </form>
    <p v-if="error" class="pf-error" role="alert">{{ error }}</p>
  </section>
</template>

<style scoped>
.goal-panel {
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 17px;
  font-weight: 650;
}

.panel-head p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.panel-state {
  margin: 0;
  padding: 20px 0 4px;
  color: var(--ink-3);
  font-size: 12.5px;
  text-align: center;
}

.goal-form {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 10px;
  margin-top: 14px;
}

.goal-note {
  flex: 1;
  min-width: 220px;
}
</style>
