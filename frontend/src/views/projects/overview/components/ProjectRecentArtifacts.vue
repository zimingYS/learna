<script setup lang="ts">
import {RouterLink} from "vue-router";
import type {ArtifactSummary} from "../../../../api/artifact";
import PageSection from "../../../../components/ui/PageSection.vue";
import {ARTIFACT_TYPE_LABELS, formatArtifactDate} from "../../../artifact/artifact-rules";

defineProps<{
  projectId: string;
  artifacts: ArtifactSummary[];
  loading: boolean;
}>();
</script>

<template>
  <PageSection title="近期成果">
    <template #actions>
      <RouterLink :to="`/projects/${projectId}/artifacts`">查看全部成果 →</RouterLink>
    </template>

    <p v-if="loading" class="state">正在读取成果…</p>

    <ul v-else-if="artifacts.length > 0" class="artifact-list">
      <li v-for="item in artifacts" :key="item.id">
        <span class="artifact-icon" aria-hidden="true">
          <svg fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"
               stroke-width="1.7" viewBox="0 0 24 24">
            <path d="M3 7l9-4 9 4-9 4-9-4Z"/>
            <path d="M3 7v10l9 4 9-4V7"/>
            <path d="M12 11v10"/>
          </svg>
        </span>
        <span class="artifact-main">
          <span class="artifact-title">{{ item.title }}</span>
          <span class="artifact-meta">
            {{ ARTIFACT_TYPE_LABELS[item.artifact_type] }}
            <span aria-hidden="true">·</span>
            {{ item.content_count }} 个技能点
            <span aria-hidden="true">·</span>
            {{ formatArtifactDate(item.updated_at) }}
          </span>
        </span>
        <RouterLink class="artifact-link" :to="`/projects/${projectId}/artifacts`">查看 →</RouterLink>
      </li>
    </ul>

    <div v-else class="empty-artifacts">
      <p>还没有登记实践成果。完成一个可展示的作品后，在这里留下证据。</p>
      <RouterLink class="pf-btn pf-btn--ghost" :to="`/projects/${projectId}/artifacts`">
        去登记成果
      </RouterLink>
    </div>
  </PageSection>
</template>

<style scoped>
.state {
  margin: 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.artifact-list {
  display: flex;
  flex-direction: column;
  padding: 0;
  margin: 0;
  list-style: none;
}

.artifact-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 0;
  border-bottom: 1px solid var(--line);
}

.artifact-list li:last-child {
  border-bottom: 0;
}

.artifact-icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border-radius: 9px;
  background: var(--green-soft);
  color: var(--green-ink);
}

.artifact-icon svg {
  width: 16px;
  height: 16px;
}

.artifact-main {
  min-width: 0;
  flex: 1;
}

.artifact-title {
  display: block;
  overflow: hidden;
  color: var(--ink-1);
  font-size: 13px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.artifact-meta {
  display: block;
  margin-top: 3px;
  color: var(--ink-4);
  font-size: 11px;
}

.artifact-link {
  flex-shrink: 0;
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 600;
  text-decoration: none;
}

.empty-artifacts {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.empty-artifacts p {
  margin: 0;
  color: var(--ink-3);
  font-size: 12.5px;
}

.empty-artifacts .pf-btn {
  text-decoration: none;
}
</style>
