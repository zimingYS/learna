<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useRouter} from "vue-router";
import {describeError} from "../../api/http";
import {useSessionTimerStore} from "../../stores/sessionTimer";
import LrButton from "../components/LrButton.vue";
import LrDrawer from "../components/LrDrawer.vue";
import LrInput from "../components/LrInput.vue";
import {showLrToast} from "../components/lrToast";

const store = useSessionTimerStore();
const router = useRouter();
const open = ref(false);
const finishing = ref(false);
const error = ref("");
const summary = ref("");
const problems = ref("");
const durationOverride = ref("");

const elapsedLabel = computed(() => {
  const total = store.elapsedSeconds;
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  return [hours, minutes, seconds].map((value) => String(value).padStart(2, "0")).join(":");
});

const timerTitle = computed(() => store.timer?.title || "未命名学习");

async function finish(): Promise<void> {
  if (finishing.value || !store.timer) return;
  finishing.value = true;
  error.value = "";
  try {
    const session = await store.finish({
      summary: summary.value.trim() || null,
      problems: problems.value.trim() || null,
      duration_minutes: durationOverride.value ? Number(durationOverride.value) : undefined,
    });
    if (!session) {
      error.value = store.error || "结束学习失败";
      return;
    }
    showLrToast("学习记录已保存");
    open.value = false;
    summary.value = "";
    problems.value = "";
    durationOverride.value = "";
    await router.push({path: "/records", query: {session: session.id}});
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    finishing.value = false;
  }
}

onMounted(() => {
  void store.load();
});
</script>

<template>
  <button v-if="store.timer" class="timer-pill" type="button" @click="open = true">
    <span :class="['timer-dot', `timer-dot--${store.timer.state}`]" aria-hidden="true"/>
    <span class="timer-pill__title">{{ timerTitle }}</span>
    <strong>{{ elapsedLabel }}</strong>
  </button>

  <LrDrawer :open="open" title="学习计时器" description="暂停时间不计入有效学习时长。" @close="open = false">
    <div v-if="store.timer" class="timer-panel">
      <div class="timer-hero">
        <span :class="['timer-state', `timer-state--${store.timer.state}`]">
          {{ store.timer.state === "running" ? "计时中" : "已暂停" }}
        </span>
        <strong>{{ elapsedLabel }}</strong>
        <p>{{ timerTitle }}</p>
        <p v-if="store.timer.primary_project_id" class="lr-caption">已关联项目与学习内容</p>
      </div>
      <div class="timer-actions">
        <LrButton v-if="store.timer.state === 'running'" variant="secondary" @click="store.pause()">暂停</LrButton>
        <LrButton v-else variant="primary" @click="store.resume()">继续学习</LrButton>
        <LrButton variant="ghost" @click="open = false">收起</LrButton>
      </div>

      <div class="finish-form">
        <h3>结束本次学习</h3>
        <label class="lr-field">
          <span class="lr-field__label">本次学习总结（可选）</span>
          <textarea v-model="summary" class="timer-textarea" rows="4" placeholder="记录今天学习了什么、理解了什么"/>
        </label>
        <label class="lr-field">
          <span class="lr-field__label">遇到的问题（可选）</span>
          <textarea v-model="problems" class="timer-textarea" rows="3" placeholder="还有哪些疑问需要继续学习"/>
        </label>
        <LrInput
          id="timer-duration"
          v-model="durationOverride"
          label="修正实际学习时长（分钟，可选）"
          type="number"
          placeholder="留空则按服务端计时自动计算"
        />
        <p v-if="error" class="form-error" role="alert">{{ error }}</p>
        <LrButton variant="primary" :loading="finishing" @click="finish">保存学习记录</LrButton>
      </div>
    </div>
  </LrDrawer>
</template>

<style scoped>
.timer-pill {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 7px 10px;
  border: 1px solid var(--lr-border);
  border-radius: 999px;
  background: var(--lr-surface);
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  cursor: pointer;
}

.timer-pill strong {
  color: var(--lr-brand-strong);
  font-variant-numeric: tabular-nums;
}

.timer-pill__title {
  overflow: hidden;
  max-width: 120px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.timer-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--lr-brand);
}

.timer-dot--paused {
  background: var(--lr-warning, #d98c2b);
}

.timer-panel {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.timer-hero {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 16px;
  border-radius: var(--lr-radius-md);
  background: var(--lr-brand-soft);
}

.timer-hero strong {
  color: var(--lr-brand-strong);
  font-family: var(--lr-font-display);
  font-size: 2.2rem;
  font-weight: 800;
  font-variant-numeric: tabular-nums;
}

.timer-hero p {
  margin: 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.timer-state {
  align-self: flex-start;
  padding: 2px 8px;
  border-radius: 999px;
  background: var(--lr-brand);
  color: #fff;
  font-size: var(--lr-text-xs);
}

.timer-state--paused {
  background: var(--lr-warning, #d98c2b);
}

.timer-actions {
  display: flex;
  gap: 8px;
}

.finish-form {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-top: 14px;
  border-top: 1px solid var(--lr-border-soft);
}

.finish-form h3 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
}

.timer-textarea {
  width: 100%;
  padding: 9px 10px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-sm);
  resize: vertical;
}

.timer-textarea:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.form-error {
  margin: 0;
  color: var(--lr-danger);
  font-size: var(--lr-text-sm);
}
</style>