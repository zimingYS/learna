import {describe, expect, it} from "vitest";
import {clearTimerDraft, loadTimerDraft, saveTimerDraft} from "../src/stores/timer-draft.ts";

function createStorage() {
  const data = new Map<string, string>();
  return {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => {
      data.set(key, value);
    },
    removeItem: (key: string) => {
      data.delete(key);
    },
  };
}

describe("计时本地草稿", () => {
  it("保存后可恢复未提交的计时区间与累计值", () => {
    const storage = createStorage();
    saveTimerDraft({firstStartedAt: 100, runStartedAt: 200, accumulatedMs: 3000}, storage);
    expect(loadTimerDraft(storage)).toEqual({
      firstStartedAt: 100,
      runStartedAt: 200,
      accumulatedMs: 3000,
    });
  });

  it("重置会清除草稿；损坏 JSON 返回空草稿", () => {
    const storage = createStorage();
    saveTimerDraft({firstStartedAt: 100, runStartedAt: null, accumulatedMs: 100}, storage);
    clearTimerDraft(storage);
    expect(loadTimerDraft(storage).firstStartedAt).toBeNull();

    storage.setItem("learna_timer_draft_v1", "{bad");
    expect(loadTimerDraft(storage)).toEqual({
      firstStartedAt: null,
      runStartedAt: null,
      accumulatedMs: 0,
    });
  });
});
