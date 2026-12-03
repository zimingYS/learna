<script setup lang="ts">
import {formatMinutes} from "../../../sessions/session-rules";

defineProps<{
  metrics: {
    taskDone: number;
    taskTotal: number;
    contentTotal: number;
    totalMinutes: number;
    pendingReviews: number;
    artifactTotal: number;
  };
  theoryEnabled: boolean;
  practiceEnabled: boolean;
  loading: boolean;
}>();
</script>

<template>
  <section class="progress-summary" aria-labelledby="progress-summary-title">
    <div class="section-head">
      <h2 id="progress-summary-title">项目进展</h2>
      <span>近 30 天 · 真实数据</span>
    </div>

    <p v-if="loading" class="state">正在整理项目进展…</p>

    <div v-else class="metric-grid">
      <article class="metric-card">
        <span class="metric-label">规划推进</span>
        <strong v-if="metrics.taskTotal > 0">{{ metrics.taskDone }} / {{ metrics.taskTotal }}</strong>
        <strong v-else class="metric-empty">尚未建立任务</strong>
        <p>完成任务数</p>
      </article>

      <article v-if="theoryEnabled" class="metric-card">
        <span class="metric-label">学习内容</span>
        <strong>{{ metrics.contentTotal }}</strong>
        <p>项目关联内容</p>
      </article>

      <article class="metric-card">
        <span class="metric-label">学习投入</span>
        <strong>{{ formatMinutes(metrics.totalMinutes) }}</strong>
        <p>主要项目累计时长</p>
      </article>

      <article v-if="theoryEnabled" class="metric-card">
        <span class="metric-label">待复习</span>
        <strong>{{ metrics.pendingReviews }}</strong>
        <p>今日到期与逾期</p>
      </article>

      <article v-if="practiceEnabled" class="metric-card">
        <span class="metric-label">实践成果</span>
        <strong>{{ metrics.artifactTotal }}</strong>
        <p>已登记成果</p>
      </article>
    </div>

  </section>
</template>

<style scoped>
.progress-summary {
  padding: 18px 20px;


  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
}

.section-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 680;
}

.section-head span {
  color: var(--ink-4);
  font-size: 11.5px;
}

.metric-grid {
  display: grid;
  gap: 10px;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
}

.metric-card {
  padding: 13px 14px;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.metric-label {
  color: var(--ink-4);
  font-size: 11.5px;
}

.metric-card strong {
  display: block;
  margin: 7px 0 5px;
  color: var(--ink-1);
  font-size: 23px;
  font-weight: 720;
  letter-spacing: -0.4px;
  overflow-wrap: anywhere;
}

.metric-card strong.metric-empty {
  font-size: 13px;
  font-weight: 650;
}

.metric-card p {
  margin: 0;
  color: var(--ink-3);
  font-size: 11px;
  line-height: 1.5;
}

.state {
  margin: 10px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}
</style>
