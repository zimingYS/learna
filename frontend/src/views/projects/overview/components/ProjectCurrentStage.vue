<script setup lang="ts">
import {RouterLink} from "vue-router";
import type {RoadmapItem, StageItem} from "../../../../api/planning";
import {STAGE_STATUS_LABELS} from "../../../planning/planning-rules";

defineProps<{
  projectId: string;
  roadmap: RoadmapItem | null;
  stage: StageItem | null;

  stageDone: number;
  stageTotal: number;
  loading: boolean;
}>();
</script>

<template>
  <section class="stage-card" aria-labelledby="stage-title">
    <div class="section-head">
      <h2 id="stage-title">当前学习进展</h2>
      <span v-if="roadmap">路线 v{{ roadmap.version }}</span>
    </div>

    <p v-if="loading" class="state">正在读取当前阶段…</p>

    <template v-else-if="stage">
      <div class="stage-main">
        <div class="stage-title-row">
          <h3>{{ stage.name }}</h3>
          <span class="stage-status">{{ STAGE_STATUS_LABELS[stage.status] }}</span>
        </div>

        <div class="progress">
          <span
            :style="{width: `${stageTotal > 0 ? Math.round((stageDone / stageTotal) * 100) : 0}%`}"
          />
        </div>
        <p class="stage-meta">
          阶段任务完成情况 {{ stageDone }} / {{ stageTotal }}
        </p>
        <p v-if="stage.description" class="stage-desc">{{ stage.description }}</p>
      </div>

      <RouterLink class="stage-link" :to="`/projects/${projectId}/planning`">
        查看完整规划 →
      </RouterLink>
    </template>

    <div v-else class="empty-stage">
      <p>还没有当前阶段。先在规划推进中建立路线和阶段。</p>
      <RouterLink class="pf-btn pf-btn--ghost" :to="`/projects/${projectId}/planning`">
        去规划
      </RouterLink>
    </div>
  </section>
</template>

<style scoped>
.stage-card {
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

.stage-main {
  margin-top: 12px;
}

.stage-title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 9px;
}

.stage-title-row h3 {
  margin: 0;
  color: var(--ink-1);
  font-size: 18px;
  font-weight: 700;
  overflow-wrap: anywhere;
}

.stage-status {
  padding: 2px 9px;
  border-radius: var(--radius-pill);
  background: var(--brand-soft);
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 650;
}

.progress {
  overflow: hidden;
  height: 7px;
  margin-top: 12px;
  border-radius: var(--radius-pill);
  background: var(--surface-sunken);
}

.progress span {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--brand-strong);
}

.stage-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 16px;
  margin: 9px 0 0;
  color: var(--ink-3);
  font-size: 12px;
}

.next-stage {
  color: var(--ink-4);
}

.stage-desc {
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.6;
}

.stage-link {
  display: inline-block;
  margin-top: 13px;
  color: var(--brand-strong);
  font-size: 12px;
  font-weight: 650;
  text-decoration: none;
}

.stage-link:hover {
  text-decoration: underline;
}

.state,
.empty-stage p {
  margin: 10px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.empty-stage {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
}

.empty-stage .pf-btn {
  text-decoration: none;
}
</style>
