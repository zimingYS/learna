import {reactive} from "vue";

export type LrToastTone = "success" | "error" | "info";

export interface LrToastItem {
  id: number;
  message: string;
  tone: LrToastTone;
}

let nextId = 1;

export const lrToasts = reactive<LrToastItem[]>([]);

export function showLrToast(message: string, tone: LrToastTone = "success"): void {
  const id = nextId++;
  lrToasts.push({id, message, tone});
  window.setTimeout(() => {
    const index = lrToasts.findIndex((item) => item.id === id);
    if (index >= 0) lrToasts.splice(index, 1);
  }, 3200);
}
