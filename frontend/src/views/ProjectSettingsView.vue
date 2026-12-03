<script setup lang="ts">
import {computed, ref} from "vue";
import {RouterLink, useRoute, useRouter} from "vue-router";
import type {ProjectAction, ProjectItem} from "../api/projects";
import {useProjectContext} from "../composables/useProjectContext";
import ExtendDeadlineDialog from "../components/projects/ExtendDeadlineDialog.vue";
import ProjectFormDialog from "../components/projects/ProjectFormDialog.vue";
import ProjectDangerCard from "../components/projects/ProjectDangerCard.vue";
import ProjectLifecycleCard from "../components/projects/ProjectLifecycleCard.vue";
import ProjectSchedulingPanel from "../components/projects/ProjectSchedulingPanel.vue";
import ProjectStatusBadge from "../components/projects/ProjectStatusBadge.vue";
import PurgeProjectDialog from "../components/projects/PurgeProjectDialog.vue";
import {useProjectsStore} from "../stores/projects";
import {PROJECT_ACTION_LABELS, PROJECT_TYPE_LABELS} from "./projects/project-rules";

const route = useRoute();
const router = useRouter();
const store = useProjectsStore();
const {project, loading, error, reload} = useProjectContext();

const showEdit = ref(false);
const showExtend = ref(false);
const showPurge = ref(false);
const actionPending = ref<ProjectAction | null>(null);
const notice = ref("");

const projectId = computed(() => String(route.params.projectId ?? ""));

async function handleAction(action: ProjectAction): Promise<void> {
  if (!project.value || actionPending.value !== null) {
    return;
  }

  if (action === "archive" && !window.confirm("归档后项目将退出活跃列表，历史数据仍会保留。确定归档？")) {
    return;
  }

  actionPending.value = action;
  notice.value = "";
  try {
    const updated = await store.runAction(project.value.id, action);
    if (updated) {
      project.value = updated;
      notice.value = `已${PROJECT_ACTION_LABELS[action]}`;
    }
  } finally {
    actionPending.value = null;
  }
}

async function handleDeleteDraft(): Promise<void> {
  if (!project.value) {
    return;
  }
  const confirmed = window.confirm(
    `草稿项目「${project.value.name}」及其规划数据将被物理删除，无法恢复。确定删除？`,
  );
  if (confirmed) {
    const ok = await store.removeDraft(project.value.id);
    if (ok) {
      await router.push("/projects");
    }
  }
}

async function handlePurged(): Promise<void> {
  await router.push("/projects");
}

function handleSaved(updated: ProjectItem): void {
  project.value = updated;
  notice.value = "项目已保存";
}
</script>

<template>
  <main class="settings-page">
    <RouterLink class="back-link" :to="`/projects/${projectId}`">← 返回项目概览</RouterLink>

    <p v-if="loading" class="state">正在加载项目…</p>
    <section v-else-if="error" class="error" role="alert">
      <p>{{ error }}</p>
      <button class="pf-btn pf-btn--ghost" type="button" @click="reload">重试</button>
    </section>

    <template v-else-if="project">
      <header class="settings-header">
        <div>
          <h1>项目设置</h1>
          <p>{{ project.name }} · {{ PROJECT_TYPE_LABELS[project.project_type] }}</p>
        </div>
        <ProjectStatusBadge :status="project.status"/>
      </header>

      <p v-if="notice" class="notice" role="status">{{ notice }}</p>
      <p v-if="store.error" class="error-banner" role="alert">{{ store.error }}</p>

      <section class="settings-card">
        <h2>基本信息与截止日期</h2>
        <p>修改项目名称、类型、重要程度、描述，或调整非固定事件的截止日期。</p>
        <div class="settings-actions">
          <button class="pf-btn pf-btn--ghost" type="button" @click="showEdit = true">编辑项目</button>
          <button class="pf-btn pf-btn--ghost" type="button" @click="showExtend = true">修改截止日期</button>
        </div>
      </section>

      <ProjectLifecycleCard
        :pending-action="actionPending"
        :project="project"
        @action="handleAction"
        @delete-draft="handleDeleteDraft"
      />

      <ProjectSchedulingPanel :project-id="project.id"/>

      <ProjectDangerCard @purge="showPurge = true"/>

      <ProjectFormDialog
        :open="showEdit"
        :project="project"
        @close="showEdit = false"
        @saved="handleSaved"
      />
      <ExtendDeadlineDialog
        :open="showExtend"
        :project="project"
        @close="showExtend = false"
        @saved="handleSaved"
      />
      <PurgeProjectDialog
        :open="showPurge"
        :project="project"
        @close="showPurge = false"
        @purged="handlePurged"
      />
    </template>
  </main>
</template>

<style scoped>
.settings-page {
  width: 100%;
  max-width: 980px;
  margin: 0 auto;
}

.back-link {
  display: inline-flex;
  margin-bottom: 18px;
  color: var(--ink-3);
  font-size: 13px;
  text-decoration: none;
}

.settings-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 18px;
}

.settings-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 27px;
  font-weight: 720;
}

.settings-header p {
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 13px;
}

.settings-card {
  padding: 20px 22px;
  margin-bottom: 18px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.settings-card h2 {
  margin: 0 0 10px;
  color: var(--ink-1);
  font-size: 16px;
}

.settings-card p {
  margin: 0 0 14px;
  color: var(--ink-3);
  font-size: 12.5px;
}

.settings-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

.notice {
  margin: 0 0 14px;
  color: var(--green-ink);
  font-size: 13px;
}

.state {
  padding: 28px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  color: var(--ink-3);
}

.error {
  padding: 18px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--rose-soft);
  color: var(--rose-ink);
}

.error-banner {
  padding: 10px 14px;
  margin: 0 0 14px;
  border: 1px solid var(--rose-line);
  border-radius: var(--radius-sm);
  background: var(--rose-soft);
  color: var(--rose-ink);
}

:deep(.card) {
  margin-bottom: 18px;
}
</style>
