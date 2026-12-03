<script setup lang="ts">
import type {ArtifactSummary} from "../../api/artifact";
import {
  ARTIFACT_TYPE_LABELS,
  formatArtifactDate,
} from "../../views/artifact/artifact-rules";

defineProps<{
  items: ArtifactSummary[];
  total: number;
  loading: boolean;
  selectedId: string | null;
  showProject?: boolean;
  projectNames?: Record<string, string>;
}>();

const emit = defineEmits<{select: [id: string]; create: []}>();
</script>

<template>
  <section class="panel list-panel">
    <header class="panel-head">
      <div>
        <h2>成果档案</h2>
        <p>{{ total }} 项成果</p>
      </div>
      <button class="pf-btn pf-btn--primary" type="button" @click="emit('create')">新建成果</button>
    </header>

    <p v-if="loading" class="panel-state">加载中…</p>
    <p v-else-if="items.length === 0" class="panel-state">
      暂无成果。把做出来的东西存下来——仓库、PR、文档、作品链接都可以。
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
            <span class="item-title">{{ item.title }}</span>
            <span class="item-type">{{ ARTIFACT_TYPE_LABELS[item.artifact_type] }}</span>
          </div>
          <div class="item-bottom">
            <span v-if="showProject" class="item-project">
              {{ projectNames?.[item.project_id] ?? "未知项目" }}
            </span>
            <span>{{ item.link_count }} 个链接</span>
            <span>{{ item.content_count }} 个技能点</span>
            <span>{{ formatArtifactDate(item.updated_at) }}</span>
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

.item-title {
  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 600;
  line-height: 1.55;
}

.item-type {
  flex-shrink: 0;
  padding: 2px 8px;
  border-radius: 999px;
  background: var(--surface);
  color: var(--brand);
  font-size: 11.5px;
}

.item-project {
  color: var(--ink-3);
  font-weight: 600;
}

.item-bottom {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 8px;
  margin-top: 9px;
  color: var(--ink-4);
  font-size: 11.5px;
}
</style>
