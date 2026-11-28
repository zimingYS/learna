<script setup lang="ts">
import type {MasteryAssessmentItem} from "../../api/mastery";
import {
  disagreementLabel,
  formatAssessedAt,
  levelLabel,
  methodLabel,
} from "../../views/mastery/mastery-rules";
import LevelBadge from "./LevelBadge.vue";

defineProps<{items: MasteryAssessmentItem[]; loading: boolean}>();
</script>

<template>
  <section class="history">
    <header class="history-head">
      <h3>评价历史</h3>
      <p>只追加不覆盖：每次自评与确认都留一条，最新的排在最上面。</p>
    </header>

    <p v-if="loading" class="history-state">加载中…</p>
    <p v-else-if="items.length === 0" class="history-state">
      还没有评价记录。第一次自评会成为当前认定等级。
    </p>

    <ol v-else class="history-list">
      <li
        v-for="item in items"
        :key="item.id"
        class="history-item"
        :class="{'history-item--pending': item.confirmed_at === null}"
      >
        <div class="history-line">
          <time :datetime="item.assessed_at">{{ formatAssessedAt(item.assessed_at) }}</time>

          <span class="history-method">{{ methodLabel(item.assessment_method) }}</span>

          <span v-if="item.confirmed_at === null" class="history-pending">待确认</span>

          <span class="history-levels">
            <span class="level-cell">
              <em>自评</em>
              <LevelBadge :level="item.self_level"/>
            </span>
            <span class="level-cell">
              <em>系统</em>
              <LevelBadge :level="item.system_level"/>
            </span>
            <span class="level-cell">
              <em>认定</em>
              <LevelBadge :level="item.recognized_level"/>
            </span>
          </span>
        </div>

        <p v-if="item.assessment_reason" class="history-reason">{{ item.assessment_reason }}</p>

        <p class="history-disagreement">
          {{ disagreementLabel(item.disagreement_status) }}
          <span v-if="item.system_level !== null">
            （系统评价 {{ levelLabel(item.system_level) }}）
          </span>
        </p>

        <ul v-if="item.evidence.length > 0" class="history-evidence">
          <li v-for="evidence in item.evidence" :key="evidence.id">
            <span class="evidence-type">{{ evidence.evidence_type }}</span>
            {{ evidence.title ?? evidence.description ?? "（无标题证据）" }}
          </li>
        </ul>
      </li>
    </ol>
  </section>
</template>

<style scoped>
.history-head h3 {
  margin: 0;
  color: var(--ink-1);
  font-size: 14px;
  font-weight: 700;
}

.history-head p {
  margin: 4px 0 0;
  color: var(--ink-3);
  font-size: 12px;
}

.history-state {
  margin: 16px 0 0;
  color: var(--ink-3);
  font-size: 13px;
}

.history-list {
  display: grid;
  gap: 10px;
  margin: 14px 0 0;
  padding: 0;
  list-style: none;
}

.history-item {
  padding: 12px 14px;

  border: 1px solid var(--line);
  border-radius: var(--radius-md);

  background: var(--surface-muted);
}

.history-item--pending {
  border-style: dashed;
  border-color: var(--line-strong);
}

.history-line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 9px;

  color: var(--ink-3);
  font-size: 12px;
}

.history-method {
  padding: 1px 8px;

  border-radius: var(--radius-pill);

  background: var(--slate-soft);
  color: var(--ink-2);
}

.history-pending {
  padding: 1px 8px;

  border-radius: var(--radius-pill);

  background: var(--amber-soft);
  color: #8a5f08;
}

.history-levels {
  display: inline-flex;
  gap: 10px;
  margin-left: auto;
}

.level-cell {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.level-cell em {
  font-style: normal;
  color: var(--ink-4);
}

.history-reason {
  margin: 9px 0 0;

  color: var(--ink-2);
  font-size: 13px;
  line-height: 1.65;

  white-space: pre-wrap;
}

.history-disagreement {
  margin: 6px 0 0;

  color: var(--ink-3);
  font-size: 12px;
}

.history-evidence {
  margin: 8px 0 0;
  padding-left: 16px;

  color: var(--ink-3);
  font-size: 12px;
}

.evidence-type {
  margin-right: 6px;
  padding: 1px 6px;

  border-radius: 4px;

  background: var(--slate-soft);
}
</style>
