import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { createPlanItem } from "../../features/planning/api";
import { getProject, listProjects } from "../../features/projects/api";
import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { Alert, LoadingState } from "../../shared/ui/states";
import { selectClass } from "../../shared/ui/styles";

export function AddPlanDialog({
  open,
  today,
  onClose,
}: {
  open: boolean;
  today: string;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [selectedProjectId, setSelectedProjectId] = useState("");
  const [taskId, setTaskId] = useState("");
  const [error, setError] = useState<string | null>(null);

  const projectsQuery = useQuery({
    queryKey: ["projects"],
    queryFn: () => listProjects(),
    enabled: open,
  });

  const projects = projectsQuery.data ?? [];
  const effectiveProjectId = selectedProjectId || projects[0]?.id || "";

  useEffect(() => {
    if (open) {
      setTaskId("");
      setError(null);
    }
  }, [open]);

  useEffect(() => {
    if (effectiveProjectId && selectedProjectId !== effectiveProjectId) {
      setSelectedProjectId(effectiveProjectId);
    }
  }, [effectiveProjectId, selectedProjectId]);

  const detailQuery = useQuery({
    queryKey: ["project", effectiveProjectId],
    queryFn: () => getProject(effectiveProjectId),
    enabled: open && Boolean(effectiveProjectId),
  });

  const createMutation = useMutation({
    mutationFn: () => createPlanItem(taskId, today),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["plan"] }),
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["project"] }),
        queryClient.invalidateQueries({ queryKey: ["projectStats"] }),
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
      ]);
      setTaskId("");
      setSelectedProjectId("");
      onClose();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  const openTasks = (detailQuery.data?.tasks ?? []).filter((task) => !task.completedAt);

  function handleSubmit() {
    if (!taskId) {
      setError("请选择一个未完成的任务。");
      return;
    }
    createMutation.mutate();
  }

  return (
    <FormModal
      open={open}
      title="安排今日任务"
      description={`将任务加入 ${today} 的学习日计划。`}
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel="加入今日计划"
      pending={createMutation.isPending}
      error={error}
    >
      {projectsQuery.isPending ? (
        <LoadingState label="加载项目中…" />
      ) : projectsQuery.isError ? (
        <Alert>{errorMessage(projectsQuery.error)}</Alert>
      ) : projects.length === 0 ? (
        <Alert tone="info">
          还没有项目。请先到{" "}
          <Link to="/projects" className="font-semibold underline">
            项目列表
          </Link>{" "}
          创建项目与任务。
        </Alert>
      ) : (
        <>
          <div>
            <label htmlFor="plan-project" className="mb-1.5 block text-sm font-medium text-slate-700">
              项目
            </label>
            <select
              id="plan-project"
              value={effectiveProjectId}
              onChange={(event) => {
                setSelectedProjectId(event.target.value);
                setTaskId("");
              }}
              className={selectClass}
            >
              {projects.map((project) => (
                <option key={project.id} value={project.id}>
                  {project.name}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label htmlFor="plan-task" className="mb-1.5 block text-sm font-medium text-slate-700">
              任务
            </label>
            {detailQuery.isPending ? (
              <p className="text-sm text-slate-500">加载任务中…</p>
            ) : detailQuery.isError ? (
              <p className="text-sm text-rose-700">{errorMessage(detailQuery.error)}</p>
            ) : openTasks.length === 0 ? (
              <div className="rounded-xl border border-dashed border-slate-300 bg-slate-50 px-4 py-3 text-sm leading-6 text-slate-600">
                该项目下没有未完成任务。{" "}
                <Link
                  to={`/projects/${effectiveProjectId}`}
                  onClick={onClose}
                  className="font-semibold text-emerald-700 underline"
                >
                  去项目页添加任务
                </Link>
              </div>
            ) : (
              <select
                id="plan-task"
                value={taskId}
                onChange={(event) => setTaskId(event.target.value)}
                className={selectClass}
              >
                <option value="">请选择任务</option>
                {openTasks.map((task) => (
                  <option key={task.id} value={task.id}>
                    {task.title}
                  </option>
                ))}
              </select>
            )}
          </div>
        </>
      )}
    </FormModal>
  );
}
