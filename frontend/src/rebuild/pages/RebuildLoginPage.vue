<script setup lang="ts">
import {onMounted, ref} from "vue";
import {useRouter} from "vue-router";
import {ApiError} from "../../api/http";
import {useAuthStore} from "../../stores/auth";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrInput from "../components/LrInput.vue";

const router = useRouter();
const authStore = useAuthStore();
const isRegister = ref(false);
const email = ref("");
const password = ref("");
const displayName = ref("");
const error = ref("");
const submitting = ref(false);

async function submit(): Promise<void> {
  if (submitting.value) return;
  submitting.value = true;
  error.value = "";
  try {
    if (isRegister.value) {
      await authStore.register({email: email.value, password: password.value, display_name: displayName.value});
    } else {
      await authStore.login({email: email.value, password: password.value});
    }
    await router.push("/dashboard");
  } catch (cause: unknown) {
    if (cause instanceof ApiError && cause.status === 401) {
      error.value = "邮箱或密码错误";
    } else {
      error.value = cause instanceof ApiError ? cause.message : "请求失败，请稍后重试";
    }
  } finally {
    submitting.value = false;
  }
}

function toggleMode(): void {
  isRegister.value = !isRegister.value;
  error.value = "";
}

onMounted(() => {
  if (authStore.isLoggedIn) void router.push("/dashboard");
});
</script>

<template>
  <main class="lr-root login-page">
    <LrCard padding="lg" class="login-card">
      <div class="login-brand">
        <span class="login-mark" aria-hidden="true">
          <svg fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.7" viewBox="0 0 24 24">
            <path d="M3 8.5 12 4l9 4.5-9 4.5-9-4.5Z"/>
            <path d="M7 11v4.6c0 1.3 2.2 2.4 5 2.4s5-1.1 5-2.4V11"/>
          </svg>
        </span>
        <span>Learna</span>
      </div>

      <h1>{{ isRegister ? "创建账号" : "回到学习工作台" }}</h1>
      <p class="login-copy">{{ isRegister ? "创建账号，建立你的第一个学习项目。" : "登录后继续你的学习记录与复习队列。" }}</p>

      <form class="login-form" @submit.prevent="submit">
        <LrInput v-if="isRegister" id="rebuild-display-name" v-model="displayName" label="显示名称" required/>
        <LrInput id="rebuild-email" v-model="email" label="邮箱" type="email" required/>
        <LrInput id="rebuild-password" v-model="password" label="密码" type="password" required/>
        <p v-if="error" class="login-error" role="alert">{{ error }}</p>
        <LrButton variant="primary" block :loading="submitting" type="submit">{{ isRegister ? "注册" : "登录" }}</LrButton>
      </form>

      <button class="login-toggle" type="button" @click="toggleMode">
        {{ isRegister ? "已有账号？去登录" : "没有账号？去注册" }}
      </button>
    </LrCard>
  </main>
</template>

<style scoped>
.login-page {
  display: flex;
  min-height: 100vh;
  align-items: center;
  justify-content: center;
  padding: 24px;
  background:
    radial-gradient(circle at 20% 15%, rgb(15 110 86 / 8%), transparent 32%),
    var(--lr-canvas);
}

.login-card {
  width: min(420px, 100%);
  padding: 30px;
  border-radius: var(--lr-radius-md);
  box-shadow: var(--lr-shadow-md);
}

.login-brand {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 28px;
  color: var(--lr-ink);
  font-size: var(--lr-text-lg);
  font-weight: 500;
}

.login-mark {
  display: flex;
  width: 32px;
  height: 32px;
  align-items: center;
  justify-content: center;
  border-radius: 9px;
  background: var(--lr-brand);
  color: var(--lr-on-accent);
}

.login-mark svg {
  width: 19px;
  height: 19px;
}

.login-card h1 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-xl);
  font-weight: 500;
}

.login-copy {
  margin: 8px 0 24px;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-base);
  line-height: 1.65;
}

.login-form {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.login-error {
  margin: 0;
  color: var(--lr-danger);
  font-size: var(--lr-text-sm);
}

.login-toggle {
  margin-top: 18px;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-sm);
  cursor: pointer;
}
</style>
