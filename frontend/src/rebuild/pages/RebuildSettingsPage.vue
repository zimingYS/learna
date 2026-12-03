<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {fetchAiStatus, type AiStatus} from "../../api/ai";
import {
  deleteAiConfig,
  fetchAiConfig,
  saveAiConfig,
  testAiConfig,
  type AiConfig,
  type AiConfigTestResult,
} from "../../api/aiConfig";
import {fetchProfile, exportAccount, type UserProfile} from "../../api/user";
import {describeError} from "../../api/http";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import {showLrToast} from "../components/lrToast";

const profile = ref<UserProfile | null>(null);
const aiStatus = ref<AiStatus | null>(null);
const aiConfig = ref<AiConfig | null>(null);
const loading = ref(true);
const error = ref("");
const exporting = ref(false);

const providerOptions = [
  {value: "openai_compatible", label: "OpenAI 兼容（通用）"},
  {value: "deepseek", label: "DeepSeek"},
  {value: "openai", label: "OpenAI"},
  {value: "custom", label: "自定义"},
];

// 服务商预设只用于填充 base_url / model 占位，真正调用仍以填写的值为准
const PRESETS: Record<string, {baseUrl: string; model: string}> = {
  deepseek: {baseUrl: "https://api.deepseek.com", model: "deepseek-chat"},
  openai: {baseUrl: "https://api.openai.com/v1", model: "gpt-4o-mini"},
};

const provider = ref("openai_compatible");
const baseUrl = ref("");
const model = ref("");
const apiKey = ref("");
const saving = ref(false);
const testing = ref(false);
const clearing = ref(false);
const testResult = ref<AiConfigTestResult | null>(null);

const keyHint = computed(() =>
  aiConfig.value?.has_key
    ? `已保存：${aiConfig.value.api_key_masked ?? ""}，留空则沿用现有密钥`
    : "首次配置需填写 API Key",
);

const aiBadge = computed(() => {
  if (aiStatus.value?.available) return {tone: "success" as const, text: "在线"};
  if (aiConfig.value?.configured) return {tone: "warning" as const, text: "待连接"};
  return {tone: "warning" as const, text: "未配置"};
});

