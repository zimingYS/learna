<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {acceptProposal, fetchProposals, rejectProposal, type ProposalItem, type ProposalStatus, type ProposalType} from "../../api/proposals";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import RebuildProposalDiff from "../components/RebuildProposalDiff.vue";

const proposals = ref<ProposalItem[]>([]);
const projects = ref<ProjectItem[]>([]);
const projectFilter = ref("");
const statusFilter = ref<"" | ProposalStatus>("");
const typeFilter = ref<"" | ProposalType>("");
const selectedId = ref("");
const loading = ref(true);
const error = ref("");
const actionId = ref("");

const projectOptions = computed(() => [{value: "", label: "全部项目"}, ...projects.value.map((project) => ({value: project.id, label: project.name}))]);
const statusOptions = [{value: "", label: "全部状态"}, {value: "pending", label: "待确认"}, {value: "applied", label: "已应用"}, {value: "rejected", label: "已拒绝"}, {value: "expired", label: "已过期"}];
const typeOptions = [{value: "", label: "全部类型"}, {value: "content_create", label: "内容创建"}, {value: "roadmap_change", label: "计划调整"}, {value: "schedule_change", label: "日程调整"}, {value: "mastery_change", label: "掌握度"}];
const visibleProposals = computed(() => proposals.value.filter((item) => (typeFilter.value === "" || item.proposal_type === typeFilter.value) && (statusFilter.value === "" || item.status === statusFilter.value)));
const selected = computed(() => visibleProposals.value.find((item) => item.id === selectedId.value) ?? visibleProposals.value[0] ?? null);
const pendingCount = computed(() => proposals.value.filter((item) => item.status === "pending" && !item.is_expired).length);

function projectOf(item: ProposalItem): string {
  if (item.proposal_type === "roadmap_change") {
    const project = projects.value.find((entry) => entry.id === (item.payload as {project_id?: string}).project_id);
    return project?.name ?? "当前项目";
  }
  return "项目内计划";
}

function typeLabel(type: ProposalType): string {
  return typeOptions.find((option) => option.value === type)?.label ?? type;
}

function targetText(item: ProposalItem): string {
  if (item.proposal_type === "roadmap_change" && item.payload.action === "create_task") return item.payload.title;
  if (item.proposal_type === "schedule_change") return `调整计划：${item.payload.action}`;
  return item.target_type;
}

