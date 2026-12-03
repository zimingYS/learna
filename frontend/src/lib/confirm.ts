import {reactive} from "vue";

export interface ConfirmOptions {
  title: string;
  message?: string;
  confirmLabel?: string;
  cancelLabel?: string;
  tone?: "primary" | "danger";
}

interface ConfirmState extends ConfirmOptions {
  open: boolean;
  resolve: ((confirmed: boolean) => void) | null;
}

const DEFAULT_OPTIONS: ConfirmOptions = {
  title: "",
  message: "",
  confirmLabel: "确认",
  cancelLabel: "取消",
  tone: "primary",
};

export const confirmState = reactive<ConfirmState>({
  ...DEFAULT_OPTIONS,
  open: false,
  resolve: null,
});

export function confirmAction(options: ConfirmOptions): Promise<boolean> {
  confirmState.resolve?.(false);

  Object.assign(confirmState, DEFAULT_OPTIONS, options, {
    open: true,
    resolve: null,
  });

  return new Promise<boolean>((resolve) => {
    confirmState.resolve = resolve;
  });
}

export function settleConfirm(confirmed: boolean): void {
  confirmState.open = false;
  confirmState.resolve?.(confirmed);
  confirmState.resolve = null;
}