function fillFromConfig(config: AiConfig): void {
  provider.value = config.provider ?? "openai_compatible";
  baseUrl.value = config.base_url ?? "";
  model.value = config.model ?? "";
  apiKey.value = "";
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [profileData, statusData, configData] = await Promise.all([
      fetchProfile(),
      fetchAiStatus(),
      fetchAiConfig(),
    ]);
    profile.value = profileData;
    aiStatus.value = statusData;
    aiConfig.value = configData;
    fillFromConfig(configData);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function onProviderChange(value: string): void {
  provider.value = value;
  const preset = PRESETS[value];
  if (!preset) return;
  if (!baseUrl.value.trim()) baseUrl.value = preset.baseUrl;
  if (!model.value.trim()) model.value = preset.model;
}

async function refreshAiState(): Promise<void> {
  const [statusData, configData] = await Promise.all([fetchAiStatus(), fetchAiConfig()]);
  aiStatus.value = statusData;
  aiConfig.value = configData;
}

async function save(): Promise<void> {
  if (saving.value) return;
  if (!baseUrl.value.trim() || !model.value.trim()) {
    error.value = "请填写 Base URL 与模型名称";
    return;
  }
  if (!aiConfig.value?.has_key && !apiKey.value.trim()) {
    error.value = "首次配置必须填写 API Key";
    return;
  }
  error.value = "";
  saving.value = true;
  try {
    const saved = await saveAiConfig({
      provider: provider.value,
      base_url: baseUrl.value.trim(),
      model: model.value.trim(),
      api_key: apiKey.value.trim() ? apiKey.value.trim() : undefined,
    });
    aiConfig.value = saved;
    fillFromConfig(saved);
    await refreshAiState();
    showLrToast("AI 服务配置已保存");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function runTest(): Promise<void> {
  if (testing.value) return;
  error.value = "";
  testing.value = true;
  testResult.value = null;
  try {
    testResult.value = await testAiConfig({
      provider: provider.value,
      base_url: baseUrl.value.trim() || undefined,
      model: model.value.trim() || undefined,
      api_key: apiKey.value.trim() ? apiKey.value.trim() : undefined,
    });
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    testing.value = false;
  }
}

async function clearConfig(): Promise<void> {
  if (clearing.value) return;
  clearing.value = true;
  error.value = "";
  try {
    await deleteAiConfig();
    aiConfig.value = null;
    provider.value = "openai_compatible";
    baseUrl.value = "";
    model.value = "";
    apiKey.value = "";
    testResult.value = null;
    await refreshAiState();
    showLrToast("已清除 AI 服务配置");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    clearing.value = false;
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
    <LrErrorState v-if="error && !profile" :message="error" @retry="load"/>
    <LrCard v-if="loading" padding="lg"><p class="lr-caption">正在读取设置…</p></LrCard>
    <template v-else>
      <LrCard padding="lg">
        <h2>账号</h2>
        <p class="lr-muted">{{ profile?.display_name || "Learner" }} · {{ profile?.email || "" }}</p>
      </LrCard>

      <LrCard padding="lg">
        <div class="settings-head">
          <h2>AI 服务</h2>
          <LrBadge :tone="aiBadge.tone">{{ aiBadge.text }}</LrBadge>
        </div>
        <p class="lr-muted">{{ aiStatus?.reason || (aiStatus?.model ? `当前模型：${aiStatus.model}` : "尚未配置 AI 服务") }}</p>
        <p class="lr-caption">配置你自己的模型服务商与密钥。密钥加密保存在服务端，页面与接口只回显末四位；AI 不可用时，手动任务、自评、复习和记录仍可用。</p>
        <p v-if="error" class="settings-test is-fail" role="alert">{{ error }}</p>

        <div class="settings-form">
          <LrSelect
            id="ai-provider"
            label="服务商"
            :model-value="provider"
            :options="providerOptions"
            @update="onProviderChange"
          />
          <LrInput
            id="ai-base-url"
            label="Base URL"
            :model-value="baseUrl"
            placeholder="https://api.deepseek.com"
            hint="OpenAI 兼容端点，通常不含 /chat/completions"
            @update="baseUrl = $event"
          />
          <LrInput
            id="ai-model"
            label="模型"
            :model-value="model"
            placeholder="deepseek-chat"
            @update="model = $event"
          />
          <LrInput
            id="ai-api-key"
            label="API Key"
            type="password"
            :model-value="apiKey"
            placeholder="留空则不修改已保存的密钥"
            :hint="keyHint"
            @update="apiKey = $event"
          />
        </div>

        <div class="settings-actions">
          <LrButton variant="primary" :loading="saving" @click="save">保存配置</LrButton>
          <LrButton variant="secondary" :loading="testing" @click="runTest">测试连接</LrButton>
          <LrButton v-if="aiConfig?.configured" variant="ghost" :loading="clearing" @click="clearConfig">清除配置</LrButton>
        </div>

        <p v-if="testResult" :class="['settings-test', testResult.ok ? 'is-ok' : 'is-fail']" role="status">
          <template v-if="testResult.ok">连接成功 · 模型 {{ testResult.model }} · {{ testResult.latency_ms }}ms</template>
          <template v-else>连接失败：{{ testResult.reason || "未知原因" }}</template>
        </p>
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
.settings-form { display: grid; gap: 12px; margin-top: 16px; }
.settings-actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 14px; }
.settings-test { margin: 12px 0 0; font-size: 12px; }
.settings-test.is-ok { color: var(--lr-success, #1a7f37); }
.settings-test.is-fail { color: var(--lr-danger); }
</style>
