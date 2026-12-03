<script setup lang="ts">
import {computed} from "vue";
import type {MasteryAssessmentItem} from "../../api/mastery";
import {
  adequacyLabel,
  adequacyTone,
  confidenceLabel,
  disagreementLabel,
  formatAssessedAt,
  levelLabel,
  methodLabel,
} from "../../views/mastery/mastery-rules";
import LevelBadge from "./LevelBadge.vue";

const props = defineProps<{items: MasteryAssessmentItem[]; loading: boolean}>();

const emit = defineEmits<{
  confirm: [id: string];
  reject: [id: string];
}>();

const hasPending = computed(() =>
  props.items.some((item) => item.confirmed_at === null && item.rejected_at === null),
);
</script>

<template>
  <details class="history" :open="hasPending">
    <summary class="history-head">
      <div>
        <h3>评价历史 <span class="history-count">{{ items.length }}</span></h3>
        <p>只追加不覆盖：每次自评、系统评价、AI 建议与确认/拒绝都留一条，最新的排在最上面。</p>
      </div>
      <span class="history-toggle">{{ hasPending ? "有草案待确认" : "展开 / 收起" }}</span>
    </summary>

    <p v-if="loading" class="history-state">加载中…</p>
    <p v-else-if="items.length === 0" class="history-state">
      还没有评价记录。第一次自评会成为当前认定等级。
    </p>

    <ol v-else class="history-list">
      <li
        v-for="item in items"
        :key="item.id"
        class="history-item"
        :class="{
          'history-item--pending': item.confirmed_at === null && item.rejected_at === null,
          'history-item--rejected': item.rejected_at !== null,
        }"
      >
        <div class="history-line">
          <time :datetime="item.assessed_at">{{ formatAssessedAt(item.assessed_at) }}</time>

          <span class="history-method">{{ methodLabel(item.assessment_method) }}</span>

          <span
            v-if="item.confirmed_at === null && item.rejected_at === null"
            class="history-pending"
          >
            待确认
          </span>
          <span v-if="item.rejected_at !== null" class="history-rejected">已拒绝</span>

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

        <!-- AI 建议显示可信度 -->
        <p v-if="item.confidence !== null" class="history-confidence">
          AI 可信度 {{ confidenceLabel(item.confidence) }}
        </p>

        <!-- 证据充分程度徽标 + 证据摘要 -->
        <p v-if="item.evidence_adequacy !== null" class="history-adequacy">
          <span
            class="adequacy-badge"
            :class="`adequacy-badge--${adequacyTone(item.evidence_adequacy)}`"
          >
            {{ adequacyLabel(item.evidence_adequacy) }}
          </span>
          <span v-if="item.evidence_summary" class="adequacy-summary">
            {{ item.evidence_summary }}
          </span>
        </p>

        <p v-if="item.assessment_reason" class="history-reason">{{ item.assessment_reason }}</p>

        <p class="history-disagreement">
          {{ disagreementLabel(item.disagreement_status) }}
          <span v-if="item.system_level !== null">
            （系统评价 {{ levelLabel(item.system_level) }}）
          </span>
        </p>

        <!-- 已拒绝：展示拒绝理由 -->
        <p v-if="item.reject_reason" class="history-reject-reason">
          拒绝理由：{{ item.reject_reason }}
        </p>

        <!-- 待确认的建议行：确认 / 拒绝 -->
        <div
          v-if="item.confirmed_at === null && item.rejected_at === null"
          class="history-actions"
        >
          <button class="action-btn action-btn--confirm" type="button" @click="emit('confirm', item.id)">
            确认并更新认定
          </button>
          <button class="action-btn action-btn--reject" type="button" @click="emit('reject', item.id)">
            拒绝
          </button>
        </div>

        <ul v-if="item.evidence.length > 0" class="history-evidence">
          <li v-for="evidence in item.evidence" :key="evidence.id">
            <span class="evidence-type">{{ evidence.evidence_type }}</span>
            {{ evidence.title ?? evidence.description ?? "（无标题证据）" }}
          </li>
        </ul>
      </li>
    </ol>
  </details>
</template>

<style scoped>
.history {
  padding: 16px 18px;
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  background: var(--surface);
}

.history > summary {
  cursor: pointer;
  list-style: none;
}

.history > summary::-webkit-details-marker {
  display: none;
}

.history-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.history-count {
  margin-left: 5px;
  color: var(--ink-4);
  font-size: 11px;
  font-weight: 600;
}

.history-toggle {
  flex-shrink: 0;
  color: var(--brand-strong);
  font-size: 11px;
  font-weight: 600;
}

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

.history-item--rejected {
  opacity: 0.72;
  border-color: var(--line);
}

.history-rejected {
  padding: 1px 8px;

  border-radius: var(--radius-pill);

  background: var(--rose-soft);
  color: var(--rose-ink);
}

.history-confidence {
  margin: 6px 0 0;

  color: var(--ink-3);
  font-size: 12px;
}

.history-adequacy {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;

  margin: 6px 0 0;
}

.adequacy-badge {
  padding: 1px 8px;

  border-radius: var(--radius-pill);

  font-size: 11.5px;
  font-weight: 600;
}

.adequacy-badge--success {
  background: var(--green-soft, #e5f6ec);
  color: var(--green-ink);
}

.adequacy-badge--primary {
  background: var(--brand-soft);
  color: var(--brand-strong);
}

.adequacy-badge--warning {
  background: var(--amber-soft);
  color: var(--amber-ink);
}

.adequacy-badge--neutral {
  background: var(--slate-soft);
  color: var(--ink-3);
}

.adequacy-summary {
  color: var(--ink-3);
  font-size: 12px;
  line-height: 1.5;
}

.history-reject-reason {
  margin: 6px 0 0;

  color: var(--ink-3);
  font-size: 12px;
  font-style: italic;
}

.history-actions {
  display: flex;
  gap: 8px;

  margin: 10px 0 0;
}

.action-btn {
  padding: 5px 14px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);

  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.18s var(--ease), border-color 0.18s var(--ease);
}

.action-btn--confirm {
  border-color: var(--brand);
  background: var(--brand);
  color: #fff;
}

.action-btn--confirm:hover {
  background: var(--brand-strong);
}

.action-btn--reject {
  background: var(--surface-muted);
  color: var(--ink-2);
}

.action-btn--reject:hover {
  border-color: var(--line-strong);
  background: var(--surface);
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
  color: var(--amber-ink);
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
