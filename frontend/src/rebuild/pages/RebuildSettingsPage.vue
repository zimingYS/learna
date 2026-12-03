<script setup lang="ts">
import {onMounted, ref} from "vue";
import {fetchAiStatus, type AiStatus} from "../../api/ai";
import {fetchProfile, exportAccount, type UserProfile} from "../../api/user";
import {describeError} from "../../api/http";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import {showLrToast} from "../components/lrToast";

const profile = ref<UserProfile | null>(null);
const aiStatus = ref<AiStatus | null>(null);
const loading = ref(true);
const error = ref("");
const exporting = ref(false);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [profileData, statusData] = await Promise.all([fetchProfile(), fetchAiStatus()]);
    profile.value = profileData;
    aiStatus.value = statusData;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function exportData(): Promise<void> {
  if (exporting.value) return;
  exporting.value = true;
  try {
    const data = await exportAccount();
    const url = URL.createObjectURL(new Blob([JSON.stringify(data, null, 2)], {type: "application/json"}));
    const link = document.createElement("a");
    link.href = url;
    link.download = `learna-export-${data.exported_at.slice(0, 10)}.json`;
    link.click();
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
    showLrToast("数据导出已开始");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    exporting.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <LrPageHeader eyebrow="设置" title="设置" description="账号、AI 服务与数据管理。"/>
    <LrErrorState v-if="error" :message="error" @retry="load"/>
    <LrCard v-if="loading" padding="lg"><p class="lr-caption">正在读取设置…</p></LrCard>
    <template v-else>
      <LrCard padding="lg">
        <h2>账号</h2>
        <p class="lr-muted">{{ profile?.display_name || "Learner" }} · {{ profile?.email || "" }}</p>
      </LrCard>

      <LrCard padding="lg">
        <div class="settings-head"><h2>AI 服务</h2><LrBadge :tone="aiStatus?.available ? 'success' : 'warning'">{{ aiStatus?.available ? "在线" : "离线 / 降级" }}</LrBadge></div>
        <p class="lr-muted">{{ aiStatus?.reason || (aiStatus?.model ? `模型：${aiStatus.model}` : "AI 服务状态未知") }}</p>
        <p class="lr-caption">AI 离线时，手动任务、自评、复习和记录仍可用。AI 服务配置写入接口尚未提供，当前只读展示状态。</p>
      </LrCard>

      <LrCard padding="lg">
        <h2>数据与审计</h2>
        <p class="lr-muted">导出当前账号的数据快照；备份恢复、审计日志与掌握度规则配置需要后端能力支持。</p>
        <div class="settings-actions">
          <LrButton variant="secondary" :loading="exporting" @click="exportData">导出数据</LrButton>
          <LrButton variant="ghost" disabled>恢复备份（接口未开放）</LrButton>
        </div>
      </LrCard>
    </template>
  </div>
</template>

<style scoped>
.lr-card h2 { margin: 0 0 10px; color: var(--lr-ink); font-size: 15px; font-weight: 500; }
.settings-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.settings-head h2 { margin: 0 0 10px; }
.settings-actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 14px; }
</style>
