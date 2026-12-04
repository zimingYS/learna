<script setup lang="ts">
import {computed, onMounted, ref} from "vue";

import {fetchTasks, type TaskItem} from "../../../api/planning";
import {createScheduledActivity} from "../../../api/schedule";
import {businessToday} from "../../../lib/business-date";

import LrCard from "../../components/LrCard.vue";
import LrEmptyState from "../../components/LrEmptyState.vue";
import LrInput from "../../components/LrInput.vue";
import ProjectSetupFooter from "../../components/setup/ProjectSetupFooter.vue";

const props = defineProps<{projectId: string}>();
const emit = defineEmits<{back: []; skip: []; next: []}>();

const tasks = ref<TaskItem[]>([]);
const selectedTaskId = ref("");
const scheduledDate = ref(businessToday());
const selectedPreset = ref("60");
const customMinutes = ref("60");
const plannedMinutes = computed(() => selectedPreset.value === "custom" ? customMinutes.value : selectedPreset.value);
const startTime = ref("");
const flexible = ref(false);
const loading = ref(true);
const saving = ref(false);
const error = ref("");
const savedAt = ref<string | null>(null);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchTasks(props.projectId, {page: 1, page_size: 100, status: "todo"});
    tasks.value = data.items;
    selectedTaskId.value = data.items[0]?.id ?? "";
  } catch (cause: unknown) {
    error.value = cause instanceof Error ? cause.message : "读取学习任务失败";
  } finally {
    loading.value = false;
  }
}

async function createSchedule(): Promise<void> {
  if (!selectedTaskId.value) {
    error.value = "请选择一个学习任务";
    return;
  }
  const minutes = Number(plannedMinutes.value);
  if (!Number.isFinite(minutes) || minutes < 15 || minutes > 480) {
    error.value = "预计学习时长需在 15–480 分钟之间";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    await createScheduledActivity({
      scheduled_date: scheduledDate.value,
      planned_minutes: Math.round(minutes),
      activity_type: "task",
      task_id: selectedTaskId.value,
      project_id: props.projectId,
      starts_at:
        !flexible.value && startTime.value
          ? `${scheduledDate.value}T${startTime.value}:00+08:00`
          : undefined,
    });
    savedAt.value = new Date().toLocaleTimeString("zh-CN", {hour: "2-digit", minute: "2-digit"});
    emit("next");
  } catch (cause: unknown) {
    error.value = cause instanceof Error ? cause.message : "创建学习安排失败";
  } finally {
    saving.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="schedule-step">
    <LrCard padding="lg">
      <h2>准备开始学习了吗？</h2>
      <p class="lr-caption">从刚创建的学习任务中选择一项，安排第一次学习。它只是计划，不会生成学习记录。</p>

      <p v-if="loading" class="lr-caption">正在读取学习任务…</p>
      <LrEmptyState
        v-else-if="tasks.length === 0"
        title="还没有可安排的学习任务"
        description="可以先返回任务拆解创建任务，或稍后安排直接进入项目。"
        compact
      />

      <template v-else>
        <section class="task-picker">
          <p class="section-label">选择学习任务</p>
          <label v-for="task in tasks" :key="task.id" :class="['task-option', {selected: selectedTaskId === task.id}]">
            <input v-model="selectedTaskId" type="radio" :value="task.id">
            <span>
              <strong>{{ task.title }}</strong>
              <small>{{ task.estimated_minutes ? `预计 ${task.estimated_minutes} 分钟` : "时长未设置" }}</small>
            </span>
          </label>
        </section>

        <div class="schedule-fields">
          <LrInput id="schedule-date" v-model="scheduledDate" label="学习日期" type="date"/>
          <div class="duration-field">
            <span class="lr-field__label">预计学习时长</span>
            <div class="duration-presets">
              <button v-for="value in ['30', '60', '90']" :key="value" type="button" :class="{active: selectedPreset === value}" @click="selectedPreset = value">{{ value }} 分钟</button>
              <button type="button" :class="{active: selectedPreset === 'custom'}" @click="selectedPreset = 'custom'">自定义</button>
            </div>
            <LrInput v-if="selectedPreset === 'custom'" id="schedule-minutes" v-model="customMinutes" label="自定义分钟数" type="number"/>
          </div>
          <LrInput id="schedule-start" v-model="startTime" label="具体开始时间（可选）" type="time" :disabled="flexible"/>
          <label class="flexible-check">
            <input v-model="flexible" type="checkbox">
            暂不指定具体时间，放入今日待安排列表
          </label>
        </div>

        <p class="budget-note">每日可学习时间是用户级预算，可以按日期调整；本次安排不会修改其他日期的预算。</p>
      </template>
    </LrCard>

    <ProjectSetupFooter
      primary-label="创建学习安排"
      :can-skip="true"
      :saving="saving"
      :saved-at="savedAt"
      :error="error"
      @back="emit('back')"
      @skip="emit('skip')"
      @next="createSchedule"
    />
  </div>
</template>

<style scoped>
.schedule-step {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.schedule-step h2 {
  margin: 0 0 4px;
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-xl);
  font-weight: 800;
}

.task-picker {
  margin-top: 16px;
}

.section-label {
  margin: 0 0 8px;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
  font-weight: 700;
}

.task-option {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  padding: 10px 12px;
  margin-bottom: 6px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  cursor: pointer;
}

.task-option.selected {
  border-color: var(--lr-brand);
  background: var(--lr-brand-soft);
}

.task-option strong {
  display: block;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
}

.task-option small {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.schedule-fields {
  display: grid;
  gap: 12px;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  margin-top: 16px;
}

.duration-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.duration-presets {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.duration-presets button {
  min-height: 36px;
  padding: 0 10px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink-secondary);
  font: inherit;
  font-size: var(--lr-text-xs);
  cursor: pointer;
}

.duration-presets button.active {
  border-color: var(--lr-brand);
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-weight: 600;
}

.flexible-check {
  display: flex;
  grid-column: 1 / -1;
  align-items: center;
  gap: 8px;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.budget-note {
  margin: 12px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

@media (max-width: 760px) {
  .schedule-fields {
    grid-template-columns: 1fr;
  }
}
</style>