<script setup lang="ts">
import {confirmAction} from "../lib/confirm";
import {computed, onMounted, ref} from "vue";
import {RouterLink} from "vue-router";
import {
  acceptProposal,
  fetchProposals,
  proposePlanAdjustment,
  rejectProposal,
  type ProposalItem,
  type ProposalQuery,
  type ProposalStatus,
} from "../api/proposals";
import {describeError} from "../api/http";
import {fetchProjects, type ProjectItem} from "../api/projects";
import LoadMoreBar from "../components/ui/LoadMoreBar.vue";
import {useRefreshStore} from "../stores/refresh";
import {
  PROPOSAL_STATUS_OPTIONS,
  canDecide,
  formatProposalTime,
  payloadDetail,
  proposalStatusLabel,
  proposalSummary,
  proposalTypeLabel,
} from "./proposal/proposal-rules";

const items = ref<ProposalItem[]>([]);
const total = ref(0);
const projects = ref<ProjectItem[]>([]);
const refresh = useRefreshStore();
const loading = ref(false);
const loadingMore = ref(false);
const page = ref(1);
const pageSize = 50;
const error = ref("");
const notice = ref("");
const statusFilter = ref<ProposalStatus | "">("pending");
const projectFilter = ref("");
const periodDays = ref(7);
const generating = ref(false);
const busyId = ref<string | null>(null);

const projectNames = computed(() => {
  const map = new Map<string, string>();
  projects.value.forEach((project) => map.set(project.id, project.name));
  return map;
});

function proposalProjectName(item: ProposalItem): string {
  const projectId = (item.payload as {project_id?: string}).project_id;
  if (projectId && projectNames.value.has(projectId)) {
    return projectNames.value.get(projectId) ?? "—";
  }
  return "—";
}

function impactText(item: ProposalItem): string {
  if (item.proposal_type === "schedule_change") return "影响范围：调整一条计划活动的时间 / 时长 / 状态";
  if (item.proposal_type === "roadmap_change") return "影响范围：在所属项目中新增一条任务";
  return "影响范围：未知";
}

onMounted(async () => {
  await Promise.all([loadProjects(), load()]);
});