function statusLabel(status: ProposalStatus): string {
  return statusOptions.find((option) => option.value === status)?.label ?? status;
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, proposalData] = await Promise.all([
      fetchProjects({page: 1, page_size: 100}),
      fetchProposals({page: 1, page_size: 100, project_id: projectFilter.value || undefined, status: statusFilter.value || undefined}),
    ]);
    projects.value = projectData.items;
    proposals.value = proposalData.items;
    if (!selectedId.value || !proposalData.items.some((item) => item.id === selectedId.value)) {
      selectedId.value = proposalData.items[0]?.id ?? "";
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function accept(item: ProposalItem): Promise<void> {
  if (actionId.value !== "") return;
  actionId.value = item.id;
  try {
    await acceptProposal(item.id);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function reject(item: ProposalItem): Promise<void> {
  if (actionId.value !== "") return;
  actionId.value = item.id;
  try {
    await rejectProposal(item.id);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page inbox-page">
    <LrPageHeader eyebrow="AI" title="AI 建议收件箱" description="审核 AI 提交的学习规划和业务变更。">
      <template #actions>
        <div class="filter-row">
          <LrSelect id="inbox-project" v-model="projectFilter" :options="projectOptions" placeholder="全部项目" @update="load"/>
          <LrSelect id="inbox-type" v-model="typeFilter" :options="typeOptions" placeholder="全部类型"/>
          <LrSelect id="inbox-status" v-model="statusFilter" :options="statusOptions" placeholder="全部状态" @update="load"/>
        </div>
      </template>
    </LrPageHeader>

    <LrErrorState v-if="error" :message="error" @retry="load"/>
    <div v-if="loading" class="inbox-loading"><LrCard padding="lg"><p class="lr-caption">正在读取草案…</p></LrCard></div>
    <LrEmptyState v-else-if="visibleProposals.length === 0" title="暂无 AI 草案" description="AI 离线时手动任务、自评、复习仍然可用。" />

    <div v-else class="inbox-layout">
      <LrCard padding="lg" class="inbox-list-panel">
        <div class="section-head"><div><h2>待处理建议</h2><p>待确认 {{ pendingCount }} 条 · 全部 {{ visibleProposals.length }} 条</p></div></div>
        <div class="inbox-list">
          <button v-for="item in visibleProposals" :key="item.id" :class="['inbox-item', {'inbox-item--active': selected?.id === item.id}]" type="button" @click="selectedId = item.id">
            <span class="inbox-item-top"><strong>{{ typeLabel(item.proposal_type) }}</strong><LrBadge :tone="item.status === 'pending' ? 'warning' : item.status === 'applied' || item.status === 'accepted' ? 'success' : 'neutral'">{{ statusLabel(item.status) }}</LrBadge></span>
            <span class="inbox-title">{{ targetText(item) }}</span>
            <span class="inbox-reason">{{ item.reason }}</span>
            <span class="inbox-meta">{{ projectOf(item) }} · {{ item.created_at.slice(0, 10) }}<template v-if="item.is_expired"> · 已失效</template></span>
          </button>
        </div>
      </LrCard>

      <LrCard v-if="selected" padding="lg" class="inbox-detail-panel">
        <div class="detail-head"><div><span class="lr-caption">建议详情</span><h2>{{ targetText(selected) }}</h2></div><LrBadge :tone="selected.status === 'pending' ? 'warning' : selected.status === 'applied' || selected.status === 'accepted' ? 'success' : 'neutral'">{{ statusLabel(selected.status) }}</LrBadge></div>
        <section class="detail-section"><h3>建议依据</h3><p>{{ selected.reason }}</p></section>
        <section class="detail-section"><h3>变更预览</h3><p>{{ typeLabel(selected.proposal_type) }} · 目标：{{ selected.target_type }}</p><RebuildProposalDiff :proposal="selected"/></section>
        <section class="detail-section"><h3>影响范围</h3><p>{{ projectOf(selected) }} · 创建于 {{ selected.created_at.slice(0, 10) }}</p></section>
        <div v-if="selected.status === 'pending' && !selected.is_expired" class="detail-actions"><LrButton variant="ghost" :disabled="actionId === selected.id" @click="reject(selected)">拒绝</LrButton><LrButton variant="primary" :disabled="actionId === selected.id" @click="accept(selected)">确认执行</LrButton></div>
        <p v-else class="lr-caption">该建议已处理或已失效，不再执行。</p>
      </LrCard>
    </div>
  </div>
</template>

<style scoped>
.filter-row { display: flex; flex-wrap: wrap; gap: 8px; }
.inbox-loading { min-height: 120px; }
.inbox-layout { display: grid; align-items: start; gap: 16px; grid-template-columns: minmax(0, 1.2fr) minmax(320px, 0.9fr); }
.inbox-list-panel { padding: 18px; }
.section-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.section-head p { margin: 4px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.inbox-list { display: flex; flex-direction: column; gap: 6px; margin-top: 14px; }
.inbox-item { display: flex; flex-direction: column; gap: 4px; padding: 11px 12px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); text-align: left; cursor: pointer; }
.inbox-item:hover { border-color: var(--lr-brand); background: var(--lr-surface-muted); }
.inbox-item--active { border-color: var(--lr-brand); background: var(--lr-brand-soft); }
.inbox-item-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.inbox-item-top strong { color: var(--lr-brand-strong); font-size: var(--lr-text-xs); font-weight: 500; }
.inbox-title { color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.inbox-reason { overflow: hidden; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); line-height: 1.5; text-overflow: ellipsis; white-space: nowrap; }
.inbox-meta { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.detail-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; }
.detail-head h2 { margin: 5px 0 0; color: var(--lr-ink); font-size: var(--lr-text-lg); font-weight: 700; }
.detail-section { padding: 12px 0; border-bottom: 1px solid var(--lr-border-soft); }
.detail-section h3 { margin: 0 0 6px; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 700; }
.detail-section p { margin: 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); line-height: 1.6; }
.detail-section pre { overflow: auto; max-height: 180px; padding: 9px; margin: 8px 0 0; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font: inherit; font-size: var(--lr-text-xs); line-height: 1.5; white-space: pre-wrap; }
.detail-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 16px; }
@media (max-width: 900px) { .inbox-layout { grid-template-columns: 1fr; } }
</style>
