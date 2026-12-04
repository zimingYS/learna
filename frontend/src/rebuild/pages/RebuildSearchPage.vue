<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {RouterLink, useRoute, useRouter} from "vue-router";
import {describeError} from "../../api/http";
import {searchAll, type SearchItem, type SearchKind} from "../../api/search";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSearchField from "../components/LrSearchField.vue";
import LrSkeleton from "../components/LrSkeleton.vue";

const route = useRoute();
const router = useRouter();
const query = ref("");
const items = ref<SearchItem[]>([]);
const loading = ref(false);
const searched = ref(false);
const error = ref("");

const groups = computed(() => {
  const order: {kind: SearchKind; label: string}[] = [
    {kind: "project", label: "项目"},
    {kind: "task", label: "任务"},
    {kind: "content", label: "学习内容"},
    {kind: "review", label: "复习项"},
  ];
  return order
    .map((group) => ({
      ...group,
      items: items.value.filter((item) => item.kind === group.kind),
    }))
    .filter((group) => group.items.length > 0);
});

const kindLabels: Record<SearchKind, string> = {
  project: "项目",
  task: "任务",
  content: "学习内容",
  review: "复习项",
};

async function runSearch(value: string): Promise<void> {
  const nextQuery = value.trim();
  query.value = nextQuery;
  if (nextQuery === "") {
    items.value = [];
    searched.value = false;
    return;
  }
  loading.value = true;
  error.value = "";
  try {
    const data = await searchAll(nextQuery);
    items.value = data.items;
    searched.value = true;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function submit(value: string): void {
  const nextQuery = value.trim();
  if (nextQuery === "") return;
  void router.push({path: "/search", query: {q: nextQuery}});
}

watch(
  () => route.query.q,
  (value) => {
    void runSearch(typeof value === "string" ? value : "");
  },
  {immediate: true},
);
</script>

<template>
  <div class="lr-page">
    <LrPageHeader eyebrow="全局搜索" title="搜索" description="跨项目、任务、学习内容与复习项查找对象，点击直达。"/>

    <LrCard padding="lg">
      <LrSearchField
        :model-value="query"
        placeholder="搜索项目、任务、学习项、复习项"
        @update="query = $event"
        @submit="submit"
      />
    </LrCard>

    <LrErrorState v-if="error" :message="error" @retry="runSearch(query)"/>
    <div v-if="loading" class="search-loading">
      <LrSkeleton :height="64" width="100%"/>
      <LrSkeleton :height="64" width="100%"/>
      <LrSkeleton :height="64" width="100%"/>
    </div>

    <template v-else-if="searched">
      <LrEmptyState
        v-if="items.length === 0"
        title="没有找到匹配结果"
        :description="`没有与「${query}」相关的项目、任务、学习内容或复习项。`"
      />
      <div v-else class="search-groups">
        <LrCard v-for="group in groups" :key="group.kind" padding="lg">
          <div class="group-head"><h2>{{ group.label }}</h2><span>{{ group.items.length }}</span></div>
          <ul class="result-list">
            <li v-for="item in group.items" :key="`${item.kind}-${item.id}`">
              <RouterLink class="result-item" :to="item.route">
                <span class="result-kind">{{ kindLabels[item.kind] }}</span>
                <span class="result-copy">
                  <strong>{{ item.title }}</strong>
                  <small v-if="item.subtitle">{{ item.subtitle }}</small>
                  <small v-if="item.project_name" class="result-project">{{ item.project_name }}</small>
                </span>
                <span class="result-arrow" aria-hidden="true">→</span>
              </RouterLink>
            </li>
          </ul>
        </LrCard>
      </div>
    </template>

    <LrEmptyState
      v-else-if="!loading && !error"
      title="输入关键词开始搜索"
      description="支持项目名称、任务标题、学习内容标题和复习内容标题。"
    />
  </div>
</template>

<style scoped>
.search-loading {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-top: 16px;
}

.search-groups {
  display: flex;
  flex-direction: column;
  gap: 14px;
  margin-top: 16px;
}

.group-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.group-head h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.group-head span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.result-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 8px 0 0;
  list-style: none;
}

.result-item {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 9px 8px;
  border-radius: var(--lr-radius-sm);
  color: inherit;
  text-decoration: none;
}

.result-item:hover {
  background: var(--lr-surface-muted);
}

.result-kind {
  flex-shrink: 0;
  padding: 2px 6px;
  margin-top: 1px;
  border-radius: 4px;
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
}

.result-copy {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 2px;
}

.result-copy strong {
  overflow: hidden;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.result-copy small {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.result-project {
  color: var(--lr-ink-secondary) !important;
}

.result-arrow {
  flex-shrink: 0;
  color: var(--lr-ink-tertiary);
}
</style>
