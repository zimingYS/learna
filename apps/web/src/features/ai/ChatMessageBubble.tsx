import type { ReactNode } from "react";
import { Link } from "react-router-dom";

import { formatDateTime } from "../../shared/lib/date";
import type { ChatMessage, Citation } from "./api";

function CitationLink({
  citation,
  children,
  className,
}: {
  citation: Citation;
  children: ReactNode;
  className: string;
}) {
  if (citation.href.startsWith("/")) {
    return (
      <Link to={citation.href} title={citation.label} className={className}>
        {children}
      </Link>
    );
  }

  return (
    <a
      href={citation.href}
      target="_blank"
      rel="noreferrer"
      title={citation.label}
      className={className}
    >
      {children}
    </a>
  );
}

function renderAssistantText(content: string, citations: Citation[]): ReactNode[] {
  const byIndex = new Map(citations.map((citation) => [citation.index, citation]));
  const parts = content.split(/(\[\d+\])/g);

  return parts.map((part, index) => {
    const match = /^\[(\d+)\]$/.exec(part);
    const citation = match ? byIndex.get(Number(match[1])) : undefined;

    if (citation) {
      return (
        <CitationLink
          key={`${index}-${part}`}
          citation={citation}
          className="mx-0.5 inline-flex items-center rounded-md bg-emerald-50 px-1.5 py-0.5 align-baseline text-[11px] font-semibold text-emerald-700 transition-colors hover:bg-emerald-100"
        >
          {part}
        </CitationLink>
      );
    }

    return <span key={`${index}-text`}>{part}</span>;
  });
}

export function ChatMessageBubble({
  message,
  timeZone,
}: {
  message: ChatMessage;
  timeZone: string;
}) {
  const isUser = message.role === "user";

  return (
    <li className={`flex ${isUser ? "justify-end" : "justify-start"}`}>
      <div className={`max-w-[88%] sm:max-w-[80%] ${isUser ? "items-end" : "items-start"}`}>
        <div
          className={
            isUser
              ? "whitespace-pre-wrap break-words rounded-2xl rounded-br-md bg-emerald-600 px-4 py-3 text-sm leading-6 text-white shadow-sm"
              : "rounded-2xl rounded-bl-md border border-slate-200 bg-white px-4 py-3 text-sm leading-6 text-slate-800 shadow-sm"
          }
        >
          <div className="whitespace-pre-wrap break-words">
            {isUser ? message.content : renderAssistantText(message.content, message.citations)}
          </div>

          {!isUser && message.citations.length > 0 ? (
            <div className="mt-3 border-t border-slate-100 pt-2.5">
              <p className="text-[11px] font-semibold uppercase tracking-wide text-slate-400">
                来源
              </p>
              <div className="mt-1.5 flex flex-wrap gap-1.5">
                {message.citations.map((citation) => (
                  <CitationLink
                    key={`${citation.index}-${citation.id}-${citation.type}`}
                    citation={citation}
                    className="inline-flex max-w-full items-center gap-1 rounded-lg border border-slate-200 bg-slate-50 px-2 py-1 text-[11px] font-medium text-slate-600 transition-colors hover:border-emerald-200 hover:bg-emerald-50 hover:text-emerald-700"
                  >
                    <span className="shrink-0 font-semibold">[{citation.index}]</span>
                    <span className="truncate">{citation.label}</span>
                  </CitationLink>
                ))}
              </div>
            </div>
          ) : null}

          {!isUser && message.model ? (
            <p className="mt-2 text-[11px] text-slate-400">模型：{message.model}</p>
          ) : null}
        </div>
        <p className={`mt-1 text-[11px] text-slate-400 ${isUser ? "text-right" : ""}`}>
          {formatDateTime(message.createdAt, timeZone)}
        </p>
      </div>
    </li>
  );
}
