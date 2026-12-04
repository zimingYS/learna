<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {describeError} from "../../api/http";
import {fetchOverallMastery, type OverallMasteryItem} from "../../api/mastery";
import LrBadge from "../components/LrBadge.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";

const items = ref<OverallMasteryItem[]>([]);
const levelFilter = ref("");
const loading = ref(true);
const error = ref("");

const levelOptions = [
  {value: "", label: "全部等级"},
  {value: "0", label: "L0 未入门"},
  {value: "1", label: "L1 了解"},
  {value: "2", label: "L2 会用"},
  {value: "3", label: "L3 熟练"},
  {value: "4", label: "L4 精通"},
];

const filtered = computed(() =>
  levelFilter.value === ""
    ? items.value
    : items.value.filter((item) => String(item.current_level) === levelFilter.value),
);

function levelTone(level: number): "neutral" | "warning" | "info" | "success" {
  if (level >= 3) return "success";
  if (level === 2) return "info";
  if (level <= 1) return "warning";
  return "neutral";
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchOverallMastery({page: 1, page_size: 100});
    items.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <LrPageHeader eyebrow="学习中心" title="掌握度" description="跨项目查看学习内容的当前掌握等级与评价依据。"/>
    <LrErrorState v-if="error" :message="error" @retry="load"/>
    <LrCard padding="lg">
      <div class="mastery-toolbar">
        <span class="lr-caption">共 {{ items.length }} 个已评价内容</span>
        <LrSelect id="mastery-level" v-model="levelFilter" :options="levelOptions" placeholder="全部等级"/>
      </div>
    </LrCard>

    <div v-if="loading" class="mastery-loading"><LrSkeleton :height="60" width="100%"/><LrSkeleton :height="60" width="100%"/></div>
    <LrEmptyState v-else-if="filtered.length === 0" title="暂无掌握度评价" description="完成一次系统评价或自评后，等级会显示在这里。"/>
    <LrCard v-else padding="lg">
      <ul class="mastery-list">
        <li v-for="item in filtered" :key="item.content_id">
          <span class="mastery-title">{{ item.content_title }}</span>
          <LrBadge :tone="levelTone(item.current_level)">L{{ item.current_level }}</LrBadge>
          <span class="mastery-meta">置信度 {{ Math.round(item.confidence * 100) }}% · {{ item.assessment_method }} · {{ item.evaluated_at.slice(0, 10) }}</span>
          <p v-if="item.explanation">{{ item.explanation }}</p>
        </li>
      </ul>
    </LrCard>
  </div>
</template>

<style scoped>
.mastery-toolbar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; }
.mastery-loading { display: flex; flex-direction: column; gap: 12px; margin-top: 14px; }
.mastery-list { padding: 0; margin: 0; list-style: none; }
.mastery-list li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; padding: 10px 4px; border-bottom: 1px solid var(--lr-border-soft); }
.mastery-list li:last-child { border-bottom: 0; }
.mastery-title { min-width: 180px; flex: 1; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.mastery-meta { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.mastery-list p { width: 100%; margin: 2px 0 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
</style>
