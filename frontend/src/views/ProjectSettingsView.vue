<script setup lang="ts">
import {confirmAction} from "../lib/confirm";
import {ref} from "vue";
import {useRouter} from "vue-router";
import type {ProjectAction, ProjectItem} from "../api/projects";
import {useProjectContext} from "../composables/useProjectContext";
import ExtendDeadlineDialog from "../components/projects/ExtendDeadlineDialog.vue";
import ProjectFormDialog from "../components/projects/ProjectFormDialog.vue";
import ProjectDangerCard from "../components/projects/ProjectDangerCard.vue";
import ProjectLifecycleCard from "../components/projects/ProjectLifecycleCard.vue";
import ProjectOverviewCard from "../components/projects/ProjectOverviewCard.vue";
import ProjectSchedulingPanel from "../components/projects/ProjectSchedulingPanel.vue";
import PurgeProjectDialog from "../components/projects/PurgeProjectDialog.vue";
import {useProjectsStore} from "../stores/projects";
import {PROJECT_ACTION_LABELS} from "./projects/project-rules";

const router = useRouter();
const store = useProjectsStore();
const {project, loading, error, reload} = useProjectContext();

const showEdit = ref(false);
const showExtend = ref(false);
const showPurge = ref(false);
const actionPending = ref<ProjectAction | null>(null);
const notice = ref("");

async function handleAction(action: ProjectAction): Promise<void> {
  if (!project.value || actionPending.value !== null) {
    return;
  }

  if (action === "archive" && !await confirmAction({title: "归档确认", message: "归档后项目将退出活跃列表，历史数据仍会保留。确定归档？", tone: "danger"})) {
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
  const confirmed = await confirmAction({title: "删除确认", message: `草稿项目「${project.value.name}」及其规划数据将被物理删除，无法恢复。确定删除？`, tone: "danger"});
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

    <p v-if="loading" class="state">正在加载项目…</p>
    <section v-else-if="error" class="error" role="alert">
      <p>{{ error }}</p>
      <button class="pf-btn pf-btn--ghost" type="button" @click="reload">重试</button>
    </section>

    <template v-else-if="project">
      <header class="settings-header">
        <div>
          <h1 class="page-title--compact">项目设置</h1>
          <p>生命周期、调度策略与只读项目资料。</p>
        </div>
      </header>

      <p v-if="notice" class="notice" role="status">{{ notice }}</p>
      <p v-if="store.error" class="error-banner" role="alert">{{ store.error }}</p>

      <details class="settings-group" open>
        <summary>
          <div>
            <h2>基本信息</h2>
            <p>名称、目标、类型、重要程度、截止日期与只读项目资料。</p>
          </div>
          <span class="settings-group-toggle">展开 / 收起</span>
        </summary>
        <div class="settings-group-body">
          <section class="settings-card">
            <div class="settings-actions">
              <button class="pf-btn pf-btn--ghost" type="button" @click="showEdit = true">编辑项目</button>
              <button class="pf-btn pf-btn--ghost" type="button" @click="showExtend = true">修改截止日期</button>
            </div>
          </section>

          <ProjectOverviewCard :project="project" title="项目信息与只读元数据"/>
        </div>
      </details>

      <details class="settings-group" open>
        <summary>
          <div>
            <h2>项目生命周期</h2>
            <p>暂停、恢复、完成与归档；状态变更通过动作完成。</p>
          </div>
          <span class="settings-group-toggle">展开 / 收起</span>
        </summary>
        <div class="settings-group-body">
          <ProjectLifecycleCard
            :pending-action="actionPending"
            :project="project"
            @action="handleAction"
            @delete-draft="handleDeleteDraft"
          />
        </div>
      </details>

      <details class="settings-group settings-group--advanced">
        <summary>
          <div>
            <h2>高级调度配置</h2>
            <p>临时重要程度标记、投入保障规则与项目事件；普通使用无需修改。</p>
          </div>
          <span class="settings-group-toggle">展开配置</span>
        </summary>
        <div class="settings-group-body">
          <ProjectSchedulingPanel :project-id="project.id"/>
        </div>
      </details>

      <details class="settings-group settings-group--danger">
        <summary>
          <div>
            <h2>危险操作</h2>
            <p>彻底删除项目及其规划数据，无法恢复。</p>
          </div>
          <span class="settings-group-toggle">展开危险区</span>
        </summary>
        <div class="settings-group-body">
          <ProjectDangerCard @purge="showPurge = true"/>
        </div>
      </details>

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
  max-width: var(--page-width-m);
  margin: 0 auto;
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

.settings-header h1.page-title--compact {
  font-size: 20px;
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

.settings-group {
  margin-bottom: 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.settings-group > summary {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;

  padding: 16px 20px;

  cursor: pointer;
  list-style: none;
}

.settings-group > summary::-webkit-details-marker {
  display: none;
}

.settings-group > summary h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 680;
}

.settings-group > summary p {
  margin: 4px 0 0;
  color: var(--ink-4);
  font-size: 12px;
}

.settings-group-toggle {
  flex-shrink: 0;
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 600;
}

.settings-group-body {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 0 20px 20px;
}

.settings-group-body .settings-card,
.settings-group-body :deep(.overview-card),
.settings-group-body :deep(.lifecycle-card),
.settings-group-body :deep(.danger-card) {
  margin-bottom: 0;
  box-shadow: none;
}

.settings-group--advanced {
  background: var(--surface-muted);
}

.settings-group--danger > summary h2 {
  color: var(--rose-ink);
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
