import { useEffect, useRef, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate, useParams } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import {
  deleteChatSession,
  getChatSession,
  listAccountChatSessions,
  listChatSessions,
  streamAccountChat,
  streamChat,
  type ChatMessage,
  type ChatSession,
  type ChatSessionDetail,
  type ChatStreamCallbacks,
} from "../../features/ai/api";
import { ChatComposer } from "../../features/ai/ChatComposer";
import { ChatMessageBubble } from "../../features/ai/ChatMessageBubble";
import { ChatSessionList } from "../../features/ai/ChatSessionList";
import { PendingChangeSets } from "../../features/ai/PendingChangeSets";
import { getProject } from "../../features/projects/api";
import { errorMessage, notFoundMessage } from "../../shared/lib/errors";
import { ConfirmDialog } from "../../shared/ui/Modal";
import { PageHeader } from "../../shared/ui/PageHeader";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { cardClass, secondaryButtonClass } from "../../shared/ui/styles";

const redactionLabels: Record<string, string> = {
  phone_number: "手机号",
  email: "邮箱",
  id_card: "证件号",
  bank_card: "银行卡",
  verification_code: "验证码",
  secret: "密钥/口令",
};

function redactionLabel(category: string): string {
  return redactionLabels[category] ?? category;
}

function sessionPath(projectId: string | undefined, sessionId: string): string {
  return projectId
    ? `/projects/${projectId}/ai/sessions/${sessionId}`
    : `/ai/sessions/${sessionId}`;
}

