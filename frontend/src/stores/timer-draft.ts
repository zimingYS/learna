export interface TimerDraftState {
  firstStartedAt: number | null;
  runStartedAt: number | null;
  accumulatedMs: number;
}

interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

const TIMER_DRAFT_KEY = "learna_timer_draft_v1";

/** 仅恢复本地未提交计时；不产生 LearningSession，也不代表服务端已有记录。 */
export function loadTimerDraft(storage?: StorageLike): TimerDraftState {
  const empty: TimerDraftState = {firstStartedAt: null, runStartedAt: null, accumulatedMs: 0};
  const store = storage ?? globalThis.localStorage;

  if (!store) {
    return empty;
  }

  try {
    const raw = store.getItem(TIMER_DRAFT_KEY);
    if (!raw) {
      return empty;
    }

    const parsed = JSON.parse(raw) as Partial<TimerDraftState>;
    return {
      firstStartedAt: typeof parsed.firstStartedAt === "number" ? parsed.firstStartedAt : null,
      runStartedAt: typeof parsed.runStartedAt === "number" ? parsed.runStartedAt : null,
      accumulatedMs: typeof parsed.accumulatedMs === "number" && parsed.accumulatedMs >= 0
        ? parsed.accumulatedMs
        : 0,
    };
  } catch {
    return empty;
  }
}

export function saveTimerDraft(state: TimerDraftState, storage?: StorageLike): void {
  const store = storage ?? globalThis.localStorage;
  if (!store) {
    return;
  }

  if (state.firstStartedAt === null) {
    store.removeItem(TIMER_DRAFT_KEY);
    return;
  }

  store.setItem(TIMER_DRAFT_KEY, JSON.stringify(state));
}

export function clearTimerDraft(storage?: StorageLike): void {
  (storage ?? globalThis.localStorage)?.removeItem(TIMER_DRAFT_KEY);
}
