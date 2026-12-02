<script setup lang="ts">
import {onMounted, ref, watch} from "vue";
import {describeError} from "../../api/http";
import {
  fetchWrongQuestions,
  updateWrongQuestion,
  type WrongQuestion,
  type WrongQuestionStatus,
} from "../../api/question";
import StatusPill from "../ui/StatusPill.vue";

const props = defineProps<{refreshKey: number; projectId?: string}>();

const items = ref<WrongQuestion[]>([]);
const loading = ref(false);
const error = ref("");
const busyId = ref("");

onMounted(load);
watch(() => [props.refreshKey, props.projectId], load);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchWrongQuestions({
      page: 1,
      page_size: 50,
      status: "all",
      project_id: props.projectId || undefined,
    });
    items.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

async function setStatus(item: WrongQuestion, status: WrongQuestionStatus): Promise<void> {
  if (busyId.value !== "") return;
  busyId.value = item.id;
  error.value = "";
  try {
    const updated = await updateWrongQuestion(item.id, status);
    items.value = items.value.map((current) => (current.id === updated.id ? updated : current));
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    busyId.value = "";
  }
}

function statusLabel(status: WrongQuestionStatus): string {
  if (status === "active") return "待重练";
  if (status === "mastered") return "已掌握";
  return "已忽略";
}

function statusTone(status: WrongQuestionStatus): "neutral" | "warning" | "success" {
  if (status === "active") return "warning";
  if (status === "mastered") return "success";
  return "neutral";
}
</script>

<template>
  <section class="wrong-panel">
    <header class="panel-head">
      <div>
        <h2>错题本</h2>
        <p v-if="props.projectId">
          仅显示当前项目的错题。答错自动收录；答对只累加连续正确，不自动清除。是否已掌握由你决定。
        </p>
        <p v-else>答错自动收录；答对只累加连续正确，不自动清除。是否已掌握由你决定。</p>
      </div>
      <button class="pf-btn pf-btn--ghost" type="button" :disabled="loading" @click="load">刷新</button>
    </header>

    <p v-if="error" class="pf-error" role="alert">{{ error }}</p>
    <p v-if="loading" class="panel-state">加载中…</p>
    <p v-else-if="items.length === 0" class="panel-state">
      {{ props.projectId ? "当前项目暂无错题。在该项目中练习答错后会自动收录。" : "暂无错题。练习答错后会自动出现在这里。" }}
    </p>

    <ul v-else class="wrong-list">
      <li v-for="item in items" :key="item.id" class="wrong-item">
        <div class="wrong-main">
          <div class="wrong-top">
            <span class="wrong-stem">{{ item.stem }}</span>
            <StatusPill :label="statusLabel(item.status)" :tone="statusTone(item.status)" />
          </div>
          <div class="wrong-meta">
            <span>答错 {{ item.wrong_count }} 次</span>
            <span>连续答对 {{ item.consecutive_correct }} 次</span>
            <span v-if="item.last_wrong_at">最近答错 {{ new Date(item.last_wrong_at).toLocaleDateString("zh-CN") }}</span>
          </div>
        </div>

        <div class="wrong-actions">
          <button
            v-if="item.status === 'active'"
            class="pf-btn pf-btn--ghost"
            type="button"
            @click="setStatus(item, 'mastered')"
          >
            标记已掌握
          </button>
          <button
            v-if="item.status === 'active'"
            class="pf-btn pf-btn--ghost"
            type="button"
            @click="setStatus(item, 'ignored')"
          >
            忽略
          </button>
          <button
            v-if="item.status !== 'active'"
            class="pf-btn pf-btn--ghost"
            type="button"
            @click="setStatus(item, 'active')"
          >
            恢复重练
          </button>
        </div>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.wrong-panel {
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--line);
}

.panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 650;
}

.panel-head p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.6;
}

.panel-state {
  margin: 0;
  padding: 24px 0 8px;
  color: var(--ink-3);
  font-size: 12.5px;
  text-align: center;
}

.wrong-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 14px 0 0;
  padding: 0;
  list-style: none;
}

.wrong-item {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.wrong-main {
  min-width: 0;
}

.wrong-top {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}

.wrong-stem {
  color: var(--ink-1);
  font-size: 13px;
  font-weight: 600;
  line-height: 1.55;
}

.wrong-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 14px;
  margin-top: 6px;
  color: var(--ink-4);
  font-size: 11.5px;
}

.wrong-actions {
  display: flex;
  flex-shrink: 0;
  flex-wrap: wrap;
  gap: 6px;
}
</style>
