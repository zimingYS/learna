import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate, useParams } from "react-router-dom";

import { ApiError } from "../../shared/api/errors";
import { AiParsePanel } from "../../features/records/AiParsePanel";
import {
  createEmptyEntryDraft,
  sumDraftMinutes,
  type RecordEntryDraft,
} from "../../features/records/draft";
import { RecordEntryRow } from "../../features/records/RecordEntryRow";
import { RecordTimer } from "../../features/records/RecordTimer";
import { listProjects, type Project } from "../../features/projects/api";
import { createRecord, getRecord, updateRecord } from "../../features/records/api";
import type { ParseRecordResponse } from "../../features/ai/api";
import { errorMessage, notFoundMessage } from "../../shared/lib/errors";
import { PageHeader } from "../../shared/ui/PageHeader";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import {
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
} from "../../shared/ui/styles";

type CreatedVia = "manual" | "ai_assisted";

function detailedError(error: unknown): string {
  if (error instanceof ApiError && error.details && error.details.length > 0) {
    return `${error.message}：${error.details.map((detail) => detail.message).join("；")}`;
  }
  return errorMessage(error);
}

function entriesFromRecord(entries: Array<{ id: string; projectId: string; content: string; minutes: number; aiExcluded: boolean }>): RecordEntryDraft[] {
  return entries.map((entry) => ({
    key: entry.id,
    projectId: entry.projectId,
    content: entry.content,
    minutes: String(entry.minutes),
    aiExcluded: entry.aiExcluded,
  }));
}

