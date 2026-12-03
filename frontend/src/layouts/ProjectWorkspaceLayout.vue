<script setup lang="ts">
import {computed} from "vue";
import {RouterLink, RouterView, useRoute} from "vue-router";
import type {ProjectItem} from "../api/projects";
import ProjectNavigation from "../components/navigation/ProjectNavigation.vue";
import ProjectWorkspaceHeader from "../components/projects/ProjectWorkspaceHeader.vue";
import {provideProjectContext} from "../composables/useProjectContext";
import {createProjectContext} from "../composables/useProjectContext";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const context = createProjectContext(projectId);
provideProjectContext(context);

function handleProjectUpdated(updated: ProjectItem): void {
  context.project.value = updated;
}
</script>

<template>
  <div class="project-workspace">
    <p v-if="context.loading.value" class="workspace-state">项目加载中…</p>

    <section v-else-if="context.error.value !== ''" class="workspace-error">
      <h1>无法打开项目</h1>
      <p>{{ context.error.value }}</p>
      <div class="error-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="context.reload">
          重试
        </button>
        <RouterLink class="pf-btn pf-btn--ghost" to="/projects">返回项目列表</RouterLink>
      </div>
    </section>

    <template v-else-if="context.project.value">
      <ProjectWorkspaceHeader
        :project="context.project.value"
        :loading="context.loading.value"
        @updated="handleProjectUpdated"
      />
      <ProjectNavigation :project="context.project.value"/>
      <RouterView :key="`${projectId}:${route.path}`"/>
    </template>
  </div>
</template>

<style scoped>
.project-workspace {
  width: 100%;
}

.workspace-state {
  margin: 24px 0;
  color: var(--ink-3);
  font-size: 13px;
}

.workspace-error {
  padding: 28px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.workspace-error h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 20px;
}

.workspace-error p {
  margin: 9px 0 0;
  color: var(--ink-3);
  font-size: 13px;
}

.error-actions {
  display: flex;
  gap: 10px;
  margin-top: 16px;
}
</style>
