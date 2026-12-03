<script setup lang="ts">
import {onMounted, ref} from "vue";
import {acceptProposal, fetchProposals, rejectProposal, type ProposalItem} from "../../api/proposals";
import {describeError} from "../../api/http";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";

const proposals = ref<ProposalItem[]>([]);
const loading = ref(true);
const error = ref("");
const actionId = ref("");

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    proposals.value = (await fetchProposals({page: 1, page_size: 100})).items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function accept(item: ProposalItem): Promise<void> {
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
  <div class="lr-page">
    <LrPageHeader eyebrow="AI" title="AI 建议收件箱" description="AI 只能生成草案，人工确认后才写入业务事实。"/>
    <LrErrorState v-if="error" :message="error" @retry="load"/>
    <LrCard v-if="loading" padding="lg"><p class="lr-caption">正在读取草案…</p></LrCard>
    <LrEmptyState v-else-if="proposals.length === 0" title="暂无 AI 草案" description="AI 离线时手动任务、自评、复习仍然可用。" />
    <div v-else class="proposal-list">
      <LrCard v-for="item in proposals" :key="item.id" padding="lg">
        <div class="proposal-head">
          <div><h2>{{ item.proposal_type }}</h2><p>{{ item.reason }}</p></div>
          <LrBadge :tone="item.status === 'pending' ? 'warning' : item.status === 'applied' || item.status === 'accepted' ? 'success' : 'neutral'">{{ item.status }}</LrBadge>
        </div>
        <div class="proposal-meta"><span>目标：{{ item.target_type }}</span><span>{{ item.created_at.slice(0, 10) }}</span><span v-if="item.is_expired">已失效</span></div>
        <div v-if="item.status === 'pending' && !item.is_expired" class="proposal-actions">
          <LrButton size="sm" variant="primary" :disabled="actionId === item.id" @click="accept(item)">确认写入</LrButton>
          <LrButton size="sm" variant="ghost" :disabled="actionId === item.id" @click="reject(item)">拒绝</LrButton>
        </div>
      </LrCard>
    </div>
  </div>
</template>

<style scoped>
.proposal-list { display: flex; flex-direction: column; gap: 12px; }
.proposal-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
.proposal-head h2 { margin: 0; color: var(--lr-ink); font-size: 15px; font-weight: 500; }
.proposal-head p { margin: 5px 0 0; color: var(--lr-ink-secondary); font-size: 12.5px; line-height: 1.6; }
.proposal-meta { display: flex; flex-wrap: wrap; gap: 12px; margin-top: 10px; color: var(--lr-ink-tertiary); font-size: 11px; }
.proposal-actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 14px; }
</style>
