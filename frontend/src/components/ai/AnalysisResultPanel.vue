<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";

import type {AiAnalysisResult, AiAnalysisType, AiLevel} from "../../api/ai";
import {ANALYSIS_TYPE_OPTIONS} from "../../stores/ai";

const props = defineProps<{ result: AiAnalysisResult }>();

const LEVEL_LABELS: Record<AiLevel, string> = {
  high: "高",
  medium: "中",
  low: "低",
};

const TYPE_LABELS = Object.fromEntries(
  ANALYSIS_TYPE_OPTIONS.map((option) => [option.value, option.label]),
) as Record<AiAnalysisType, string>;

const periodLabel = computed(() => `最近 ${props.result.context.period_days} 天`);

const contextItems = computed(() => [
  {label: "学习活动", value: `${props.result.context.session_count} 条`},
  {label: "累计时长", value: `${props.result.context.total_minutes} 分钟`},
  {label: "学习内容", value: `${props.result.context.content_count} 个`},
  {label: "学习证据", value: `${props.result.context.evidence_count} 条`},
  {label: "相关任务", value: `${props.result.context.task_count} 个`},
]);

function formatDateTime(iso: string): string {
  const date = new Date(iso);

  if (Number.isNaN(date.getTime())) {
    return "";
  }

  const pad = (value: number) => String(value).padStart(2, "0");

  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}
</script>

<template>
  <div class="result-stack">
    <article class="result-card">
      <header class="result-head">
        <div class="head-main">
          <p class="result-kicker">
            {{ periodLabel }} · {{ TYPE_LABELS[result.analysis_type] }}
          </p>
          <h2 class="result-headline">{{ result.headline }}</h2>
        </div>

        <span class="model-chip">{{ result.model }}</span>
      </header>

      <ul class="context-strip">
        <li v-for="item in contextItems" :key="item.label">
          <span class="ctx-label">{{ item.label }}</span>
          <strong class="ctx-value">{{ item.value }}</strong>
        </li>
      </ul>

      <p v-if="result.context.truncated" class="note note--amber">
        数据量超过单次分析上限，本次只分析了最近的一部分记录，结论可能不完整。
      </p>

      <p v-if="result.data_note" class="note">{{ result.data_note }}</p>

      <section v-if="result.findings.length > 0" class="block">
        <h3 class="block-title">观察</h3>

        <ul class="item-list">
          <li v-for="(item, index) in result.findings" :key="`f-${index}`" class="item">
            <p class="item-title">{{ item.title }}</p>
            <p class="item-detail">{{ item.detail }}</p>

            <ul v-if="item.evidence.length > 0" class="evidence-list">
              <li v-for="(evidence, i) in item.evidence" :key="`fe-${i}`">{{ evidence }}</li>
            </ul>
          </li>
        </ul>
      </section>

      <section v-if="result.problems.length > 0" class="block">
        <h3 class="block-title">问题与困难</h3>

        <ul class="item-list">
          <li v-for="(item, index) in result.problems" :key="`p-${index}`" class="item">
            <div class="item-head">
              <p class="item-title">{{ item.title }}</p>
              <span class="level-chip" :class="`level-${item.severity}`">
                严重度 {{ LEVEL_LABELS[item.severity] }}
              </span>
            </div>

            <p class="item-detail">{{ item.detail }}</p>

            <ul v-if="item.evidence.length > 0" class="evidence-list">
              <li v-for="(evidence, i) in item.evidence" :key="`pe-${i}`">{{ evidence }}</li>
            </ul>
          </li>
        </ul>
      </section>

      <section v-if="result.suggestions.length > 0" class="block">
        <h3 class="block-title">建议</h3>

        <ul class="item-list">
          <li v-for="(item, index) in result.suggestions" :key="`s-${index}`" class="item">
            <div class="item-head">
              <p class="item-title">{{ item.action }}</p>
              <span class="level-chip" :class="`level-${item.priority}`">
                优先级 {{ LEVEL_LABELS[item.priority] }}
              </span>
            </div>

            <p class="item-detail">{{ item.rationale }}</p>

            <p v-if="item.related" class="item-related">关联：{{ item.related }}</p>
          </li>
        </ul>

        <div class="result-links">
          <RouterLink class="confirm-entry" to="/sessions">
            去「学习活动」手动记录这条建议的落实
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
              <path d="M5 12h14M13 6l6 6-6 6"/>
            </svg>
          </RouterLink>
          <RouterLink class="confirm-entry confirm-entry--secondary" to="/proposals">
            需要调整计划？去提案中心
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
              <path d="M5 12h14M13 6l6 6-6 6"/>
            </svg>
          </RouterLink>
        </div>
      </section>

      <footer class="result-foot">
        <p>
          以上由 {{ result.model }} 生成于 {{ formatDateTime(result.generated_at) }}。
          AI 结论仅作参考，<strong>不会写入或修改你的任何学习数据</strong>；
          是否采纳由你决定，需要留存的请自行记入学习活动。
        </p>
      </footer>
    </article>
  </div>
