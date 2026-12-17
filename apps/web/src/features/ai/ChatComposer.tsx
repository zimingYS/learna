import type { KeyboardEvent } from "react";

import { primaryButtonClass, textareaClass } from "../../shared/ui/styles";

export function ChatComposer({
  value,
  onChange,
  onSubmit,
  disabled,
  streaming,
  placeholder = "基于当前项目数据提问，例如：我这周的学习计划完成得怎么样？",
  scopeHint = "回答只基于当前项目数据",
}: {
  value: string;
  onChange: (value: string) => void;
  onSubmit: () => void;
  disabled: boolean;
  streaming: boolean;
  placeholder?: string;
  scopeHint?: string;
}) {
  const unavailable = disabled || streaming || value.trim().length === 0;

  function handleKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      if (!unavailable) {
        onSubmit();
      }
    }
  }

  return (
    <form
      className="border-t border-slate-100 p-4"
      onSubmit={(event) => {
        event.preventDefault();
        if (!unavailable) {
          onSubmit();
        }
      }}
    >
      <label htmlFor="ai-chat-input" className="sr-only">
        输入问题
      </label>
      <textarea
        id="ai-chat-input"
        className={`${textareaClass} min-h-[88px] resize-y`}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={handleKeyDown}
        placeholder={placeholder}
        disabled={disabled || streaming}
        rows={3}
      />
      <div className="mt-3 flex flex-wrap items-center justify-between gap-3">
        <p className="text-xs leading-5 text-slate-500">
          Enter 发送 · Shift+Enter 换行 · {scopeHint}
        </p>
        <button
          type="submit"
          className={primaryButtonClass}
          disabled={unavailable}
        >
          {streaming ? "生成中…" : "发送"}
        </button>
      </div>
    </form>
  );
}
