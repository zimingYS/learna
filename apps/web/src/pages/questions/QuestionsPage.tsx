import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useSearchParams } from "react-router-dom";

import { listAttachments } from "../../features/attachments/api";
import type { Attachment } from "../../features/attachments/api";
import { getKbTree } from "../../features/kb/api";
import type { KbDocumentSummary } from "../../features/kb/api";
import { getProject, listProjects } from "../../features/projects/api";
import {
  addQuestionAttempt,
  createQuestion,
  listQuestions,
  reopenQuestion,
  resolveQuestion,
  updateQuestionMaterials,
} from "../../features/qa/api";
import type { MaterialRefInput, Question } from "../../features/qa/api";
import { ReviewTabs } from "../../features/stats/ReviewTabs";
import { PageHeader } from "../../shared/ui/PageHeader";
import {
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  selectClass,
  smallButtonClass,
  textareaClass,
} from "../../shared/ui/styles";

type PageTab = "open" | "resolved" | "evidence";

const pageTabs: { key: PageTab; label: string }[] = [
  { key: "open", label: "待解决" },
  { key: "resolved", label: "已解决" },
  { key: "evidence", label: "能力证据" },
];

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : "操作失败，请稍后重试。";
}

function formatTime(value: string): string {
  return new Date(value).toLocaleString("zh-CN", {
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function materialHref(ref: Question["materialRefs"][number]): string {
  if (ref.kind === "kb_document") {
    return ref.projectId
      ? `/projects/${ref.projectId}/kb/documents/${ref.id}`
      : `/knowledge/documents/${ref.id}`;
  }
  return "/attachments";
}

function useQaInvalidation() {
  const queryClient = useQueryClient();
  return () => {
    void queryClient.invalidateQueries({ queryKey: ["qa"] });
    void queryClient.invalidateQueries({ queryKey: ["plan"] });
  };
}

export function QuestionsPage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const rawTab = searchParams.get("tab") ?? "open";
  const tab: PageTab = rawTab === "resolved" || rawTab === "evidence" ? rawTab : "open";
  const focusId = searchParams.get("focus");
  const [expandedId, setExpandedId] = useState<string | null>(focusId);
  const [creating, setCreating] = useState(false);
  const overviewQuery = useQuery({ queryKey: ["qa"], queryFn: () => listQuestions() });
  const questions = overviewQuery.data?.questions ?? [];
  const evidence = overviewQuery.data?.evidence ?? [];

  function setTab(next: PageTab) {
    const nextParams = new URLSearchParams(searchParams);
    nextParams.set("tab", next);
    nextParams.delete("focus");
    setSearchParams(nextParams, { replace: true });
  }

  const counts = {
    open: questions.filter((question) => question.status === "open").length,
    resolved: questions.filter((question) => question.status === "resolved").length,
  };

  return (
    <div className="space-y-6">
      <PageHeader
        title="待答疑"
        description="先把问题留下，之后接着尝试；解决后保存自己的解释，并记下这次独立验证。"
      />
      <ReviewTabs />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap gap-2" role="tablist" aria-label="疑问分区">
          {pageTabs.map((item) => (
            <button
              key={item.key}
              type="button"
              role="tab"
              aria-selected={tab === item.key}
              data-qa-tab={item.key}
              onClick={() => setTab(item.key)}
              className={`inline-flex min-h-11 items-center gap-2 rounded-full border px-4 text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2 ${
                tab === item.key
                  ? "border-emerald-600 bg-emerald-600 text-white"
                  : "border-slate-300 bg-white text-slate-600 hover:border-slate-400 hover:text-slate-900"
              }`}
            >
              {item.label}
              {item.key === "open" || item.key === "resolved" ? (
                <span className={`text-xs ${tab === item.key ? "text-emerald-50" : "text-slate-400"}`}>
                  {counts[item.key]}
                </span>
              ) : null}
            </button>
          ))}
        </div>
        <button
          id="new-question-toggle"
          type="button"
          onClick={() => setCreating((value) => !value)}
          className={primaryButtonClass}
        >
          {creating ? "收起" : "记下疑问"}
        </button>
      </div>

      {creating ? <NewQuestionForm onDone={() => setCreating(false)} /> : null}

      {overviewQuery.isLoading ? (
        <p className="rounded-xl border border-dashed border-slate-300 bg-white p-5 text-sm text-slate-500">
          正在加载疑问…
        </p>
      ) : overviewQuery.isError ? (
        <div role="alert" className="rounded-xl border border-rose-200 bg-rose-50 p-4 text-sm text-rose-700">
          {errorMessage(overviewQuery.error)}
        </div>
      ) : tab === "evidence" ? (
        <EvidenceList evidence={evidence} />
      ) : (
        <div className="space-y-3">
          {questions
            .filter((question) => question.status === tab)
            .map((question) => (
              <QuestionCard
                key={question.id}
                question={question}
                expanded={expandedId === question.id}
                onToggle={() => setExpandedId((id) => (id === question.id ? null : question.id))}
              />
            ))}
          {questions.filter((question) => question.status === tab).length === 0 ? (
            <div className={cardClass}>
              <p className="text-sm font-medium text-slate-900">
                {tab === "open" ? "还没有待解决的疑问" : "还没有已解决的疑问"}
              </p>
              <p className="mt-1 text-sm text-slate-500">
                {tab === "open"
                  ? "学习卡住时，先把问题记下来；也可以从专注结束时的「卡住了」自动进入这里。"
                  : "解决疑问并保存自己的解释后，会出现在这里。"}
              </p>
            </div>
          ) : null}
        </div>
      )}
    </div>
  );
}

function NewQuestionForm({ onDone }: { onDone: () => void }) {
  const queryClient = useQueryClient();
  const invalidate = useQaInvalidation();
  const [projectId, setProjectId] = useState("");
  const [taskId, setTaskId] = useState("");
  const [question, setQuestion] = useState("");
  const [attemptedMethods, setAttemptedMethods] = useState("");
  const projectsQuery = useQuery({ queryKey: ["projects"], queryFn: () => listProjects() });
  const projectQuery = useQuery({
    queryKey: ["project", projectId],
    queryFn: () => getProject(projectId),
    enabled: Boolean(projectId),
  });
  const createMutation = useMutation({
    mutationFn: () =>
      createQuestion({
        projectId,
        taskId: taskId || null,
        question,
        attemptedMethods,
      }),
    onSuccess: () => {
      invalidate();
      setProjectId("");
      setTaskId("");
      setQuestion("");
      setAttemptedMethods("");
      void queryClient.invalidateQueries({ queryKey: ["qa"] });
      onDone();
    },
  });
  const tasks = (projectQuery.data?.tasks ?? []).filter((task) => !task.completedAt);
  const projects = projectsQuery.data ?? [];

  return (
    <form
      id="question-form"
      className={`${cardClass} space-y-4`}
      onSubmit={(event) => {
        event.preventDefault();
        if (!projectId) return;
        createMutation.mutate();
      }}
    >
      <div>
        <h2 className="font-semibold text-slate-900">记下一个疑问</h2>
        <p className="mt-1 text-sm text-slate-500">先写清楚卡在哪里，不必马上解决。</p>
      </div>
      <div className="grid gap-4 sm:grid-cols-2">
        <label className="block text-sm font-medium text-slate-700">
          项目
          <select
            id="question-project"
            className={`${selectClass} mt-1 w-full`}
            value={projectId}
            required
            onChange={(event) => {
              setProjectId(event.target.value);
              setTaskId("");
              createMutation.reset();
            }}
          >
            <option value="">选择项目</option>
            {projects.map((project) => (
              <option key={project.id} value={project.id}>
                {project.name}
              </option>
            ))}
          </select>
        </label>
        <label className="block text-sm font-medium text-slate-700">
          关联任务（可选）
          <select
            id="question-task"
            className={`${selectClass} mt-1 w-full`}
            value={taskId}
            disabled={!projectId || projectQuery.isLoading}
            onChange={(event) => setTaskId(event.target.value)}
          >
            <option value="">先不关联任务</option>
            {tasks.map((task) => (
              <option key={task.id} value={task.id}>
                {task.title}
              </option>
            ))}
          </select>
        </label>
      </div>
      <label className="block text-sm font-medium text-slate-700">
        我现在卡在哪里
        <textarea
          id="question-body"
          className={`${textareaClass} mt-1 min-h-24 w-full`}
          value={question}
          required
          onChange={(event) => setQuestion(event.target.value)}
        />
      </label>
      <label className="block text-sm font-medium text-slate-700">
        已经尝试了什么（可选）
        <textarea
          id="question-attempted"
          className={`${textareaClass} mt-1 min-h-20 w-full`}
          value={attemptedMethods}
          onChange={(event) => setAttemptedMethods(event.target.value)}
        />
      </label>
      {createMutation.isError ? (
        <p role="alert" className="text-sm text-rose-700">
          {errorMessage(createMutation.error)}
        </p>
      ) : null}
      <div className="flex flex-wrap items-center gap-2">
        <button
          type="submit"
          disabled={createMutation.isPending || !projectId || !question.trim()}
          className={primaryButtonClass}
        >
          {createMutation.isPending ? "保存中…" : "保存疑问"}
        </button>
        <button type="button" onClick={onDone} className={secondaryButtonClass}>
          取消
        </button>
        <span className="text-xs text-slate-500">保存后，可以在疑问卡片里添加资料引用和继续尝试。</span>
      </div>
    </form>
  );
}

function QuestionCard({
  question,
  expanded,
  onToggle,
}: {
  question: Question;
  expanded: boolean;
  onToggle: () => void;
}) {
  const [attemptNote, setAttemptNote] = useState("");
  const invalidate = useQaInvalidation();
  const addAttempt = useMutation({
    mutationFn: () => addQuestionAttempt(question.id, attemptNote),
    onSuccess: () => {
      setAttemptNote("");
      invalidate();
    },
  });

  return (
    <article className={cardClass} data-question-id={question.id} data-status={question.status}>
      <button
        type="button"
        onClick={onToggle}
        aria-expanded={expanded}
        className="flex w-full items-start justify-between gap-3 text-left focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2"
      >
        <span className="min-w-0">
          <span className="block text-sm font-semibold text-slate-900">{question.question}</span>
          <span className="mt-1 block text-xs text-slate-500">
            {question.projectName}
            {question.taskTitle ? ` · ${question.taskTitle}` : ""} · 记于 {formatTime(question.createdAt)}
          </span>
        </span>
        <span className="shrink-0 text-xs font-medium text-emerald-700">
          {expanded ? "收起" : "展开"}
        </span>
      </button>

      {expanded ? (
        <div className="mt-4 space-y-4 border-t border-slate-100 pt-4">
          <MaterialSection key={question.id} question={question} />
          {question.attemptedMethods ? (
            <div className="rounded-xl bg-slate-50 p-3">
              <p className="text-xs font-medium text-slate-500">已经尝试过</p>
              <p className="mt-1 whitespace-pre-wrap text-sm text-slate-700">
                {question.attemptedMethods}
              </p>
            </div>
          ) : null}
          {question.attempts.length > 0 ? (
            <ol className="space-y-2">
              {question.attempts.map((attempt) => (
                <li key={attempt.id} className="rounded-xl border border-slate-200 px-3 py-2 text-sm">
                  <p className="whitespace-pre-wrap text-slate-700">{attempt.note}</p>
                  <p className="mt-1 text-xs text-slate-400">{formatTime(attempt.createdAt)}</p>
                </li>
              ))}
            </ol>
          ) : null}
          <div className="flex flex-wrap items-center gap-2 text-sm">
            {question.taskId ? (
              <Link
                to={`/projects/${question.projectId}#project-tasks`}
                className={secondaryButtonClass}
              >
                回到原任务
              </Link>
            ) : (
              <Link to={`/projects/${question.projectId}`} className={secondaryButtonClass}>
                打开项目
              </Link>
            )}
            {question.status === "resolved" ? <ReopenButton questionId={question.id} /> : null}
          </div>

          {question.status === "open" ? (
            <>
              <form
                className="space-y-2"
                onSubmit={(event) => {
                  event.preventDefault();
                  if (!attemptNote.trim()) return;
                  addAttempt.mutate();
                }}
              >
                <label className="block text-sm font-medium text-slate-700">
                  再试一次
                  <textarea
                    id={`attempt-note-${question.id}`}
                    className={`${textareaClass} mt-1 min-h-20 w-full`}
                    placeholder="这次尝试了什么，结果如何？"
                    value={attemptNote}
                    onChange={(event) => setAttemptNote(event.target.value)}
                  />
                </label>
                {addAttempt.isError ? (
                  <p role="alert" className="text-sm text-rose-700">
                    {errorMessage(addAttempt.error)}
                  </p>
                ) : null}
                <button
                  type="submit"
                  disabled={addAttempt.isPending || !attemptNote.trim()}
                  className={smallButtonClass}
                >
                  {addAttempt.isPending ? "保存中…" : "记录尝试"}
                </button>
              </form>
              <ResolveForm question={question} />
            </>
          ) : (
            <div className="rounded-xl border border-emerald-200/80 bg-emerald-50/50 p-4">
              <p className="text-xs font-semibold uppercase tracking-wide text-emerald-700">
                我的解释
              </p>
              <p className="mt-2 whitespace-pre-wrap text-sm leading-6 text-slate-800">
                {question.answerExplanation}
              </p>
              {question.verificationQuestion ? (
                <p className="mt-3 text-sm text-slate-700">
                  <span className="font-medium">检查一下：</span>
                  {question.verificationQuestion}
                </p>
              ) : null}
              {question.verificationNote ? (
                <p className="mt-2 whitespace-pre-wrap text-sm text-slate-600">
                  {question.verificationNote}
                </p>
              ) : null}
            </div>
          )}
        </div>
      ) : null}
    </article>
  );
}

function ReopenButton({ questionId }: { questionId: string }) {
  const invalidate = useQaInvalidation();
  const reopen = useMutation({
    mutationFn: () => reopenQuestion(questionId),
    onSuccess: invalidate,
  });
  return (
    <button
      type="button"
      className={smallButtonClass}
      disabled={reopen.isPending}
      onClick={() => reopen.mutate()}
    >
      {reopen.isPending ? "重新打开中…" : "重新打开"}
    </button>
  );
}

function ResolveForm({ question }: { question: Question }) {
  const [open, setOpen] = useState(false);
  const [answerExplanation, setAnswerExplanation] = useState("");
  const [verificationQuestion, setVerificationQuestion] = useState("");
  const [verificationNote, setVerificationNote] = useState("");
  const [independentlyVerified, setIndependentlyVerified] = useState(false);
  const invalidate = useQaInvalidation();
  const resolve = useMutation({
    mutationFn: () =>
      resolveQuestion(question.id, {
        answerExplanation,
        verificationQuestion,
        verificationNote,
        independentlyVerified,
      }),
    onSuccess: () => {
      invalidate();
      setOpen(false);
    },
  });

  if (!open) {
    return (
      <button type="button" className={primaryButtonClass} onClick={() => setOpen(true)}>
        填写解决记录
      </button>
    );
  }

  return (
    <form
      className="space-y-3 rounded-xl border border-emerald-200 bg-emerald-50/40 p-4"
      onSubmit={(event) => {
        event.preventDefault();
        resolve.mutate();
      }}
    >
      <p className="text-sm font-semibold text-slate-900">记下自己的解释</p>
      <label className="block text-sm font-medium text-slate-700">
        用自己的话解释
        <textarea
          id={`resolve-answer-${question.id}`}
          className={`${textareaClass} mt-1 min-h-24 w-full`}
          value={answerExplanation}
          required
          onChange={(event) => setAnswerExplanation(event.target.value)}
        />
      </label>
      <label className="block text-sm font-medium text-slate-700">
        可选的验证题
        <input
          id={`resolve-verification-${question.id}`}
          className={`${inputClass} mt-1 w-full`}
          value={verificationQuestion}
          onChange={(event) => setVerificationQuestion(event.target.value)}
        />
      </label>
      <label className="block text-sm font-medium text-slate-700">
        验证记录（可选）
        <textarea
          className={`${textareaClass} mt-1 min-h-16 w-full`}
          value={verificationNote}
          onChange={(event) => setVerificationNote(event.target.value)}
        />
      </label>
      <label className="flex items-start gap-2 text-sm text-slate-700">
        <input
          id={`resolve-verified-${question.id}`}
          type="checkbox"
          className="mt-1 h-4 w-4"
          checked={independentlyVerified}
          onChange={(event) => setIndependentlyVerified(event.target.checked)}
        />
        我已经不依赖答案独立验证了（会记入能力证据）
      </label>
      {resolve.isError ? (
        <p role="alert" className="text-sm text-rose-700">
          {errorMessage(resolve.error)}
        </p>
      ) : null}
      <div className="flex flex-wrap gap-2">
        <button type="submit" disabled={resolve.isPending || !answerExplanation.trim()} className={primaryButtonClass}>
          {resolve.isPending ? "保存中…" : "保存解决记录"}
        </button>
        <button type="button" className={secondaryButtonClass} onClick={() => setOpen(false)}>
          先不解决
        </button>
      </div>
    </form>
  );
}

function MaterialSection({ question }: { question: Question }) {
  const [editing, setEditing] = useState(false);
  const [refs, setRefs] = useState<MaterialRefInput[]>(() =>
    question.materialRefs.map((ref) => ({
      kind: ref.kind,
      id: ref.id,
      location: ref.location,
    })),
  );
  const [kind, setKind] = useState<"kb_document" | "attachment">("kb_document");
  const [targetId, setTargetId] = useState("");
  const [location, setLocation] = useState("");
  const invalidate = useQaInvalidation();
  const kbQuery = useQuery({
    queryKey: ["kb", "tree", question.projectId],
    queryFn: () => getKbTree(question.projectId),
    enabled: editing,
  });
  const attachmentsQuery = useQuery({
    queryKey: ["attachments", "list", question.projectId],
    queryFn: () => listAttachments({ projectId: question.projectId }),
    enabled: editing,
  });
  const save = useMutation({
    mutationFn: () => updateQuestionMaterials(question.id, refs),
    onSuccess: () => {
      invalidate();
      setEditing(false);
    },
  });
  const docs: KbDocumentSummary[] = (kbQuery.data?.documents ?? []).filter(
    (document) => document.currentVersion !== null,
  );
  const attachments: Attachment[] = attachmentsQuery.data ?? [];
  const titleFor = (ref: MaterialRefInput) => {
    if (ref.kind === "kb_document") {
      return docs.find((document) => document.id === ref.id)?.title ?? "知识库文档";
    }
    return attachments.find((attachment) => attachment.id === ref.id)?.fileName ?? "附件";
  };

  if (!editing) {
    return (
      <div className="space-y-2">
        <div className="flex items-center justify-between gap-2">
          <p className="text-xs font-medium text-slate-500">相关资料</p>
          <button type="button" className={secondaryButtonClass} onClick={() => setEditing(true)}>
            编辑资料
          </button>
        </div>
        {question.materialRefs.length === 0 ? (
          <p className="text-sm text-slate-500">还没有资料引用。</p>
        ) : (
          <ul className="space-y-1 text-sm">
            {question.materialRefs.map((ref) => (
              <li key={`${ref.kind}-${ref.id}`}>
                <Link to={materialHref(ref)} className="text-emerald-700 underline-offset-2 hover:underline">
                  {ref.kind === "kb_document" ? "文档" : "附件"}：{ref.title}
                  {ref.version ? ` · v${ref.version}` : ""}
                  {ref.location ? ` · ${ref.location}` : ""}
                </Link>
              </li>
            ))}
          </ul>
        )}
      </div>
    );
  }

  return (
    <div className="space-y-3 rounded-xl border border-slate-200 bg-slate-50/70 p-3">
      <p className="text-xs font-medium text-slate-500">相关资料（仅本项目文档与附件）</p>
      {refs.length > 0 ? (
        <ul className="space-y-1 text-sm">
          {refs.map((ref, index) => (
            <li key={`${ref.kind}-${ref.id}-${index}`} className="flex items-center justify-between gap-2">
              <span>
                {ref.kind === "kb_document" ? "文档" : "附件"}：{titleFor(ref)}
                {ref.location ? ` · ${ref.location}` : ""}
              </span>
              <button
                type="button"
                className={smallButtonClass}
                onClick={() => setRefs((current) => current.filter((_, itemIndex) => itemIndex !== index))}
              >
                移除
              </button>
            </li>
          ))}
        </ul>
      ) : null}
      <div className="grid gap-3 sm:grid-cols-2">
        <label className="block text-sm font-medium text-slate-700">
          类型
          <select
            className={`${selectClass} mt-1 w-full`}
            value={kind}
            onChange={(event) => {
              setKind(event.target.value as "kb_document" | "attachment");
              setTargetId("");
            }}
          >
            <option value="kb_document">知识库文档</option>
            <option value="attachment">附件</option>
          </select>
        </label>
        <label className="block text-sm font-medium text-slate-700">
          选择资料
          <select
            className={`${selectClass} mt-1 w-full`}
            value={targetId}
            onChange={(event) => setTargetId(event.target.value)}
          >
            <option value="">选择一份资料</option>
            {kind === "kb_document"
              ? docs.map((document) => (
                  <option key={document.id} value={document.id}>
                    {document.title}
                  </option>
                ))
              : attachments.map((attachment) => (
                  <option key={attachment.id} value={attachment.id}>
                    {attachment.fileName}
                  </option>
                ))}
          </select>
        </label>
      </div>
      <label className="block text-sm font-medium text-slate-700">
        具体位置（可选）
        <input
          className={`${inputClass} mt-1 w-full`}
          placeholder="例如：3.2 示例 / 第二页"
          value={location}
          onChange={(event) => setLocation(event.target.value)}
        />
      </label>
      {save.isError ? (
        <p role="alert" className="text-sm text-rose-700">
          {errorMessage(save.error)}
        </p>
      ) : null}
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          className={smallButtonClass}
          disabled={!targetId || refs.length >= 20}
          onClick={() => {
            if (!targetId || refs.some((ref) => ref.kind === kind && ref.id === targetId)) return;
            setRefs((current) => [
              ...current,
              { kind, id: targetId, location: location.trim() || null },
            ]);
            setTargetId("");
            setLocation("");
          }}
        >
          添加引用
        </button>
        <button
          type="button"
          className={primaryButtonClass}
          disabled={save.isPending}
          onClick={() => save.mutate()}
        >
          {save.isPending ? "保存中…" : "保存资料"}
        </button>
        <button type="button" className={secondaryButtonClass} onClick={() => setEditing(false)}>
          取消
        </button>
      </div>
    </div>
  );
}

function EvidenceList({ evidence }: { evidence: { id: string; projectName: string; kind: string; description: string; createdAt: string }[] }) {
  if (evidence.length === 0) {
    return (
      <div className={cardClass}>
        <p className="text-sm font-medium text-slate-900">还没有能力证据</p>
        <p className="mt-1 text-sm text-slate-500">
          解决疑问时，勾选「独立验证」会把一条证据记在这里。
        </p>
      </div>
    );
  }
  return (
    <div className="space-y-3">
      {evidence.map((item) => (
        <article key={item.id} className={cardClass}>
          <p className="text-sm font-medium text-slate-900">
            {item.kind === "independent" ? "独立验证" : "回忆检验"} · {item.projectName}
          </p>
          <p className="mt-2 whitespace-pre-wrap text-sm leading-6 text-slate-700">{item.description}</p>
          <p className="mt-2 text-xs text-slate-400">{formatTime(item.createdAt)}</p>
        </article>
      ))}
    </div>
  );
}