</template>

<style scoped>
.result-stack {
  display: flex;
  flex-direction: column;
  gap: 16px;

  min-width: 0;
}

.result-card {
  padding: 22px 24px;

  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.result-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.head-main {
  min-width: 0;
}

.result-kicker {
  margin: 0;

  color: var(--ink-4);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.2px;
}

.result-headline {
  margin: 6px 0 0;

  color: var(--ink-1);
  font-size: 20px;
  font-weight: 700;
  line-height: 1.45;
  letter-spacing: -0.2px;
}

.model-chip {
  flex-shrink: 0;

  padding: 4px 10px;

  border-radius: var(--radius-pill);

  background: var(--brand-soft);
  color: var(--brand);

  font-size: 11.5px;
  font-weight: 600;
  white-space: nowrap;
}

.context-strip {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;

  padding: 0;
  margin: 16px 0 0;

  list-style: none;
}

.context-strip li {
  display: flex;
  align-items: baseline;
  gap: 6px;

  padding: 6px 11px;

  border-radius: var(--radius-pill);

  background: var(--surface-muted);
}

.ctx-label {
  color: var(--ink-4);
  font-size: 11.5px;
}

.ctx-value {
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 650;
}

.note {
  padding: 10px 13px;
  margin: 14px 0 0;

  border-radius: var(--radius-sm);

  background: var(--surface-sunken);
  color: var(--ink-3);

  font-size: 12.5px;
  line-height: 1.65;
}

.note--amber {
  background: var(--amber-soft);
  color: #96650a;
}

.block {
  margin-top: 22px;
}

.block-title {
  margin: 0 0 10px;

  color: var(--ink-2);
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.2px;
}

.item-list {
  display: flex;
  flex-direction: column;
  gap: 10px;

  padding: 0;
  margin: 0;

  list-style: none;
}

.item {
  padding: 13px 15px;

  border: 1px solid var(--line);
  border-radius: var(--radius-md);

  background: var(--surface);
}

.item-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.item-title {
  margin: 0;

  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 650;
  line-height: 1.5;
}

.item-detail {
  margin: 6px 0 0;

  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.item-related {
  margin: 8px 0 0;

  color: var(--brand);
  font-size: 12px;
  font-weight: 600;
}

.level-chip {
  flex-shrink: 0;

  padding: 2px 9px;

  border-radius: var(--radius-pill);

  font-size: 11px;
  font-weight: 650;
  white-space: nowrap;
}

.level-high {
  background: var(--rose-soft);
  color: var(--rose);
}

.level-medium {
  background: var(--amber-soft);
  color: var(--amber);
}

.level-low {
  background: var(--slate-soft);
  color: var(--ink-3);
}

.evidence-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;

  padding: 0;
  margin: 9px 0 0;

  list-style: none;
}

.evidence-list li {
  padding: 3px 9px;

  border-radius: var(--radius-pill);

  background: var(--surface-sunken);
  color: var(--ink-3);

  font-size: 11.5px;
  line-height: 1.5;
}

.confirm-entry {
  display: inline-flex;
  align-items: center;
  gap: 6px;

  margin-top: 14px;
  padding: 8px 14px;

  border-radius: var(--radius-pill);

  background: var(--brand-soft);
  color: var(--brand);

  font-size: 12.5px;
  font-weight: 600;
  text-decoration: none;

  transition: background-color 0.18s var(--ease);
}

.confirm-entry:hover {
  background: #e4e7ff;
}

.confirm-entry svg {
  width: 14px;
  height: 14px;
}

.result-foot {
  padding-top: 16px;
  margin-top: 22px;

  border-top: 1px solid var(--line);
}

.result-foot p {
  margin: 0;

  color: var(--ink-4);
  font-size: 11.5px;
  line-height: 1.75;
}

.result-foot strong {
  color: var(--ink-3);
  font-weight: 650;
}

@media (max-width: 768px) {
  .result-card {
    padding: 18px 16px;
  }

  .result-head {
    flex-direction: column;
    gap: 10px;
  }
}
</style>
