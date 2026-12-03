<script setup lang="ts">
import {RouterLink} from "vue-router";
import type {SessionItem} from "../../../api/sessions";
import {ACTIVITY_TYPE_LABELS, formatMinutes, formatTimeRange} from "../../sessions/session-rules";

defineProps<{
  sessions: SessionItem[];
  loading: boolean;
}>();

function sessionTitle(session: SessionItem): string {
  return session.title?.trim() || ACTIVITY_TYPE_LABELS[session.activity_type];
}
</script>

<template>
  <section class="panel activity-panel">
    <header class="panel-head">
      <div class="panel-title">
        <span class="panel-icon panel-icon--violet">
          <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
               stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
            <circle cx="12" cy="12" r="9"/>
            <path d="M12 7v5l3 2"/>
          </svg>
        </span>
        <h2>近期活动</h2>
      </div>
      <RouterLink class="panel-link" to="/sessions">查看全部 →</RouterLink>
    </header>

    <div v-if="loading" class="skeleton-list">
      <span v-for="index in 3" :key="index" class="skeleton-row"/>
    </div>

    <ul v-else-if="sessions.length > 0" class="activity-list">
      <li v-for="session in sessions" :key="session.id" class="activity-row">
        <span :class="['activity-icon', `activity-icon--${session.activity_type}`]" aria-hidden="true">
          <svg fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"
               stroke-width="1.8" viewBox="0 0 24 24">
            <path d="m5 12 4 4 10-10"/>
          </svg>
        </span>
        <div class="activity-body">
          <p class="activity-title">{{ sessionTitle(session) }}</p>
          <p class="activity-meta">
            {{ ACTIVITY_TYPE_LABELS[session.activity_type] }}
            <span aria-hidden="true">·</span>
            {{ formatMinutes(session.duration_minutes) }}
            <span aria-hidden="true">·</span>
            {{ formatTimeRange(session.started_at, session.ended_at) }}
          </p>
        </div>
      </li>
    </ul>

    <div v-else-if="!loading" class="panel-empty">
      <p>还没有学习活动。</p>
      <RouterLink class="empty-btn" to="/sessions">记一次活动</RouterLink>
    </div>
  </section>
</template>

<style scoped>
.panel {
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.panel-head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
}

.panel-title {
  display: flex;
  align-items: center;
  gap: 9px;
}

.panel-title h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 680;
}

.panel-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border-radius: 9px;
}

.panel-icon svg {
  width: 17px;
  height: 17px;
}

.panel-icon--violet {
  background: var(--violet-soft);
  color: var(--violet-ink);
}

.panel-link {
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 600;
  text-decoration: none;
}

.skeleton-list {
  display: grid;
  gap: 8px;
  margin-top: 12px;
}

.skeleton-row {
  height: 34px;
  border-radius: var(--radius-control);
  background: var(--surface-muted);
}

.activity-list {
  display: flex;
  flex-direction: column;
  padding: 0;
  margin: 12px 0 0;
  list-style: none;
}

.activity-row {
  display: flex;
  gap: 10px;
  padding: 9px 0;
  border-bottom: 1px solid var(--line);
}

.activity-row:last-child {
  border-bottom: 0;
}

.activity-icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  width: 26px;
  height: 26px;
  border-radius: 8px;
}

.activity-icon svg {
  width: 14px;
  height: 14px;
}

.activity-icon--theory {
  background: var(--brand-soft);
  color: var(--brand);
}

.activity-icon--practice {
  background: var(--green-soft);
  color: var(--green-ink);
}

.activity-icon--review {
  background: var(--amber-soft);
  color: var(--amber-ink);
}

.activity-icon--mixed,
.activity-icon--other {
  background: var(--violet-soft);
  color: var(--violet-ink);
}

.activity-body {
  min-width: 0;
}

.activity-title {
  overflow: hidden;
  margin: 0;
  color: var(--ink-1);
  font-size: 12.5px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.activity-meta {
  margin: 3px 0 0;
  color: var(--ink-4);
  font-size: 10.5px;
}

.panel-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 20px 10px 8px;
  color: var(--ink-3);
  font-size: 12px;
  text-align: center;
}

.empty-btn {
  padding: 6px 13px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 600;
  text-decoration: none;
}
</style>
