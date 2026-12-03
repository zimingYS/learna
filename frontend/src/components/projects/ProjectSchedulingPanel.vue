<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {describeError} from "../../api/http";
import {
  fetchCommitmentRules,
  fetchCommitmentStatus,
  fetchPriorityOverrides,
  type CommitmentProgressItem,
  type CommitmentRuleItem,
  type PriorityOverrideItem,
  type SchedulingConflict,
} from "../../api/projectScheduling";
import CommitmentRuleCard from "./CommitmentRuleCard.vue";
import PriorityOverrideCard from "./PriorityOverrideCard.vue";
import ProjectEventTimeline from "./ProjectEventTimeline.vue";

const props = defineProps<{ projectId: string }>();

const overrides = ref<PriorityOverrideItem[]>([]);
const rules = ref<CommitmentRuleItem[]>([]);
const progress = ref<CommitmentProgressItem[]>([]);
const priorityConflicts = ref<SchedulingConflict[]>([]);
const statusConflicts = ref<SchedulingConflict[]>([]);
const notice = ref("");
const error = ref("");
const loading = ref(false);
const refreshKey = ref(0);

const conflicts = computed<SchedulingConflict[]>(() => {
  const seen = new Set<string>();
  return [...priorityConflicts.value, ...statusConflicts.value].filter((conflict) => {
    const key = `${conflict.kind}:${conflict.related_id}`;
    if (seen.has(key)) {
      return false;
    }
    seen.add(key);
    return true;
  });
});

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";

  try {
    const [overrideData, ruleData, statusData] = await Promise.all([
      fetchPriorityOverrides(props.projectId, {page_size: 100}),
      fetchCommitmentRules(props.projectId, {page_size: 100}),
      fetchCommitmentStatus(props.projectId),
    ]);

    overrides.value = overrideData.items;
    priorityConflicts.value = overrideData.conflicts;
    rules.value = ruleData.items;
    progress.value = statusData.items;
    statusConflicts.value = statusData.conflicts;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function handleChanged(message: string): void {
  notice.value = message;
  refreshKey.value += 1;
  void load();
}

onMounted(() => {
  void load();
});
</script>

<template>
  <section class="scheduling" aria-labelledby="scheduling-title">
    <header class="head">
      <div>
        <h2 id="scheduling-title">调度配置</h2>
        <p class="hint">临时标记与投入保障只提供调度建议，不覆盖基础重要程度。</p>
      </div>
      <button class="ghost-btn" :disabled="loading" type="button" @click="load">
        {{ loading ? "刷新中…" : "刷新" }}
      </button>
    </header>

    <p v-if="error" class="error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice" role="status">{{ notice }}</p>

    <div v-if="conflicts.length > 0" class="conflict-banner" role="status">
      <strong>当前存在 {{ conflicts.length }} 条调度冲突</strong>
      <span>配置已保存，请根据提示自行调整。</span>
    </div>

    <div class="grid">
      <PriorityOverrideCard
        :conflicts="priorityConflicts"
        :items="overrides"
        :project-id="projectId"
        @changed="handleChanged"
      />
      <CommitmentRuleCard
        :items="rules"
        :progress="progress"
        :project-id="projectId"
        @changed="handleChanged"
      />
    </div>

    <ProjectEventTimeline :project-id="projectId" :refresh-key="refreshKey"/>
  </section>
</template>

<style scoped>
.scheduling {
  margin-top: 20px;
}

.head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 14px;
}

.head h2 {
  margin: 0 0 4px;
  color: var(--ink-1);
  font-size: 18px;
  font-weight: 700;
}

.hint {
  margin: 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.ghost-btn {
  min-height: 34px;
  padding: 0 14px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  background: var(--surface);
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}

.ghost-btn:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}

.error,
.notice {
  padding: 9px 12px;
  margin: 0 0 12px;
  border-radius: 8px;
  font-size: 12.5px;
}

.error {
  background: var(--rose-soft);
  color: var(--rose-ink);
}

.notice {
  border: 1px solid var(--success-line);
  background: var(--success-soft);
  color: var(--success-ink);
}

.conflict-banner {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  padding: 10px 14px;
  margin: 0 0 14px;
  border: 1px solid #f4d9a8;
  border-radius: 10px;
  background: #fff9ec;
  color: #8f5c14;
  font-size: 12.5px;
}

.grid {
  display: grid;
  align-items: start;
  gap: 18px;
  margin-bottom: 18px;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
}

@media (max-width: 860px) {
  .grid {
    grid-template-columns: 1fr;
  }
}
</style>
