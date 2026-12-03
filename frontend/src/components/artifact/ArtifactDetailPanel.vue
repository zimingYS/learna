<script setup lang="ts">
import {confirmAction} from "../../lib/confirm";
import {ref} from "vue";
import {deleteArtifact, type ArtifactDetail} from "../../api/artifact";
import {describeError} from "../../api/http";
import ArtifactAttachments from "./ArtifactAttachments.vue";
import {
  ARTIFACT_LINK_TYPE_LABELS,
  ARTIFACT_TYPE_LABELS,
  CONTRIBUTION_LABELS,
  formatArtifactDate,
} from "../../views/artifact/artifact-rules";

const props = defineProps<{
  artifact: ArtifactDetail | null;
  loading: boolean;
}>();

const emit = defineEmits<{edit: []; editContents: []; deleted: []}>();

const error = ref("");
const deleting = ref(false);

async function remove(): Promise<void> {
  const artifact = props.artifact;
  if (artifact === null) return;
  if (!await confirmAction({title: "删除确认", message: "删除后成果、链接与技能点关联都会被移除，且不可恢复。确认删除？", tone: "danger"})) {
    return;
  }

  error.value = "";
  deleting.value = true;
  try {
    await deleteArtifact(artifact.id);
    emit("deleted");
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    deleting.value = false;
  }
}
</script>

<template>
  <section class="panel detail-panel">
    <p v-if="loading" class="panel-state">加载中…</p>
    <p v-else-if="artifact === null" class="panel-state">选择左侧成果查看详情。</p>

    <template v-else>
      <header class="detail-head">
        <div>
          <h2>{{ artifact.title }}</h2>
          <div class="head-meta">
            <span class="type-chip">{{ ARTIFACT_TYPE_LABELS[artifact.artifact_type] }}</span>
            <span class="meta-text">创建 {{ formatArtifactDate(artifact.created_at) }}</span>
            <span class="meta-text">更新 {{ formatArtifactDate(artifact.updated_at) }}</span>
          </div>
        </div>
        <div class="head-actions">
          <button class="pf-btn pf-btn--ghost" type="button" @click="emit('edit')">编辑</button>
          <button class="pf-btn pf-btn--ghost" type="button" @click="emit('editContents')">技能点</button>
          <button class="pf-btn pf-btn--danger" type="button" :disabled="deleting" @click="remove">
            删除
          </button>
        </div>
      </header>

      <p v-if="error" class="pf-error" role="alert">{{ error }}</p>

      <div class="section-block">
        <h3>说明</h3>
        <p v-if="artifact.description" class="description">{{ artifact.description }}</p>
        <p v-else class="muted">暂无说明</p>
      </div>

      <div class="section-block">
        <h3>外部链接</h3>
        <ul class="link-list">
          <li v-for="link in artifact.links" :key="link.url + link.link_type" class="link-item">
            <span class="link-type">{{ ARTIFACT_LINK_TYPE_LABELS[link.link_type] }}</span>
            <a :href="link.url" target="_blank" rel="noopener noreferrer" class="link-url">
              {{ link.title || link.url }}
            </a>
          </li>
        </ul>
      </div>

      <div class="section-block">
        <ArtifactAttachments :artifact-id="artifact.id"/>
      </div>

      <div class="section-block">
        <h3>关联技能点</h3>
        <p v-if="artifact.contents.length === 0" class="muted">未关联技能点</p>
        <div v-else class="content-list">
          <span v-for="content in artifact.contents" :key="content.content_id" class="content-chip">
            {{ content.title }}
            <em>{{ CONTRIBUTION_LABELS[content.contribution] }}</em>
          </span>
        </div>
      </div>
    </template>
  </section>
</template>

<style scoped>
.panel {
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-state {
  margin: 0;
  padding: 40px 24px;
  color: var(--ink-3);
  font-size: 13px;
  text-align: center;
}

.detail-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 18px;
  padding: 20px 22px;
  border-bottom: 1px solid var(--line);
}

.detail-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 18px;
  font-weight: 650;
  line-height: 1.5;
}

.head-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-top: 9px;
}

.type-chip {
  padding: 3px 9px;
  border-radius: 999px;
  background: var(--brand-soft);
  color: var(--brand);
  font-size: 11.5px;
  font-weight: 600;
}

.meta-text {
  color: var(--ink-4);
  font-size: 11.5px;
}

.head-actions {
  display: flex;
  flex-shrink: 0;
  flex-wrap: wrap;
  gap: 8px;
}

.section-block {
  padding: 18px 22px;
  border-bottom: 1px solid var(--line);
}

.section-block:last-child {
  border-bottom: none;
}

h3 {
  margin: 0 0 10px;
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 650;
}

.description {
  margin: 0;
  color: var(--ink-2);
  font-size: 13px;
  line-height: 1.75;
  white-space: pre-wrap;
}

.muted {
  margin: 0;
  color: var(--ink-4);
  font-size: 12.5px;
}

.link-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.link-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.link-type {
  flex-shrink: 0;
  color: var(--ink-3);
  font-size: 11.5px;
}

.link-url {
  min-width: 0;
  overflow: hidden;
  color: var(--brand);
  font-size: 12.5px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.content-list {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.content-chip {
  padding: 4px 10px;
  border-radius: 999px;
  background: var(--surface-muted);
  color: var(--ink-2);
  font-size: 12px;
}

.content-chip em {
  margin-left: 6px;
  color: var(--ink-4);
  font-style: normal;
  font-size: 11px;
}
</style>
