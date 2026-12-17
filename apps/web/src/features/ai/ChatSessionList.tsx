import { formatDateTime } from "../../shared/lib/date";
import { secondaryButtonClass } from "../../shared/ui/styles";
import type { ChatSession } from "./api";

export function ChatSessionList({
  sessions,
  activeSessionId,
  timeZone,
  disabled,
  aiExcluded,
  scopeLabel = "只看当前项目",
  onCreate,
  onSelect,
  onDelete,
}: {
  sessions: ChatSession[];
  activeSessionId: string | null;
  timeZone: string;
  disabled: boolean;
  aiExcluded: boolean;
  scopeLabel?: string;
  onCreate: () => void;
  onSelect: (sessionId: string) => void;
  onDelete: (session: ChatSession) => void;
}) {
  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-2">
        <div>
          <h2 className="text-base font-semibold text-slate-950">会话</h2>
          <p className="mt-1 text-xs text-slate-500">{scopeLabel}</p>
        </div>
        <button
          type="button"
          className={`${secondaryButtonClass} px-3 py-1.5 text-xs`}
          onClick={onCreate}
          disabled={disabled || aiExcluded}
        >
          新建对话
        </button>
      </div>

      {sessions.length === 0 ? (
        <p className="rounded-xl border border-dashed border-slate-300 bg-slate-50 px-3 py-4 text-xs leading-5 text-slate-500">
          还没有历史会话。提问后会在这里自动保存。
        </p>
      ) : (
        <ul className="space-y-1.5">
          {sessions.map((session) => {
            const active = session.id === activeSessionId;
            return (
              <li key={session.id}>
                <div
                  className={`flex items-start gap-1 rounded-xl border px-2 py-2 transition-colors ${
                    active
                      ? "border-emerald-200 bg-emerald-50"
                      : "border-transparent hover:bg-slate-50"
                  }`}
                >
                  <button
                    type="button"
                    onClick={() => onSelect(session.id)}
                    disabled={disabled}
                    className="min-w-0 flex-1 rounded-lg px-1 py-0.5 text-left disabled:cursor-not-allowed disabled:opacity-60"
                    aria-current={active ? "true" : undefined}
                  >
                    <span
                      className={`block truncate text-sm font-medium ${
                        active ? "text-emerald-900" : "text-slate-700"
                      }`}
                      title={session.title}
                    >
                      {session.title}
                    </span>
                    <span className="mt-1 block text-[11px] text-slate-500">
                      {formatDateTime(session.updatedAt, timeZone)}
                    </span>
                  </button>
                  <button
                    type="button"
                    onClick={() => onDelete(session)}
                    disabled={disabled}
                    className="shrink-0 rounded-md px-1.5 py-1 text-[11px] text-slate-400 transition-colors hover:bg-rose-50 hover:text-rose-700 disabled:cursor-not-allowed disabled:opacity-50"
                    aria-label={`删除会话「${session.title}」`}
                    title="删除会话"
                  >
                    删
                  </button>
                </div>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
