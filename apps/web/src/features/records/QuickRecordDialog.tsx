import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { listProjects } from "../projects/api";
import { createRecord } from "./api";
import { errorMessage } from "../../shared/lib/errors";
import { inputClass } from "../../shared/ui/styles";
import { FormModal } from "../../shared/ui/Modal";

interface QuickRecordDialogProps {
  open: boolean;
  onClose: () => void;
  onSaved?: (totalMinutes: number) => void;
}

export function QuickRecordDialog({ open, onClose, onSaved }: QuickRecordDialogProps) {
  const queryClient = useQueryClient();
  const [projectId, setProjectId] = useState("");
  const [minutes, setMinutes] = useState("");
  const [content, setContent] = useState("");
  const [requestId, setRequestId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const projectsQuery = useQuery({
    queryKey: ["projects", "quick-record"],
    queryFn: () => listProjects(),
    enabled: open,
  });
  const projects = projectsQuery.data ?? [];

  useEffect(() => {
    if (!open) return;
    setProjectId("");
    setMinutes("");
    setContent("");
    setRequestId(null);
    setError(null);
  }, [open]);

  useEffect(() => {
    if (!open || projectId || projects.length !== 1) return;
    setProjectId(projects[0].id);
  }, [open, projectId, projects]);

  function markEdited() {
    setRequestId(null);
    setError(null);
  }

  const saveMutation = useMutation({
    mutationFn: (payload: {
      requestId: string;
      totalMinutes: number;
      projectId: string;
      content: string;
    }) =>
      createRecord({
        totalMinutes: payload.totalMinutes,
        createdVia: "manual",
        requestId: payload.requestId,
        entries: [
          {
            projectId: payload.projectId,
            content: payload.content,
            minutes: payload.totalMinutes,
            aiExcluded: false,
          },
        ],
      }),
    onSuccess: async (record) => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
        queryClient.invalidateQueries({ queryKey: ["archive"] }),
        queryClient.invalidateQueries({ queryKey: ["record"] }),
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
      ]);
      onSaved?.(record.totalMinutes);
      onClose();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function handleSubmit() {
    if (!projectId) {
      setError("请先选择一个项目。");
      return;
    }
    const parsed = Number(minutes);
    if (minutes.trim() === "" || !Number.isInteger(parsed) || parsed < 1 || parsed > 1440) {
      setError("时长必须是 1–1440 的整数分钟。");
      return;
    }
    const trimmed = content.trim();
    if (!trimmed) {
      setError("请写下这次学了什么。");
      return;
    }
    const id = requestId ?? crypto.randomUUID();
    if (!requestId) setRequestId(id);
    setError(null);
    saveMutation.mutate({
      requestId: id,
      totalMinutes: parsed,
      projectId,
      content: trimmed,
    });
  }

  return (
    <FormModal
      open={open}
      title="记一笔"
      description="先记下这次学了什么、用了多久。保存后会进入今日档案。"
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel="保存记录"
      pending={saveMutation.isPending}
      error={error}
    >
      {projectsQuery.isPending ? (
        <p className="text-sm text-slate-500">正在加载项目…</p>
      ) : projectsQuery.isError ? (
        <p role="alert" className="rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-sm text-rose-800">
          项目加载失败：{errorMessage(projectsQuery.error)}
        </p>
      ) : projects.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-slate-50 px-3 py-3 text-sm leading-6 text-slate-600">
          还没有可记的项目。
          <Link to="/projects" onClick={onClose} className="ml-1 font-medium text-emerald-700 underline">
            先去创建一个项目
          </Link>
        </p>
      ) : (
        <>
          <div>
            <label htmlFor="quick-record-project" className="mb-1 block text-sm font-medium text-slate-700">
              项目
            </label>
            <select
              id="quick-record-project"
              value={projectId}
              onChange={(event) => {
                setProjectId(event.target.value);
                markEdited();
              }}
              disabled={saveMutation.isPending}
              className={inputClass}
            >
              <option value="">选择项目</option>
              {projects.map((project) => (
                <option key={project.id} value={project.id}>
                  {project.name}
                </option>
              ))}
            </select>
          </div>

          <div>
            <label htmlFor="quick-record-minutes" className="mb-1 block text-sm font-medium text-slate-700">
              学习时长（分钟）
            </label>
            <input
              id="quick-record-minutes"
              type="number"
              min={1}
              max={1440}
              inputMode="numeric"
              value={minutes}
              onChange={(event) => {
                setMinutes(event.target.value);
                markEdited();
              }}
              disabled={saveMutation.isPending}
              placeholder="例如 25"
              className={inputClass}
            />
          </div>

          <div>
            <label htmlFor="quick-record-content" className="mb-1 block text-sm font-medium text-slate-700">
              学了什么
            </label>
            <textarea
              id="quick-record-content"
              rows={3}
              maxLength={4000}
              value={content}
              onChange={(event) => {
                setContent(event.target.value);
                markEdited();
              }}
              disabled={saveMutation.isPending}
              placeholder="例如：读完 React 组件模式第 2 章，整理了渲染优化笔记。"
              className={inputClass}
            />
          </div>
        </>
      )}

      <p className="text-xs leading-5 text-slate-500">
        需要拆分多个项目、选择日期或补记上次学习？
        <Link to="/records/new" onClick={onClose} className="ml-1 font-medium text-emerald-700 underline">
          打开完整编辑器
        </Link>
      </p>
    </FormModal>
  );
}
