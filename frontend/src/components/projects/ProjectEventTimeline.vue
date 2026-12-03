<script setup lang="ts">
import {onMounted, ref, watch} from "vue";
import {describeError} from "../../api/http";
import {
  fetchProjectEvents,
  type ProjectEventItem,
  type ProjectEventType,
} from "../../api/projectScheduling";
import {formatDateTime} from "../../lib/datetime";
import {PROJECT_EVENT_LABELS, PROJECT_EVENT_OPTIONS} from "../../views/projects/project-scheduling-rules";

const props = defineProps<{
  projectId: string;
  refreshKey: number;
}>();

const items = ref<ProjectEventItem[]>([]);
const total = ref(0);
const page = ref(1);
const eventType = ref<ProjectEventType | "">("");
const loading = ref(false);
const error = ref("");

async function load(reset: boolean): Promise<void> {
  if (reset) {
    page.value = 1;
    items.value = [];
  }

  loading.value = true;
  error.value = "";

  try {
    const data = await fetchProjectEvents(props.projectId, {
      event_type: eventType.value || undefined,
      page: page.value,
      page_size: 10,
    });

    items.value = reset ? data.items : [...items.value, ...data.items];
    total.value = data.total;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function eventSummary(item: ProjectEventItem): string {
  if (item.reason) {
    return item.reason;
  }

  const from = item.from_value ? JSON.stringify(item.from_value) : "";
  const to = item.to_value ? JSON.stringify(item.to_value) : "";

  if (from && to) {
    return `${from} → ${to}`;
  }

  return to || from;
}

function loadMore(): void {
  page.value += 1;
  void load(false);
}

onMounted(() => {
  void load(true);
});

watch(eventType, () => {
  void load(true);
});

watch(
  () => props.refreshKey,
  () => {
    void load(true);
  },
);
</script>

<template>
  <section class="card" aria-labelledby="project-events-title">
    <div class="head">
      <div>
        <h2 id="project-events-title">项目事件</h2>
        <p class="hint">状态、重要程度、截止日期、标记与投入保障的变更记录。</p>
      </div>

      <label class="filter">
        <span>事件类型</span>
        <select v-model="eventType">
          <option value="">全部</option>
          <option v-for="option in PROJECT_EVENT_OPTIONS" :key="option.value" :value="option.value">
            {{ option.label }}
          </option>
        </select>
      </label>
    </div>

    <p v-if="error" class="error" role="alert">{{ error }}</p>
    <p v-if="!loading && items.length === 0" class="empty">暂无事件记录。</p>

    <ol v-if="items.length > 0" class="timeline">
      <li v-for="item in items" :key="item.id" class="event">
        <span class="dot" aria-hidden="true"/>
        <div class="event-body">
          <div class="event-head">
            <strong>{{ PROJECT_EVENT_LABELS[item.event_type] }}</strong>
            <time>{{ formatDateTime(item.occurred_at) }}</time>
          </div>
          <p v-if="eventSummary(item)" class="event-detail">{{ eventSummary(item) }}</p>
        </div>
      </li>
    </ol>

    <button
      v-if="items.length < total"
      class="ghost-btn"
      :disabled="loading"
      type="button"
      @click="loadMore"
    >
      {{ loading ? "加载中…" : "加载更多" }}
    </button>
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

.head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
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

.filter {
  display: flex;
  flex-shrink: 0;
  flex-direction: column;
  gap: 4px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.filter select {
  min-height: 32px;
  padding: 0 8px;
  border: 1px solid var(--line-strong);
  border-radius: 8px;
  background: var(--surface);
  color: var(--ink-1);
  font: inherit;
}

.error {
  padding: 9px 12px;
  margin: 0 0 12px;
  border-radius: 8px;
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.timeline {
  padding: 0;
  margin: 0 0 12px;
  list-style: none;
}

.event {
  position: relative;
  display: flex;
  gap: 12px;
  padding-bottom: 14px;
}

.event::before {
  position: absolute;
  top: 14px;
  bottom: 0;
  left: 4px;
  width: 1px;
  content: "";
  background: var(--line);
}

.event:last-child::before {
  display: none;
}

.dot {
  flex-shrink: 0;
  width: 9px;
  height: 9px;
  margin-top: 4px;
  border-radius: 50%;
  background: var(--brand);
}

.event-body {
  min-width: 0;
}

.event-head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 8px;
}

.event-head strong {
  font-size: 13px;
}

.event-head time {
  color: var(--ink-3);
  font-size: 11.5px;
}

.event-detail {
  margin: 4px 0 0;
  overflow-wrap: anywhere;
  color: var(--ink-3);
  font-size: 11.5px;
}

.ghost-btn {
  min-height: 32px;
  padding: 0 12px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  background: var(--surface);
  color: var(--ink-2);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.ghost-btn:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}
</style>
