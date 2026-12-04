<script setup lang="ts">
import {RouterLink} from "vue-router";

import LrPageHeader from "../LrPageHeader.vue";
import ProjectSetupStepper from "./ProjectSetupStepper.vue";
import type {ProjectSetupStage} from "../../types/project-setup";

defineProps<{
  projectId: string;
  projectName: string;
  title: string;
  description: string;
  current: ProjectSetupStage;
  completed: string[];
  skipped: string[];
}>();
</script>

<template>
  <div class="lr-page setup-page">
    <div class="setup-context">
      <nav class="setup-breadcrumb" aria-label="面包屑">
        <RouterLink to="/projects">我的项目</RouterLink>
        <span aria-hidden="true">/</span>
        <RouterLink :to="`/projects/${projectId}`">{{ projectName }}</RouterLink>
      </nav>
      <div class="setup-context__right">
        <span class="setup-badge">{{ current === "completed" ? "规划完成" : "初始化中" }}</span>
        <RouterLink class="setup-exit" :to="`/projects/${projectId}`">暂时退出</RouterLink>
      </div>
    </div>

    <LrPageHeader eyebrow="项目初始化" :title="title" :description="description"/>

    <ProjectSetupStepper :current="current" :completed="completed" :skipped="skipped"/>

    <slot/>
  </div>
</template>

<style scoped>
.setup-page {
  padding-bottom: 8px;
}

.setup-context {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.setup-breadcrumb {
  display: inline-flex;
  align-items: center;
  gap: 7px;
}

.setup-breadcrumb a {
  color: var(--lr-ink-secondary);
  text-decoration: none;
}

.setup-breadcrumb a:hover {
  color: var(--lr-brand-strong);
}

.setup-context__right {
  display: inline-flex;
  align-items: center;
  gap: 10px;
}

.setup-badge {
  padding: 2px 9px;
  border-radius: var(--lr-radius-pill);
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-weight: 600;
}

.setup-exit {
  color: var(--lr-ink-secondary);
  text-decoration: none;
}

.setup-exit:hover {
  color: var(--lr-brand-strong);
}

@media (max-width: 640px) {
  .setup-context {
    align-items: flex-start;
    flex-direction: column;
  }
}
</style>