export function RecordEditorPage() {
  const { recordId } = useParams();
  const isEdit = Boolean(recordId);
  const navigate = useNavigate();
  const queryClient = useQueryClient();

  const [entries, setEntries] = useState<RecordEntryDraft[]>(() => [createEmptyEntryDraft()]);
  const [totalMinutes, setTotalMinutes] = useState("");
  const [totalManual, setTotalManual] = useState(false);
  const [createdVia, setCreatedVia] = useState<CreatedVia>("manual");
  const [initializedRecordId, setInitializedRecordId] = useState<string | null>(null);
  const [dirty, setDirty] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const projectsQuery = useQuery({
    queryKey: ["projects"],
    queryFn: () => listProjects(),
  });
  const recordQuery = useQuery({
    queryKey: ["record", recordId ?? ""],
    queryFn: () => getRecord(recordId ?? ""),
    enabled: isEdit && Boolean(recordId),
  });

  useEffect(() => {
    const record = recordQuery.data;
    if (!isEdit || !record || initializedRecordId === record.id) {
      return;
    }
    setEntries(
      record.entries.length > 0
        ? entriesFromRecord(record.entries)
        : [createEmptyEntryDraft()],
    );
    setTotalMinutes(String(record.totalMinutes));
    setTotalManual(true);
    setDirty(false);
    setInitializedRecordId(record.id);
    setError(null);
  }, [initializedRecordId, isEdit, recordQuery.data]);

  useEffect(() => {
    if (!dirty) {
      return;
    }
    function handleBeforeUnload(event: BeforeUnloadEvent) {
      event.preventDefault();
      event.returnValue = "";
    }
    window.addEventListener("beforeunload", handleBeforeUnload);
    return () => window.removeEventListener("beforeunload", handleBeforeUnload);
  }, [dirty]);

  const saveMutation = useMutation({
    mutationFn: (payload: {
      totalMinutes: number;
      entries: Array<{
        projectId: string;
        content: string;
        minutes: number;
        aiExcluded: boolean;
      }>;
    }) => {
      if (isEdit && recordId) {
        return updateRecord(recordId, payload);
      }
      return createRecord({ ...payload, createdVia });
    },
    onSuccess: async (record) => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
        queryClient.invalidateQueries({ queryKey: ["archive"] }),
        queryClient.invalidateQueries({ queryKey: ["record"] }),
      ]);
      navigate(`/archives/${record.learnedOn}`, { replace: true });
    },
    onError: (caught) => setError(detailedError(caught)),
  });

  if (isEdit && recordQuery.isPending) {
    return <LoadingState label="加载记录…" />;
  }

  if (isEdit && recordQuery.isError) {
    return (
      <div className="space-y-4">
        <ErrorState
          message={notFoundMessage(recordQuery.error)}
          onRetry={() => void recordQuery.refetch()}
        />
        <Link to="/" className={secondaryButtonClass}>
          返回首页
        </Link>
      </div>
    );
  }

  if (projectsQuery.isPending) {
    return <LoadingState label="加载项目…" />;
  }

  if (projectsQuery.isError) {
    return (
      <div className="space-y-4">
        <ErrorState
          message={errorMessage(projectsQuery.error)}
          onRetry={() => void projectsQuery.refetch()}
        />
      </div>
    );
  }

  const projects: Project[] = projectsQuery.data ?? [];
  const record = recordQuery.data;

  if (projects.length === 0) {
    return (
      <div className="space-y-6">
        <PageHeader title={isEdit ? "编辑记录" : "记一笔"} />
        <EmptyState
          title="还没有项目"
          description="记录里的每一条内容都需要归属到一个项目。先创建项目，再回来记录学习。"
          action={
            <Link to="/projects" className={primaryButtonClass}>
              去创建项目
            </Link>
          }
        />
      </div>
    );
  }

  const sumMinutes = sumDraftMinutes(entries);
  const parsedTotal = Number(totalMinutes);
  const totalValid = totalMinutes.trim() !== "" && Number.isInteger(parsedTotal) && parsedTotal > 0;
  const exceedsTotal = totalValid && sumMinutes > parsedTotal;
  const usedProjectIds = new Set(entries.map((entry) => entry.projectId).filter(Boolean));

  function applyEntries(nextEntries: RecordEntryDraft[]) {
    setEntries(nextEntries);
    setDirty(true);
    if (!totalManual) {
      const sum = sumDraftMinutes(nextEntries);
      setTotalMinutes(sum > 0 ? String(sum) : "");
    }
  }

  function handleEntryChange(key: string, next: RecordEntryDraft) {
    applyEntries(entries.map((entry) => (entry.key === key ? next : entry)));
  }

  function handleAddEntry() {
    applyEntries([...entries, createEmptyEntryDraft()]);
  }

  function handleRemoveEntry(key: string) {
    if (entries.length <= 1) {
      return;
    }
    applyEntries(entries.filter((entry) => entry.key !== key));
  }

  function handleTimerFill(minutes: number) {
    setTotalMinutes(String(minutes));
    setTotalManual(true);
    setDirty(true);
    if (entries.length === 1 && !entries[0].minutes.trim()) {
      setEntries([{ ...entries[0], minutes: String(minutes) }]);
    }
  }

  function handleApplyParse(result: ParseRecordResponse) {
    if (result.candidate.entries.length === 0) {
      setError("AI 解析没有给出可用条目，请修改输入后重试。");
      return;
    }

    const hasExistingContent =
      entries.some((entry) => entry.projectId || entry.content.trim() || entry.minutes.trim()) ||
      totalMinutes.trim() !== "";

    if (hasExistingContent && !window.confirm("应用 AI 解析会覆盖当前表单内容，确定继续吗？")) {
      return;
    }

    const nextEntries = result.candidate.entries.map((entry) => {
      const draft = createEmptyEntryDraft(entry.projectId);
      return {
        ...draft,
        content: entry.content,
        minutes: entry.minutes === null ? "" : String(entry.minutes),
      };
    });

    setEntries(nextEntries);
    setDirty(true);
    setCreatedVia("ai_assisted");
    setError(null);

    if (result.candidate.totalMinutes !== null) {
      setTotalMinutes(String(result.candidate.totalMinutes));
      setTotalManual(true);
    } else {
      const sum = sumDraftMinutes(nextEntries);
      setTotalMinutes(sum > 0 ? String(sum) : "");
      setTotalManual(false);
    }
  }

  function handleSave() {
    setError(null);

    if (entries.length === 0) {
      setError("至少需要一条学习条目。");
      return;
    }

    const mappedEntries = entries.map((entry, index) => ({
      projectId: entry.projectId,
      content: entry.content.trim(),
      minutes: Number(entry.minutes),
      aiExcluded: entry.aiExcluded,
      index,
    }));

    for (const entry of mappedEntries) {
      if (!entry.projectId) {
        setError(`条目 ${entry.index + 1} 还没有选择项目。`);
        return;
      }
      if (!entry.content) {
        setError(`条目 ${entry.index + 1} 还没有填写学习内容。`);
        return;
      }
      if (
        entries[entry.index].minutes.trim() === "" ||
        !Number.isInteger(entry.minutes) ||
        entry.minutes <= 0
      ) {
        setError(`条目 ${entry.index + 1} 的时长必须是大于 0 的整数分钟。`);
        return;
      }
    }

    const projectIds = mappedEntries.map((entry) => entry.projectId);
    if (new Set(projectIds).size !== projectIds.length) {
      setError("同一次记录中，同一个项目只能出现一次。");
      return;
    }

    if (!totalValid) {
      setError("总时长必须是大于 0 的整数分钟。");
      return;
    }

    if (sumMinutes > parsedTotal) {
      setError(`条目合计 ${sumMinutes} 分钟，超过了总时长 ${parsedTotal} 分钟。`);
      return;
    }

    saveMutation.mutate({
      totalMinutes: parsedTotal,
      entries: mappedEntries.map(({ index: _index, ...entry }) => entry),
    });
  }

  function handleBack() {
    if (dirty && !window.confirm("有未保存的修改，确定离开吗？")) {
      return;
    }
    navigate(-1);
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title={isEdit ? "编辑记录" : "记一笔"}
        description={
          isEdit && record
            ? `这条记录属于 ${record.learnedOn} 学习日。修改会整体替换本次记录的所有条目，原学习日不变。`
            : "一次记录可以同时推进多个项目；学习日由服务端在保存时按账户时区 04:00 计算，V0.1 不支持补记。"
        }
        actions={
          <button type="button" onClick={handleBack} className={secondaryButtonClass}>
            返回
          </button>
        }
      />

      {error ? <Alert>{error}</Alert> : null}

      <div className="grid gap-6 xl:grid-cols-[minmax(0,1fr)_380px]">
        <div className="space-y-6">
          <section className={cardClass}>
            <h2 className="text-base font-semibold text-slate-950">总时长与条目</h2>
            <p className="mt-1 text-xs leading-5 text-slate-500">
              总时长是整次记录实际投入的时间；每个项目条目的时长不能超过总时长。新建记录时总时长默认随条目合计自动更新，手动修改后不再自动覆盖。
            </p>

            <div className="mt-4 flex flex-wrap items-end gap-4">
              <div>
                <label htmlFor="record-total-minutes" className="mb-1.5 block text-sm font-medium text-slate-700">
                  总时长（分钟）
                </label>
                <input
                  id="record-total-minutes"
                  type="number"
                  min={1}
                  step={1}
                  value={totalMinutes}
                  onChange={(event) => {
                    setTotalMinutes(event.target.value);
                    setTotalManual(true);
                    setDirty(true);
                  }}
                  className={`${inputClass} w-40`}
                />
              </div>
              <p className="text-sm text-slate-600">
                条目合计 <span className="font-semibold text-slate-900">{sumMinutes}</span> 分钟
                {" / "}
                总时长{" "}
                <span className="font-semibold text-slate-900">
                  {totalMinutes.trim() === "" ? "—" : totalMinutes}
                </span>{" "}
                分钟
              </p>
            </div>
            {exceedsTotal ? (
              <div className="mt-3">
                <Alert>条目合计超过了总时长，请调整条目时长或总时长。</Alert>
              </div>
            ) : null}
          </section>

          <section className="space-y-3">
            <div className="flex flex-wrap items-end justify-between gap-3">
              <div>
                <h2 className="text-lg font-semibold text-slate-950">条目</h2>
                <p className="mt-0.5 text-sm text-slate-500">
                  至少一条；同一项目在本次记录中只出现一次。
                </p>
              </div>
              <button type="button" onClick={handleAddEntry} className={smallButtonClass}>
                添加条目
              </button>
            </div>

            <div className="space-y-3">
              {entries.map((entry, index) => (
                <RecordEntryRow
                  key={entry.key}
                  entry={entry}
                  index={index}
                  projects={projects}
                  usedProjectIds={usedProjectIds}
                  canRemove={entries.length > 1}
                  onChange={(next) => handleEntryChange(entry.key, next)}
                  onRemove={() => handleRemoveEntry(entry.key)}
                />
              ))}
            </div>

            <div className="flex flex-wrap items-center gap-3">
              <button
                type="button"
                onClick={handleSave}
                disabled={saveMutation.isPending}
                className={primaryButtonClass}
              >
                {saveMutation.isPending ? "保存中…" : isEdit ? "保存修改" : "保存记录"}
              </button>
              <span className="text-xs text-slate-500">
                保存成功后会跳转到这条记录所属学习日的每日档案。
              </span>
            </div>
          </section>
        </div>

        <aside className="space-y-6">
          <RecordTimer onFill={handleTimerFill} />
          <AiParsePanel onApply={handleApplyParse} />
        </aside>
      </div>
    </div>
  );
}
