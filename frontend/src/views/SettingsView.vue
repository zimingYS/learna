<script setup lang="ts">
// 设置页：用户资料、修改密码、数据导出与账号注销。
import {computed, onMounted, ref} from "vue";
import {useRouter} from "vue-router";
import {useAuthStore} from "../stores/auth.ts";
import {describeError} from "../api/http";
import {
  changePassword,
  deleteAccount,
  exportAccount,
  fetchProfile,
  updateProfile,
  type UserProfile,
} from "../api/user";
import {fetchAiStatus, type AiStatus} from "../api/ai";

const router = useRouter();
const authStore = useAuthStore();

const profile = ref<UserProfile | null>(null);
const loading = ref(false);
const error = ref("");

const aiStatus = ref<AiStatus | null>(null);
const aiStatusLoading = ref(false);

const displayName = ref("");
const savingProfile = ref(false);
const profileNotice = ref("");

const currentPassword = ref("");
const newPassword = ref("");
const confirmPassword = ref("");
const savingPassword = ref(false);
const passwordNotice = ref("");

const exporting = ref(false);
const exportNotice = ref("");

const deletePassword = ref("");
const confirmEmail = ref("");
const deleting = ref(false);
const deleteError = ref("");

const emailMatches = computed(() => {
  const email = profile.value?.email;
  return Boolean(email) && confirmEmail.value.trim() === email;
});