export function AiChatPage() {
  const { projectId, sessionId } = useParams();
  const accountMode = !projectId;
  const projectParam = projectId ?? "";
  const chatBasePath = accountMode ? "/ai" : `/projects/${projectParam}/ai`;
  const sessionsQueryKey = ["ai", "sessions", accountMode ? "account" : projectParam];
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const { user } = useAuth();
  const timeZone = user?.timezone ?? "UTC";

  const [input, setInput] = useState("");
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [streaming, setStreaming] = useState(false);
  const [streamingText, setStreamingText] = useState("");
  const [streamingStartedAt, setStreamingStartedAt] = useState<string | null>(null);
  const [streamError, setStreamError] = useState<string | null>(null);
  const [redactions, setRedactions] = useState<string[]>([]);
  const [createdSessionId, setCreatedSessionId] = useState<string | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<ChatSession | null>(null);
  const [deleteError, setDeleteError] = useState<string | null>(null);

  const abortRef = useRef<AbortController | null>(null);
  const messagesEndRef = useRef<HTMLDivElement | null>(null);
  const justCreatedSessionIdRef = useRef<string | null>(null);

  const projectQuery = useQuery({
    queryKey: ["project", projectParam],
    queryFn: () => getProject(projectParam),
    enabled: !accountMode,
  });

  const sessionsQuery = useQuery({
    queryKey: sessionsQueryKey,
    queryFn: () => (accountMode ? listAccountChatSessions() : listChatSessions(projectParam)),
  });

  const detailQuery = useQuery({
    queryKey: ["ai", "session", sessionId],
    queryFn: () => getChatSession(sessionId ?? ""),
    enabled: Boolean(sessionId),
  });

  const deleteMutation = useMutation({
    mutationFn: (targetId: string) => deleteChatSession(targetId),
    onSuccess: (_, deletedId) => {
      const wasCurrent = deletedId === sessionId || deletedId === createdSessionId;

      setDeleteTarget(null);
      setDeleteError(null);
      queryClient.removeQueries({ queryKey: ["ai", "session", deletedId] });
      void queryClient.invalidateQueries({ queryKey: sessionsQueryKey });

      if (deletedId === sessionId) {
        navigate(chatBasePath, { replace: true });
      }

      if (wasCurrent) {
        setCreatedSessionId(null);
        setMessages([]);
        setInput("");
        setStreamError(null);
        setRedactions([]);
        setStreamingText("");
        setStreamingStartedAt(null);
      }
    },
    onError: (caught) => {
      setDeleteError(errorMessage(caught));
    },
  });

  const project = projectQuery.data?.project;
  const aiExcluded = !accountMode && (project?.aiExcluded ?? false);
  const activeSessionId = sessionId ?? createdSessionId;
  const activeSession =
    activeSessionId === null
      ? null
      : (detailQuery.data?.session ??
        sessionsQuery.data?.find((session) => session.id === activeSessionId) ??
        null);

  useEffect(() => {
    setStreamingText("");
    setStreamError(null);
    setRedactions([]);
    setStreamingStartedAt(null);
    setInput("");

    if (!sessionId) {
      setMessages([]);
      return;
    }

    if (justCreatedSessionIdRef.current === sessionId) {
      justCreatedSessionIdRef.current = null;
      return;
    }

    justCreatedSessionIdRef.current = null;
    setMessages([]);
  }, [sessionId]);

  useEffect(() => {
    if (!sessionId || !detailQuery.data || streaming) {
      return;
    }

    setMessages(detailQuery.data.messages);
  }, [detailQuery.data, sessionId, streaming]);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ block: "end" });
  }, [messages, streamingText]);

  useEffect(() => {
    return () => abortRef.current?.abort();
  }, []);

  const projectPagePath = accountMode ? "/" : `/projects/${projectParam}`;

  function handleNewChat() {
    if (streaming || aiExcluded) {
      return;
    }

    abortRef.current?.abort();
    setCreatedSessionId(null);
    setMessages([]);
    setInput("");
    setStreamError(null);
    setRedactions([]);
    setStreamingText("");
    setStreamingStartedAt(null);

    if (sessionId) {
      navigate(chatBasePath);
    }
  }

  function handleSelectSession(targetId: string) {
    if (streaming || targetId === activeSessionId) {
      return;
    }

    setDeleteError(null);
    navigate(sessionPath(projectId, targetId));
  }

  function requestDelete(session: ChatSession) {
    setDeleteError(null);
    setDeleteTarget(session);
  }

  async function handleSend() {
    const text = input.trim();

    if (!text || streaming || (!accountMode && (!project || project.aiExcluded))) {
      return;
    }

    const requestSessionId = sessionId ?? createdSessionId;
    const baseMessages = messages;
    const optimisticUserId = `local-user-${Date.now()}`;
    const now = new Date().toISOString();
    const optimisticUser: ChatMessage = {
      id: optimisticUserId,
      role: "user",
      content: text,
      citations: [],
      model: null,
      createdAt: now,
    };

    const controller = new AbortController();
    abortRef.current = controller;

    const runState: {
      newSessionId: string | null;
      persistedUser: ChatMessage | null;
      terminal: boolean;
    } = {
      newSessionId: null,
      persistedUser: null,
      terminal: false,
    };

    function finalizeSession(assistantMessage: ChatMessage) {
      const finalSessionId = requestSessionId ?? runState.newSessionId;

      if (!finalSessionId) {
        return;
      }

      const finalMessages = [
        ...baseMessages,
        runState.persistedUser ?? optimisticUser,
        assistantMessage,
      ];
      const knownSession =
        detailQuery.data?.session ??
        sessionsQuery.data?.find((session) => session.id === finalSessionId);
      const sessionForCache: ChatSession = knownSession ?? {
        id: finalSessionId,
        projectId: accountMode ? null : projectParam,
        title: text.slice(0, 30),
        createdAt: now,
        updatedAt: new Date().toISOString(),
      };

      queryClient.setQueryData<ChatSessionDetail>(["ai", "session", finalSessionId], {
        session: sessionForCache,
        messages: finalMessages,
      });

      if (sessionId !== finalSessionId) {
        justCreatedSessionIdRef.current = finalSessionId;
        navigate(sessionPath(projectId, finalSessionId), { replace: true });
      }
    }

    setMessages((current) => [...current, optimisticUser]);
    setInput("");
    setStreaming(true);
    setStreamingText("");
    setStreamingStartedAt(now);
    setStreamError(null);
    setRedactions([]);

    const callbacks: ChatStreamCallbacks = {
      onMeta: (meta) => {
        runState.newSessionId = meta.sessionId;
        runState.persistedUser = meta.userMessage;

        setCreatedSessionId(meta.sessionId);
        setRedactions(meta.redactions);
        setStreamError(null);
        setMessages((current) =>
          current.map((message) =>
            message.id === optimisticUserId ? meta.userMessage : message,
          ),
        );
        void queryClient.invalidateQueries({ queryKey: sessionsQueryKey });
      },
      onDelta: (chunk) => {
        setStreamingText((current) => current + chunk);
      },
      onDone: (assistantMessage) => {
        runState.terminal = true;
        setStreaming(false);
        setStreamingText("");
        setStreamingStartedAt(null);
        setMessages((current) => {
          const withoutLocal = current.filter((message) => message.id !== optimisticUserId);
          const userMessage = runState.persistedUser ?? optimisticUser;
          const hasUserMessage = withoutLocal.some((message) => message.id === userMessage.id);

          return [
            ...(hasUserMessage ? withoutLocal : [...withoutLocal, userMessage]),
            assistantMessage,
          ];
        });
        finalizeSession(assistantMessage);
        void queryClient.invalidateQueries({ queryKey: sessionsQueryKey });
      },
      onError: (message) => {
        runState.terminal = true;
        setStreaming(false);
        setStreamingText("");
        setStreamingStartedAt(null);
        setStreamError(message);
        setInput(text);
        void queryClient.invalidateQueries({ queryKey: sessionsQueryKey });
      },
    };
    const requestBody = { sessionId: requestSessionId, message: text };

    try {
      if (accountMode) {
        await streamAccountChat(requestBody, callbacks, controller.signal);
      } else {
        await streamChat(projectParam, requestBody, callbacks, controller.signal);
      }

      if (!runState.terminal) {
        setStreaming(false);
        setStreamingText("");
        setStreamingStartedAt(null);
        setStreamError("对话流意外结束，请重试。");
        setInput(text);
      }
    } catch (caught) {
      if (controller.signal.aborted) {
        return;
      }

      setStreaming(false);
      setStreamingText("");
      setStreamingStartedAt(null);
      setStreamError(errorMessage(caught));
      setInput(text);

      if (!runState.persistedUser) {
        setMessages(baseMessages);
      }

      if (runState.newSessionId) {
        void queryClient.invalidateQueries({ queryKey: sessionsQueryKey });
      }
    } finally {
      if (abortRef.current === controller) {
        abortRef.current = null;
      }
    }
  }

  if (!accountMode && projectQuery.isPending) {
    return (
      <div className="space-y-6">
        <PageHeader
          eyebrow="项目 AI 对话"
          title="AI 对话"
          description="正在加载项目…"
          actions={
            <Link to={projectPagePath} className={secondaryButtonClass}>
              返回项目
            </Link>
          }
        />
        <LoadingState label="正在加载项目…" />
      </div>
    );
  }

  if (!accountMode && projectQuery.isError) {
    return (
      <div className="space-y-6">
        <PageHeader
          eyebrow="项目 AI 对话"
          title="AI 对话"
          actions={
            <Link to={projectPagePath} className={secondaryButtonClass}>
              返回项目
            </Link>
          }
        />
        <ErrorState
          message={notFoundMessage(projectQuery.error)}
          onRetry={() => void projectQuery.refetch()}
        />
      </div>
    );
  }

  const streamingMessage: ChatMessage = {
    id: "streaming-assistant",
    role: "assistant",
    content: streamingText || "正在思考…",
    citations: [],
    model: null,
    createdAt: streamingStartedAt ?? new Date().toISOString(),
  };

  const showDetailLoading =
    Boolean(sessionId) && detailQuery.isPending && messages.length === 0;
  const showDetailError =
    Boolean(sessionId) && detailQuery.isError && messages.length === 0 && !streaming;

  return (
    <div className="space-y-6">
      <PageHeader
        eyebrow={accountMode ? "全局 AI 对话" : "项目 AI 对话"}
        title="AI 对话"
        description={
          accountMode ? (
            <>跨项目查看你允许 AI 访问的数据，可在问题中输入 @项目名 聚焦单个项目；只引用真实对象，数据不足时会说明无法判断。</>
          ) : (
            <>
              基于「{project?.name ?? "当前项目"}」内可访问且未排除的项目数据回答，只引用真实对象；
              数据不足时 AI 会说明无法判断。
            </>
          )
        }
        actions={
          accountMode ? (
            <Link to="/settings" className={secondaryButtonClass}>
              AI 与隐私设置
            </Link>
          ) : (
            <Link to={projectPagePath} className={secondaryButtonClass}>
              返回项目
            </Link>
          )
        }
      />

      {aiExcluded ? (
        <Alert tone="info">
          该项目已设置不参与 AI，可在
          <Link to={projectPagePath} className="mx-1 font-semibold underline">
            项目概览
          </Link>
          中关闭该开关。历史会话仍可查看和删除。
        </Alert>
      ) : null}

      <div className="grid gap-5 lg:grid-cols-[17rem_minmax(0,1fr)]">
        <aside className={`${cardClass} h-fit lg:sticky lg:top-6`}>
          {sessionsQuery.isPending ? (
            <LoadingState label="正在加载会话…" />
          ) : sessionsQuery.isError ? (
            <ErrorState
              message={notFoundMessage(sessionsQuery.error)}
              onRetry={() => void sessionsQuery.refetch()}
            />
          ) : (
            <ChatSessionList
              sessions={sessionsQuery.data}
              activeSessionId={activeSessionId}
              timeZone={timeZone}
              disabled={streaming}
              aiExcluded={aiExcluded}
              scopeLabel={accountMode ? "账号级会话，不绑定项目" : "只看当前项目"}
              onCreate={handleNewChat}
              onSelect={handleSelectSession}
              onDelete={requestDelete}
            />
          )}
        </aside>

        <section className="flex min-h-[560px] flex-col rounded-2xl border border-slate-200 bg-white shadow-sm">
          <div className="flex items-center justify-between gap-3 border-b border-slate-100 px-5 py-3.5">
            <div className="min-w-0">
              <p className="text-[11px] font-semibold uppercase tracking-wide text-slate-400">
                当前会话
              </p>
              <h2 className="truncate text-sm font-semibold text-slate-900">
                {activeSession?.title ?? "新对话"}
              </h2>
            </div>
            <span className="shrink-0 rounded-full bg-slate-100 px-2.5 py-1 text-[11px] text-slate-500">
              {streaming ? "生成中…" : activeSession ? "已自动保存" : "尚未发送"}
            </span>
          </div>

          {!accountMode && projectParam ? (
            <PendingChangeSets projectId={projectParam} />
          ) : null}

          <div className="min-h-[280px] flex-1 overflow-y-auto px-5 py-5">
            {showDetailLoading ? (
              <LoadingState label="正在加载历史消息…" />
            ) : showDetailError ? (
              <ErrorState
                message={notFoundMessage(detailQuery.error)}
                onRetry={() => void detailQuery.refetch()}
              />
            ) : messages.length === 0 && !streaming ? (
              <EmptyState
                title={
                  aiExcluded
                    ? "该项目不参与 AI"
                    : accountMode
                      ? "开始一段全局对话"
                      : "开始一段项目内对话"
                }
                description={
                  aiExcluded
                    ? "请在项目概览中关闭“不参与 AI”后继续提问；已有历史会话仍可打开查看。"
                    : accountMode
                      ? "可以跨项目询问计划、进度与学习记录；在问题中输入 @项目名 可聚焦到单个项目。"
                      : "可以问近期计划完成情况、目标进度、每日记录里的学习时长，或让 AI 指出数据不足的地方。"
                }
              />
            ) : (
              <ul className="space-y-4" aria-live="polite">
                {messages.map((message) => (
                  <ChatMessageBubble
                    key={message.id}
                    message={message}
                    timeZone={timeZone}
                  />
                ))}
                {streaming ? (
                  <ChatMessageBubble message={streamingMessage} timeZone={timeZone} />
                ) : null}
                <div ref={messagesEndRef} />
              </ul>
            )}
          </div>

          {redactions.length > 0 ? (
            <div className="mx-5 mb-3 rounded-xl border border-amber-200 bg-amber-50 px-4 py-2.5 text-xs leading-5 text-amber-800">
              发送前已脱敏：{redactions.map(redactionLabel).join("、")}
            </div>
          ) : null}

          {streamError ? (
            <div className="mx-5 mb-3">
              <Alert>{streamError}</Alert>
            </div>
          ) : null}

          {aiExcluded ? (
            <div className="border-t border-slate-100 px-5 py-4 text-xs leading-5 text-slate-500">
              不显示输入框；历史会话只读可查看、可删除。
            </div>
          ) : (
            <ChatComposer
              value={input}
              onChange={setInput}
              onSubmit={() => void handleSend()}
              disabled={!accountMode && projectQuery.isPending}
              streaming={streaming}
              placeholder={
                accountMode
                  ? "跨项目提问，例如：这周我在哪些项目上投入最多？也可以输入 @项目名 聚焦。"
                  : "基于当前项目数据提问，例如：我这周的学习计划完成得怎么样？"
              }
              scopeHint={accountMode ? "只使用你允许 AI 访问的项目数据" : "回答只基于当前项目数据"}
            />
          )}
        </section>
      </div>

      <ConfirmDialog
        open={deleteTarget !== null}
        title="删除 AI 会话"
        message={
          deleteTarget
            ? `确定删除会话「${deleteTarget.title}」吗？该会话中的消息会一并删除，且无法恢复。`
            : ""
        }
        confirmLabel="删除会话"
        pending={deleteMutation.isPending}
        error={deleteError}
        onCancel={() => {
          if (!deleteMutation.isPending) {
            setDeleteTarget(null);
            setDeleteError(null);
          }
        }}
        onConfirm={() => {
          if (deleteTarget) {
            setDeleteError(null);
            deleteMutation.mutate(deleteTarget.id);
          }
        }}
      />
    </div>
  );
}
