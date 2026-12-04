<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {describeError} from "../../api/http";
import {
  createTodo,
  deleteTodo,
  fetchTodos,
  updateTodo,
  type TodoItem,
  type TodoSummary,
  type TodoView,
} from "../../api/todos";
import {businessToday} from "../../lib/business-date";
import LrButton from "./LrButton.vue";
import LrEmptyState from "./LrEmptyState.vue";
import LrInput from "./LrInput.vue";
import LrTabs from "./LrTabs.vue";

const emit = defineEmits<{summary: [value: TodoSummary]}>();

const view = ref<TodoView>("today");
const items = ref<TodoItem[]>([]);
const summary = ref<TodoSummary>({open: 0, today: 0, overdue: 0, done_today: 0});
const title = ref("");
const loading = ref(true);
const error = ref("");
const adding = ref(false);
const busyId = ref("");

const tabs = computed(() => [
  {value: "today", label: "今日", badge: String(summary.value.today)},
  {value: "overdue", label: "逾期", badge: summary.value.overdue > 0 ? String(summary.value.overdue) : ""},
  {value: "all", label: "全部", badge: String(summary.value.open)},
]);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchTodos({
      view: view.value,
      page: 1,
      page_size: 50,
      today: businessToday(),
    });
    items.value = data.items;
    summary.value = data.summary;
    emit("summary", data.summary);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function changeView(value: string): Promise<void> {
  view.value = value as TodoView;
  await load();
}

async function add(): Promise<void> {
  const value = title.value.trim();
  if (!value || adding.value) return;
  adding.value = true;
  error.value = "";
  try {
    // 今日/逾期视图下新建默认今天到期；全部视图视为无日期收件箱
    await createTodo({
      title: value,
      due_date: view.value === "all" ? null : businessToday(),
    });
    title.value = "";
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    adding.value = false;
  }
}

async function toggle(item: TodoItem): Promise<void> {
  if (busyId.value) return;
  busyId.value = item.id;
  error.value = "";
  try {
    await updateTodo(item.id, {status: item.status === "open" ? "done" : "open"});
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    busyId.value = "";
  }
}

async function remove(item: TodoItem): Promise<void> {
  if (busyId.value) return;
  busyId.value = item.id;
  error.value = "";
  try {
    await deleteTodo(item.id);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    busyId.value = "";
  }
}

onMounted(load);
</script>

<template>
  <div class="todo-panel">
    <div class="todo-add">
      <LrInput
        id="todo-quick-title"
        :model-value="title"
        placeholder="添加待办…"
        @update="title = $event"
      />
      <LrButton variant="primary" size="sm" :loading="adding" @click="add">添加</LrButton>
    </div>

    <p v-if="error" class="todo-error" role="alert">{{ error }}</p>

    <LrTabs :tabs="tabs" :model-value="view" aria-label="待办筛选" @update="changeView"/>

    <p v-if="loading" class="lr-caption todo-loading">正在读取待办…</p>
    <ul v-else-if="items.length > 0" class="todo-list">
      <li v-for="item in items" :key="item.id" :class="{'is-done': item.status === 'done'}">
        <button
          type="button"
          :class="['todo-check', {'is-checked': item.status === 'done'}]"
          :aria-label="item.status === 'done' ? '标记未完成' : '标记完成'"
          :disabled="busyId === item.id"
          @click="toggle(item)"
        />
        <div class="todo-copy">
          <span class="todo-title">{{ item.title }}</span>
          <span v-if="item.note" class="todo-note">{{ item.note }}</span>
          <span class="todo-meta">
            {{ item.due_date || "无日期" }} · {{ item.status === "done" ? "已完成" : "未完成" }}
            <template v-if="item.project_id"> · 已关联项目</template>
          </span>
        </div>
        <button type="button" class="todo-remove" :disabled="busyId === item.id" @click="remove(item)">
          删除
        </button>
      </li>
    </ul>
    <LrEmptyState
      v-else
      :title="view === 'overdue' ? '没有逾期待办' : '暂无待办'"
      description="添加一条待办，勾选即完成。"
      compact
    />
  </div>
</template>

<style scoped>
.todo-panel {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 12px;
}

.todo-add {
  display: flex;
  align-items: flex-end;
  gap: 8px;
}

.todo-add :deep(.lr-field) {
  flex: 1;
}

.todo-error {
  margin: 0;
  color: var(--lr-danger);
  font-size: var(--lr-text-xs);
}

.todo-loading {
  margin: 4px 0;
}

.todo-list {
  display: flex;
  flex-direction: column;
  gap: 0;
  padding: 0;
  margin: 0;
  list-style: none;
}

.todo-list li {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 9px 0;
  border-bottom: 1px solid var(--lr-border-soft);
}

.todo-list li:last-child {
  border-bottom: 0;
}

.todo-check {
  width: 17px;
  height: 17px;
  flex-shrink: 0;
  margin-top: 2px;
  border: 1.5px solid var(--lr-border);
  border-radius: 5px;
  background: var(--lr-surface);
  cursor: pointer;
}

.todo-check.is-checked {
  border-color: var(--lr-brand);
  background: var(--lr-brand);
}

.todo-check.is-checked::after {
  display: block;
  width: 8px;
  height: 4px;
  margin: 3px auto 0;
  border-bottom: 1.5px solid var(--lr-on-accent);
  border-left: 1.5px solid var(--lr-on-accent);
  content: "";
  transform: rotate(-45deg);
}

.todo-copy {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 1px;
}

.todo-title {
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
  word-break: break-word;
}

.todo-list li.is-done .todo-title {
  color: var(--lr-ink-tertiary);
  text-decoration: line-through;
}

.todo-note {
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
  word-break: break-word;
}

.todo-meta {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.todo-remove {
  flex-shrink: 0;
  padding: 2px 4px;
  border: 0;
  background: transparent;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
  cursor: pointer;
}

.todo-remove:hover:not(:disabled) {
  color: var(--lr-danger);
}
</style>