async function loadProfile(): Promise<void> {
  loading.value = true;
  error.value = "";

  try {
    profile.value = await fetchProfile();
    displayName.value = profile.value.display_name;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function loadAiStatus(): Promise<void> {
  aiStatusLoading.value = true;
  try {
    aiStatus.value = await fetchAiStatus();
  } catch {
    aiStatus.value = {available: false, model: null, reason: "AI 服务状态查询失败，核心学习功能不受影响"};
  } finally {
    aiStatusLoading.value = false;
  }
}

async function saveProfile(): Promise<void> {
  if (savingProfile.value) {
    return;
  }

  savingProfile.value = true;
  profileNotice.value = "";

  try {
    const updated = await updateProfile({display_name: displayName.value});
    profile.value = updated;
    displayName.value = updated.display_name;
    authStore.setDisplayName(updated.display_name);
    profileNotice.value = "资料已保存";
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    savingProfile.value = false;
  }
}

async function savePassword(): Promise<void> {
  if (savingPassword.value) {
    return;
  }

  if (newPassword.value !== confirmPassword.value) {
    error.value = "两次输入的新密码不一致";
    return;
  }

  savingPassword.value = true;
  passwordNotice.value = "";
  error.value = "";

  try {
    await changePassword({
      current_password: currentPassword.value,
      new_password: newPassword.value,
    });
    currentPassword.value = "";
    newPassword.value = "";
    confirmPassword.value = "";
    passwordNotice.value = "密码已更新，下次登录请使用新密码";
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    savingPassword.value = false;
  }
}

async function downloadExport(): Promise<void> {
  if (exporting.value) {
    return;
  }

  exporting.value = true;
  exportNotice.value = "";
  error.value = "";

  try {
    const data = await exportAccount();
    const blob = new Blob([JSON.stringify(data, null, 2)], {
      type: "application/json",
    });
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    const date = data.exported_at.slice(0, 10);
    link.href = url;
    link.download = `learna-export-${date}.json`;
    link.click();
    // 部分浏览器在 click 同步返回后才真正开始下载，延迟回收避免空文件。
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
    exportNotice.value = "数据快照已下载";
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    exporting.value = false;
  }
}

async function removeAccount(): Promise<void> {
  if (deleting.value || !emailMatches.value) {
    return;
  }

  deleting.value = true;
  deleteError.value = "";

  try {
    await deleteAccount({
      password: deletePassword.value,
      confirm_email: confirmEmail.value.trim(),
    });
    authStore.logout();
    await router.push("/login");
  } catch (cause: unknown) {
    deleteError.value = describeError(cause);
  } finally {
    deleting.value = false;
  }
}

onMounted(() => {
  void loadProfile();
  void loadAiStatus();
});
</script>

<template>
  <main class="settings-page">
    <div class="settings-container">
      <header class="page-header">
        <h1>设置</h1>
        <p>管理个人资料、登录密码与账号数据。邮箱是账号唯一标识，当前版本不支持修改。</p>
      </header>

      <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
      <p v-if="loading" class="panel-state">加载中…</p>

      <section v-if="error && !profile && !loading" class="panel panel-state">
        <p>个人资料未能加载，可能是网络或会话问题。</p>
        <button class="primary-btn" type="button" @click="loadProfile">重新加载资料</button>
      </section>

      <template v-if="profile">
        <section class="panel">
          <header class="panel-head">
            <h2>个人资料</h2>
            <p>显示名称会出现在导航与各类记录中，长度 1–100 个字符。</p>
          </header>

          <form class="form-grid" @submit.prevent="saveProfile">
            <label class="field">
              <span>邮箱</span>
              <input :value="profile.email" disabled type="email"/>
            </label>
            <label class="field">
              <span>显示名称</span>
              <input v-model="displayName" maxlength="100" required type="text"/>
            </label>
            <div class="form-actions">
              <button class="primary-btn" :disabled="savingProfile" type="submit">
                {{ savingProfile ? "保存中…" : "保存资料" }}
              </button>
              <span v-if="profileNotice" class="notice" role="status">{{ profileNotice }}</span>
            </div>
          </form>
        </section>

        <section class="panel">
          <header class="panel-head">
            <h2>修改密码</h2>
            <p>新密码至少 8 个字符；修改后旧密码立即失效。</p>
          </header>

          <form class="form-grid" @submit.prevent="savePassword">
            <label class="field">
              <span>当前密码</span>
              <input v-model="currentPassword" autocomplete="current-password" required type="password"/>
            </label>
            <label class="field">
              <span>新密码</span>
              <input v-model="newPassword" autocomplete="new-password" minlength="8" required type="password"/>
            </label>
            <label class="field">
              <span>确认新密码</span>
              <input v-model="confirmPassword" autocomplete="new-password" minlength="8" required type="password"/>
            </label>
            <div class="form-actions">
              <button class="primary-btn" :disabled="savingPassword" type="submit">
                {{ savingPassword ? "更新中…" : "更新密码" }}
              </button>
              <span v-if="passwordNotice" class="notice" role="status">{{ passwordNotice }}</span>
            </div>
          </form>
        </section>

        <section class="panel">
          <header class="panel-head">
            <h2>AI 服务</h2>
            <p>
              AI 分析、AI 提案等能力由服务器端统一配置，密钥仅保存在服务端，此处不显示也不接收任何 API Key。
            </p>
          </header>

          <p v-if="aiStatusLoading" class="panel-state">检测中…</p>
          <div v-else class="ai-status">
            <span class="ai-badge" :class="{'ai-badge--ok': aiStatus?.available}">
              {{ aiStatus?.available ? "已就绪" : "尚未配置 / 不可用" }}
            </span>
            <span v-if="aiStatus?.available" class="ai-detail">模型：{{ aiStatus.model ?? "—" }}</span>
            <span v-else class="ai-detail">{{ aiStatus?.reason ?? "AI 服务当前不可用" }}</span>
          </div>
          <p class="ai-note">即使 AI 服务不可用，学习记录、项目、复习、练习等核心功能仍可正常使用。</p>
        </section>

        <section class="panel">
          <header class="panel-head">
            <h2>导出个人数据</h2>
            <p>下载一份 JSON 快照，包含账号资料与项目、内容、学习活动、练习、成果等本人数据。</p>
          </header>

          <div class="form-actions">
            <button class="secondary-btn" :disabled="exporting" type="button" @click="downloadExport">
              {{ exporting ? "打包中…" : "下载数据快照" }}
            </button>
            <span v-if="exportNotice" class="notice" role="status">{{ exportNotice }}</span>
          </div>
        </section>

        <section class="panel danger-panel">
          <header class="panel-head">
            <h2>注销账号</h2>
            <p>
              注销会永久删除账号与全部学习数据，无法恢复。请输入当前密码并再次输入完整邮箱以确认。
            </p>
          </header>

          <form class="form-grid" @submit.prevent="removeAccount">
            <label class="field">
              <span>当前密码</span>
              <input v-model="deletePassword" autocomplete="current-password" required type="password"/>
            </label>
            <label class="field">
              <span>确认邮箱（{{ profile.email }}）</span>
              <input v-model="confirmEmail" autocomplete="off" required type="email"/>
            </label>
            <p v-if="deleteError" class="error-banner" role="alert">{{ deleteError }}</p>
            <div class="form-actions">
              <button class="danger-btn" :disabled="deleting || !emailMatches" type="submit">
                {{ deleting ? "注销中…" : "永久注销账号" }}
              </button>
            </div>
          </form>
        </section>
      </template>
    </div>
  </main>
</template>

<style scoped>
.settings-page {
  min-height: 100%;
  color: var(--ink-1);
}

.settings-container {
  width: 100%;
  max-width: var(--page-width-s);
  margin: 0 auto;
}

.page-header h1 {
  margin: 0 0 8px;
  font-size: 25px;
  font-weight: 700;
  letter-spacing: -0.4px;
}

.page-header p {
  max-width: 720px;
  margin: 0 0 18px;
  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.8;
}

.panel {
  padding: 20px 22px;
  margin-bottom: 16px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.danger-panel {
  border-color: #f2d7d9;
}

.panel-head h2 {
  margin: 0 0 4px;
  font-size: 16px;
  font-weight: 650;
}

.panel-head p {
  margin: 0 0 14px;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.panel-state {
  color: var(--ink-3);
  font-size: 13px;
}

.form-grid {
  display: grid;
  gap: 12px;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  color: var(--ink-2);
  font-size: 12.5px;
}

.field input {
  min-height: 38px;
  padding: 0 11px;
  border: 1px solid var(--line-strong);
  border-radius: 8px;
  background: var(--surface);
  color: var(--ink-1);
  font: inherit;
}

.field input:disabled {
  background: var(--surface-sunken);
  color: var(--ink-3);
}

.form-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
  margin-top: 4px;
}

.primary-btn,
.secondary-btn,
.danger-btn {
  min-height: 38px;
  padding: 0 16px;
  border: 1px solid transparent;
  border-radius: var(--radius-pill);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.primary-btn {
  background: var(--brand);
  color: #fff;
}

.secondary-btn {
  border-color: var(--line-strong);
  background: var(--surface);
  color: var(--ink-1);
}

.danger-btn {
  background: #c9434a;
  color: #fff;
}

.primary-btn:disabled,
.secondary-btn:disabled,
.danger-btn:disabled {
  cursor: not-allowed;
  opacity: 0.55;
}

.error-banner {
  padding: 10px 14px;
  margin: 0 0 14px;
  border: 1px solid var(--rose-line);
  border-radius: 10px;
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 13px;
}

.notice {
  color: var(--success-ink);
  font-size: 12.5px;
}

.ai-status {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  margin-bottom: 8px;
}

.ai-badge {
  padding: 3px 10px;
  border-radius: var(--radius-pill);
  background: var(--amber-soft);
  color: var(--amber-ink);
  font-size: 11.5px;
  font-weight: 650;
}

.ai-badge--ok {
  background: var(--green-soft);
  color: var(--green-ink);
}

.ai-detail {
  color: var(--ink-3);
  font-size: 12.5px;
}

.ai-note {
  margin: 0;
  color: var(--ink-4);
  font-size: 11.5px;
  line-height: 1.7;
}
</style>
