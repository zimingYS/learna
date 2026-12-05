import {ref, watch, type Ref} from "vue";

const DRAFT_PREFIX = "learna:project-setup-draft:";

/**
 * 初始化步骤的本地草稿：只保存未提交的表单内容。
 * 已确认数据仍由正式业务接口保存；草稿不替代服务端数据。
 */
export function useSetupDraft<T>(key: string, state: Ref<T>) {
  const storageKey = `${DRAFT_PREFIX}${key}`;
  const ready = ref(false);

  function read(): T | null {
    try {
      const raw = localStorage.getItem(storageKey);
      if (!raw) return null;
      return JSON.parse(raw) as T;
    } catch {
      return null;
    }
  }

  function markReady(): void {
    ready.value = true;
  }

  function clear(): void {
    localStorage.removeItem(storageKey);
  }

  watch(
    state,
    (value) => {
      if (!ready.value) return;
      try {
        localStorage.setItem(storageKey, JSON.stringify(value));
      } catch {
        // 存储不可用时不影响页面使用
      }
    },
    {deep: true},
  );

  return {read, markReady, clear};
}