import {defineStore} from "pinia";
import {computed, ref} from "vue";
import {
  cancelTimer,
  fetchCurrentTimer,
  finishTimer,
  type FinishTimerInput,
  pauseTimer,
  resumeTimer,
  type SessionTimerItem,
  startTimer,
  type StartTimerInput,
} from "../api/sessionTimer";
import type {SessionDetailItem} from "../api/sessions";
import {describeError} from "../api/http";

export const useSessionTimerStore = defineStore("session-timer", () => {
  const timer = ref<SessionTimerItem | null>(null);
  const loading = ref(false);
  const error = ref("");
  const fetchedAt = ref(Date.now());
  const now = ref(Date.now());
  const lastFinished = ref<SessionDetailItem | null>(null);
  let ticker: number | null = null;

  const elapsedSeconds = computed(() => {
    if (!timer.value) return 0;
    const running =
      timer.value.state === "running"
        ? Math.max(0, Math.floor((now.value - fetchedAt.value) / 1000))
        : 0;
    return timer.value.effective_seconds + running;
  });

  const active = computed(() => timer.value !== null);

  function ensureTicker(): void {
    if (ticker !== null) return;
    ticker = window.setInterval(() => {
      now.value = Date.now();
    }, 1000);
  }

  async function load(): Promise<void> {
    loading.value = true;
    error.value = "";
    try {
      timer.value = await fetchCurrentTimer();
      fetchedAt.value = Date.now();
      now.value = fetchedAt.value;
      ensureTicker();
    } catch (cause: unknown) {
      error.value = describeError(cause);
    } finally {
      loading.value = false;
    }
  }

  async function start(input: StartTimerInput): Promise<boolean> {
    error.value = "";
    try {
      timer.value = await startTimer(input);
      fetchedAt.value = Date.now();
      now.value = fetchedAt.value;
      ensureTicker();
      return true;
    } catch (cause: unknown) {
      error.value = describeError(cause);
      return false;
    }
  }

  async function pause(): Promise<void> {
    if (!timer.value) return;
    try {
      timer.value = await pauseTimer(timer.value.id);
      fetchedAt.value = Date.now();
    } catch (cause: unknown) {
      error.value = describeError(cause);
    }
  }

  async function resume(): Promise<void> {
    if (!timer.value) return;
    try {
      timer.value = await resumeTimer(timer.value.id);
      fetchedAt.value = Date.now();
      now.value = fetchedAt.value;
    } catch (cause: unknown) {
      error.value = describeError(cause);
    }
  }

  async function finish(input: FinishTimerInput): Promise<SessionDetailItem | null> {
    if (!timer.value) return null;
    try {
      const session = await finishTimer(timer.value.id, input);
      lastFinished.value = session;
      timer.value = null;
      return session;
    } catch (cause: unknown) {
      error.value = describeError(cause);
      return null;
    }
  }

  async function cancel(): Promise<void> {
    if (!timer.value) return;
    try {
      await cancelTimer(timer.value.id);
      timer.value = null;
    } catch (cause: unknown) {
      error.value = describeError(cause);
    }
  }

  return {
    timer,
    loading,
    error,
    elapsedSeconds,
    active,
    lastFinished,
    load,
    start,
    pause,
    resume,
    finish,
    cancel,
  };
});