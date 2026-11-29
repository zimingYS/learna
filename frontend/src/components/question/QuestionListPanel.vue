<script setup lang="ts">
import type {QuestionReviewStatus, QuestionSummary} from "../../api/question";
import StatusPill from "../ui/StatusPill.vue";
import {
  formatAccuracy,
  QUESTION_TYPE_LABELS,
  REVIEW_STATUS_LABELS,
  REVIEW_STATUS_TONES,
} from "../../views/question/question-rules";

defineProps<{
  items: QuestionSummary[];
  total: number;
  loading: boolean;
  selectedId: string | null;
}>();

const emit = defineEmits<{select: [id: string]; create: []}>();

function statusTone(status: QuestionReviewStatus): "neutral" | "primary" | "success" | "warning" | "danger" {
  return REVIEW_STATUS_TONES[status] as "neutral" | "primary" | "success" | "warning" | "danger";
}
</script>

<template>
  <section class="panel list-panel">
    <header class="panel-head">
      <div>
        <h2>题库</h2>
        <p>{{ total }} 道题</p>
      </div>
      <button class="pf-btn pf-btn--primary" type="button" @click="emit('create')">新建题目</button>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <p v-else-if="items.length === 0" class="panel-state">
      暂无题目。点击「新建题目」录入第一道客观题。
    </p>

    <ul v-else class="item-list">
      <li v-for="item in items" :key="item.id">
        <button
          class="item-card"
          :class="{'item-card--active': item.id === selectedId}"
          type="button"
          @click="emit('select', item.id)"
        >
          <div class="item-top">
            <span class="item-stem">{{ item.stem }}</span>
            <StatusPill
              :label="REVIEW_STATUS_LABELS[item.review_status]"
              :tone="statusTone(item.review_status)"
            />
          </div>
          <div class="item-meta">
            <span class="item-tag">{{ QUESTION_TYPE_LABELS[item.question_type] }}</span>
            <span class="item-tag">v{{ item.version_no }}</span>
            <span v-if="item.difficulty !== null" class="item-tag">难度 {{ item.difficulty }}</span>
            <span v-if="item.archived_at !== null" class="item-tag">已归档</span>
          </div>
          <div class="item-bottom">
            <span>{{ item.knowledge_points.length }} 个知识点</span>
            <span>正确率 {{ formatAccuracy(item.attempt_count, item.correct_count) }}</span>
          </div>
        </button>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.panel {
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 18px 20px;
  border-bottom: 1px solid var(--line);
}

.panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 650;
}

.panel-head p {
  margin: 4px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.panel-state {
  margin: 0;
  padding: 28px 20px;
  color: var(--ink-3);
  font-size: 13px;
  text-align: center;
}

.item-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 640px;
  margin: 0;
  padding: 12px;
  overflow-y: auto;
  list-style: none;
}

.item-card {
  display: block;
  width: 100%;
  padding: 14px;
  border: 1px solid transparent;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  text-align: left;
  cursor: pointer;
  transition: border-color 0.18s var(--ease), background-color 0.18s var(--ease);
}

.item-card:hover {
  border-color: var(--line-strong);
}

.item-card--active {
  border-color: var(--brand);
  background: var(--brand-soft);
}

.item-top {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.item-stem {
  display: -webkit-box;
  overflow: hidden;
  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 600;
  line-height: 1.55;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
}

.item-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}

.item-tag {
  padding: 2px 7px;
  border-radius: 999px;
  background: var(--surface);
  color: var(--ink-3);
  font-size: 11.5px;
}

.item-bottom {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  margin-top: 8px;
  color: var(--ink-4);
  font-size: 11.5px;
}
</style>
