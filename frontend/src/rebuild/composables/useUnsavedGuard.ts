import {onBeforeUnmount, onMounted, type Ref} from "vue";

export function useUnsavedGuard(dirty: Ref<boolean>, message = "有未保存的修改，确定离开？"): void {
  function handleBeforeUnload(event: Event): void {
    if (!dirty.value) return;
    event.preventDefault();
    (event as unknown as {returnValue: string}).returnValue = message;
  }

  onMounted(() => window.addEventListener("beforeunload", handleBeforeUnload));
  onBeforeUnmount(() => window.removeEventListener("beforeunload", handleBeforeUnload));
}
