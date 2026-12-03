<script setup lang="ts">
import {RouterLink} from "vue-router";
import type {SessionItem} from "../../../../api/sessions";
import PageSection from "../../../../components/ui/PageSection.vue";
import {ACTIVITY_TYPE_LABELS, formatMinutes} from "../../../sessions/session-rules";
import {formatDateTime} from "../../project-rules";

defineProps<{
  projectId: string;
  sessions: SessionItem[];
  contentTitles?: Record<string, string[]>;
  loading: boolean;
}>();
</script>

<template>
  <PageSection title="近期学习活动">
    <template #actions>
      <RouterLink :to="`/projects/${projectId}/execution`">查看完整记录 →</RouterLink>
    </template>

    <p v-if="loading" class="state">正在读取近期学习…</p>

    <ul v-else-if="sessions.length > 0" class="activity-list">
      <li v-for="item in sessions" :key="item.id">
        <span class="activity-dot" aria-hidden="true"/>
        <div class="activity-main">
          <span class="activity-title">{{ item.title?.trim() || ACTIVITY_TYPE_LABELS[item.activity_type] }}</span>
          <span class="activity-meta">
            {{ formatDateTime(item.started_at) }}
            <span aria-hidden="true">·</span>
            {{ formatMinutes(item.duration_minutes) }}
          </span>
          <span
            v-if="contentTitles?.[item.id]?.length"
            class="activity-contents"
          >
            关联内容：{{ contentTitles[item.id].join("、") }}
          </span>
        </div>
      </li>
    </ul>

    <p v-else class="state">本项目还没有学习记录。完成一次学习后会出现在这里。</p>
  </PageSection>
</template>

<style scoped>
.activity-list {
  display: flex;
  flex-direction: column;
  gap: 0;
  margin: 0;
  padding: 0;
  list-style: none;
}

.activity-list li {
  display: flex;
  gap: 10px;
  padding: 9px 0;
  border-bottom: 1px solid var(--line);
}

.activity-list li:last-child {
  border-bottom: 0;
}

.activity-dot {
  flex-shrink: 0;

  width: 7px;
  height: 7px;
  margin-top: 6px;

  border-radius: 50%;
  background: var(--brand);
}

.activity-main {
  min-width: 0;
}

.activity-title {
  display: block;
  overflow: hidden;
  color: var(--ink-1);
  font-size: 13px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.activity-meta {
  display: flex;
  gap: 5px;
  margin-top: 3px;
  color: var(--ink-4);
  font-size: 11px;
}

.activity-contents {
  display: block;
  overflow: hidden;
  max-width: 100%;
  margin-top: 4px;

  color: var(--brand-strong);
  font-size: 11px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.state {
  margin: 10px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}
</style>
