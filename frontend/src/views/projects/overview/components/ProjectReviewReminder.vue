<script setup lang="ts">
import {RouterLink} from "vue-router";

defineProps<{
  projectId: string;
  dueToday: number;
  overdue: number;
  weak: number;
  loading: boolean;
}>();
</script>

<template>
  <section class="review-card" aria-labelledby="review-reminder-title">
    <div class="section-head">
      <h2 id="review-reminder-title">学习提醒</h2>
      <RouterLink :to="`/projects/${projectId}/reviews`">查看复习 →</RouterLink>
    </div>

    <p v-if="loading" class="state">正在读取复习提醒…</p>
    <ul v-else class="reminder-list">
      <li>
        <span>逾期复习</span>
        <strong :class="{'is-warning': overdue > 0}">{{ overdue }} 项</strong>
      </li>
      <li>
        <span>今日到期</span>
        <strong>{{ dueToday }} 项</strong>
      </li>
      <li>
        <RouterLink :to="`/projects/${projectId}/mastery`">
          <span>薄弱内容</span>
          <strong>{{ weak }} 项</strong>
        </RouterLink>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.review-card {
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
  gap: 10px;
}

.section-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 680;
}

.section-head a {
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 600;
  text-decoration: none;
}

.reminder-list {
  display: flex;
  flex-direction: column;
  gap: 9px;
  margin: 12px 0 0;
  padding: 0;
  list-style: none;
}

.state {
  margin: 10px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.reminder-list li {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  color: var(--ink-3);
  font-size: 12.5px;
}

.reminder-list a {
  display: flex;
  width: 100%;
  align-items: baseline;
  justify-content: space-between;
  color: inherit;
  text-decoration: none;
}

.reminder-list strong {
  color: var(--ink-1);
  font-size: 15px;
  font-weight: 700;
}

.reminder-list strong.is-warning {
  color: var(--rose-ink);
}
</style>