async function loadProjects(): Promise<void> {
  try {
    const data = await fetchProjects({page: 1, page_size: 100});
    projects.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function load(reset = true): Promise<void> {
  loading.value = true;
  error.value = "";
  if (reset) page.value = 1;
  try {
    const query: ProposalQuery = {page: page.value, page_size: pageSize};
    if (statusFilter.value !== "") query.status = statusFilter.value;
    if (projectFilter.value !== "") query.project_id = projectFilter.value;
    const data = await fetchProposals(query);
    items.value = reset ? data.items : [...items.value, ...data.items];
    total.value = data.total;
  } catch (err: unknown) {
    error.value = describeError(err);
    if (reset) {
      items.value = [];
      total.value = 0;
    }
  } finally {
    loading.value = false;
  }
}

async function loadMore(): Promise<void> {
  if (loading.value || loadingMore.value || items.value.length >= total.value) return;
  loadingMore.value = true;
  page.value += 1;
  try {
    await load(false);
  } finally {
    loadingMore.value = false;
  }
}

async function generate(): Promise<void> {
  generating.value = true;
  error.value = "";
  notice.value = "";
  try {
    const result = await proposePlanAdjustment({
      period_days: periodDays.value,
      project_id: projectFilter.value || undefined,
    });
    notice.value =
      result.items.length === 0
        ? `没有需要调整的内容（读取计划 ${result.context.planned_count} 条、任务 ${result.context.task_count} 条）`
        : `已生成 ${result.items.length} 条建议（模型 ${result.model}）`;
    await load();
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    generating.value = false;
  }
}

async function accept(item: ProposalItem): Promise<void> {
  if (!await confirmAction({title: "请确认", message: "接受后会立即应用到学习数据，确认接受？", tone: "danger"})) return;
  await decide(item.id, async () => {
    await acceptProposal(item.id);
    refresh.invalidate("plans", "sessions", "reports");
    notice.value = "提案已应用";
  });
}

async function reject(item: ProposalItem): Promise<void> {
  if (!await confirmAction({title: "请确认", message: "拒绝后不会修改任何学习数据，确认拒绝？", tone: "danger"})) return;
  await decide(item.id, async () => {
    await rejectProposal(item.id);
    notice.value = "提案已拒绝";
  });
}

async function decide(id: string, action: () => Promise<void>): Promise<void> {
  busyId.value = id;
  error.value = "";
  try {
    await action();
    await load();
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    busyId.value = null;
  }
}
</script>

<template>
  <main class="proposals-page">
    <div class="proposals-container">
      <header class="page-header">
        <div>
          <h1>提案中心</h1>
          <p>
            AI 只提出建议，不会直接修改学习数据。逐条接受后才由后端按领域规则应用；
            接受失败时提案保持待处理，不会产生半截变更。
          </p>
        </div>
        <div class="generate-bar">
          <select v-model.number="periodDays" class="pf-input period-select">
            <option :value="7">未来 7 天</option>
            <option :value="14">未来 14 天</option>
            <option :value="30">未来 30 天</option>
          </select>
          <button class="pf-btn pf-btn--primary" type="button" :disabled="generating" @click="generate">
            {{ generating ? "生成中…" : "生成建议" }}
          </button>
        </div>
      </header>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
      <p v-if="notice" class="notice-banner">{{ notice }}</p>

      <section class="filter-bar">
        <label class="filter-field">
          <span>状态</span>
          <select v-model="statusFilter" class="pf-input" @change="load()">
            <option value="">全部</option>
            <option v-for="option in PROPOSAL_STATUS_OPTIONS" :key="option.value" :value="option.value">
              {{ option.label }}
            </option>
          </select>
        </label>
        <label class="filter-field">
          <span>项目</span>
          <select v-model="projectFilter" class="pf-input" @change="load()">
            <option value="">全部项目</option>
            <option v-for="project in projects" :key="project.id" :value="project.id">
              {{ project.name }}
            </option>
          </select>
        </label>
        <span class="filter-hint">共 {{ total }} 条</span>
      </section>

      <p v-if="loading" class="panel-state">加载中…</p>
      <section v-else-if="items.length === 0" class="panel-state empty-proposals">
        <h2>{{ statusFilter === "pending" ? "当前没有待处理提案" : "还没有提案" }}</h2>
        <p>
          没有提案可能是还没有可调整的计划/任务，也可能只是尚未生成。
          先确认计划与任务，再点击右上角「生成建议」。
        </p>
        <div class="empty-actions">
          <RouterLink class="pf-btn pf-btn--ghost" to="/today">去今日计划</RouterLink>
          <button
            class="pf-btn pf-btn--primary"
            type="button"
            :disabled="generating"
            @click="generate"
          >
            {{ generating ? "生成中…" : "生成建议" }}
          </button>
        </div>
      </section>

      <section v-else class="proposal-list">
        <article v-for="item in items" :key="item.id" class="proposal-card">
          <header class="card-head">
            <div class="card-tags">
              <span class="tag tag--type">{{ proposalTypeLabel(item) }}</span>
              <span class="tag" :class="{'tag--expired': item.is_expired && item.status === 'pending'}">
                {{ proposalStatusLabel(item) }}
              </span>
            </div>
            <span class="card-time">{{ formatProposalTime(item.created_at) }}</span>
          </header>

          <p class="card-reason">{{ item.reason }}</p>
          <p class="card-summary">{{ proposalSummary(item) }}</p>
          <div class="card-facts">
            <span>所属项目：{{ proposalProjectName(item) }}</span>
            <span>{{ impactText(item) }}</span>
          </div>
          <p v-for="line in payloadDetail(item)" :key="line" class="card-detail">{{ line }}</p>

          <footer class="card-foot">
            <span class="card-hint" v-if="item.is_expired && item.status === 'pending'">
              已超过 7 天，需重新生成建议
            </span>
            <span class="card-hint" v-else-if="item.status === 'applied'">
              应用于 {{ formatProposalTime(item.applied_at) }}
            </span>
            <div v-if="canDecide(item)" class="card-actions">
              <button
                class="pf-btn pf-btn--ghost"
                type="button"
                :disabled="busyId === item.id"
                @click="reject(item)"
              >
                拒绝
              </button>
              <button
                class="pf-btn pf-btn--primary"
                type="button"
                :disabled="busyId === item.id"
                @click="accept(item)"
              >
                {{ busyId === item.id ? "处理中…" : "接受" }}
              </button>
            </div>
          </footer>
        </article>

        <LoadMoreBar
          :loaded="items.length"
          :total="total"
          :loading="loadingMore"
          @load="loadMore"
        />
      </section>
    </div>
  </main>
</template>

<style scoped>
.proposals-page {
  min-height: 100%;
  color: var(--ink-1);
}

.proposals-container {
  display: flex;
  flex-direction: column;
  gap: 14px;
  width: 100%;
  max-width: var(--page-width-m);
  margin: 0 auto;
}

.page-header {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 28px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.page-header p {
  max-width: 680px;
  margin: 8px 0 0;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.generate-bar {
  display: flex;
  align-items: center;
  gap: 8px;
}

.period-select {
  width: 130px;
}

.error-banner {
  margin: 0;
  padding: 10px 14px;
  border: 1px solid var(--rose-line-soft);
  border-radius: var(--radius-md);
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.notice-banner {
  margin: 0;
  padding: 10px 14px;
  border: 1px solid #cfe8db;
  border-radius: var(--radius-md);
  background: #eefaf3;
  color: var(--success-ink);
  font-size: 12.5px;
}

.filter-bar {
  display: flex;
  align-items: flex-end;
  gap: 12px;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.filter-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.filter-field .pf-input {
  width: 140px;
}

.filter-hint {
  margin-bottom: 8px;
  color: var(--ink-4);
  font-size: 11.5px;
}

.panel-state {
  margin: 0;
  padding: 36px 20px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  color: var(--ink-3);
  font-size: 13px;
  text-align: center;
}

.empty-proposals h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 650;
}

.empty-proposals p {
  max-width: 56ch;
  margin: 8px auto 0;
  line-height: 1.7;
}

.empty-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
  margin-top: 14px;
}

.empty-actions .pf-btn {
  text-decoration: none;
}

.proposal-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.proposal-card {
  padding: 16px 18px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.card-tags {
  display: flex;
  gap: 6px;
}

.tag {
  padding: 2px 8px;
  border-radius: var(--radius-pill);
  background: var(--surface-muted);
  color: var(--ink-3);
  font-size: 10.5px;
}

.tag--type {
  background: var(--brand-soft);
  color: var(--brand);
}

.tag--expired {
  background: var(--rose-soft);
  color: var(--rose-ink);
}

.card-time {
  color: var(--ink-4);
  font-size: 11px;
}

.card-reason {
  margin: 10px 0 0;
  color: var(--ink-1);
  font-size: 13.5px;
  line-height: 1.65;
}

.card-summary {
  margin: 6px 0 0;
  color: var(--ink-2);
  font-size: 12.5px;
}

.card-facts {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 16px;
  margin-top: 8px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.card-detail {
  margin: 4px 0 0;
  color: var(--ink-4);
  font-size: 11.5px;
}

.card-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-top: 12px;
}

.card-hint {
  color: var(--ink-4);
  font-size: 11.5px;
}

.card-actions {
  display: flex;
  gap: 8px;
  margin-left: auto;
}
</style>
