import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { createPlanItem } from "../../features/planning/api";
import {
  createTask,
  getProject,
  listProjects,
} from "../../features/projects/api";
import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { Alert, LoadingState } from "../../shared/ui/states";
import { inputClass, selectClass } from "../../shared/ui/styles";

type AddPlanMode = "existing" | "new";

const modeButtonClass = (active: boolean) =>
  `rounded-lg px-3 py-1.5 text-sm font-medium transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 ${
    active
      ? "bg-white text-emerald-800 shadow-sm ring-1 ring-emerald-100"
      : "text-slate-600 hover:bg-white/60"
  }`;

export function AddPlanDialog({
  open,
  today,
  initialMode = "existing",
  onClose,
}: {
  open: boolean;
  today: string;
  initialMode?: AddPlanMode;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [mode, setMode] = useState<AddPlanMode>(initialMode);
  const [selectedProjectId, setSelectedProjectId] = useState("");
  const [taskId, setTaskId] = useState("");
  const [taskSearch, setTaskSearch] = useState("");
  const [newTaskTitle, setNewTaskTitle] = useState("");
  const [newTaskMinutes, setNewTaskMinutes] = useState("");
  const [newTaskPriority, setNewTaskPriority] = useState("");
  const [createdTaskId, setCreatedTaskId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const projectsQuery = useQuery({
    queryKey: ["projects"],
    queryFn: () => listProjects(),
    enabled: open,
  });

  const projects = projectsQuery.data ?? [];
  const effectiveProjectId = selectedProjectId || projects[0]?.id || "";

  useEffect(() => {
    if (!open) return;
    setSelectedProjectId("");
    setMode(initialMode);
    setTaskId("");
    setTaskSearch("");
    setNewTaskTitle("");
    setNewTaskMinutes("");
    setNewTaskPriority("");
    setCreatedTaskId(null);
    setError(null);
  }, [open, initialMode]);

  useEffect(() => {
    if (open && effectiveProjectId && selectedProjectId !== effectiveProjectId) {
      setSelectedProjectId(effectiveProjectId);
    }
  }, [open, effectiveProjectId, selectedProjectId]);

  const detailQuery = useQuery({
    queryKey: ["project", effectiveProjectId],
    queryFn: () => getProject(effectiveProjectId),
    enabled: open && Boolean(effectiveProjectId),
  });

  const createMutation = useMutation({
    mutationFn: async () => {
      if (!effectiveProjectId) {
        throw new Error("请先创建一个项目。");
      }
      if (mode === "new") {
        if (createdTaskId) {
          try {
            return await createPlanItem(createdTaskId, today);
          } catch (caught) {
            throw new Error(
              `任务已创建，但加入今天失败：${errorMessage(caught)}。可以再试一次。`,
            );
          }
        }
        const title = newTaskTitle.trim();
        if (!title) {
          throw new Error("请填写新任务标题。");
        }
        let estimatedMinutes: number | null = null;
        if (newTaskMinutes.trim()) {
          const parsed = Number(newTaskMinutes);
          if (!Number.isInteger(parsed) || parsed < 1 || parsed > 1440) {
            throw new Error("预计用时必须是 1–1440 的整数分钟。");
          }
          estimatedMinutes = parsed;
        }
        const priority = newTaskPriority ? Number(newTaskPriority) : null;
        const created = await createTask(effectiveProjectId, {
          title,
          estimatedMinutes,
          priority,
        });
        setCreatedTaskId(created.id);
        try {
          return await createPlanItem(created.id, today);
        } catch (caught) {
          throw new Error(
            `任务已创建，但还没有加入今天：${errorMessage(caught)}。可以直接重试。`,
          );
        }
      }
      if (!taskId) {
        throw new Error("请选择一个未完成的任务。");
      }
      return createPlanItem(taskId, today);
    },
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["plan"] }),
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
        queryClient.invalidateQueries({ queryKey: ["project"] }),
        queryClient.invalidateQueries({ queryKey: ["projectStats"] }),
        queryClient.invalidateQueries({ queryKey: ["stats"] }),
      ]);
      setTaskId("");
      setTaskSearch("");
      setCreatedTaskId(null);
      setNewTaskTitle("");
      setNewTaskMinutes("");
      setNewTaskPriority("");
      setError(null);
      onClose();
    },
    onError: (caught) => {
      setError(errorMessage(caught));
      if (mode === "new") {
        void queryClient.invalidateQueries({ queryKey: ["projects"] });
        void queryClient.invalidateQueries({
          queryKey: ["project", effectiveProjectId],
        });
      }
    },
  });

  const openTasks = (detailQuery.data?.tasks ?? []).filter(
    (task) => !task.completedAt,
  );
  const normalizedSearch = taskSearch.trim().toLowerCase();
  const filteredTasks = normalizedSearch
    ? openTasks.filter((task) =>
        task.title.toLowerCase().includes(normalizedSearch),
      )
    : openTasks;
  const havePartialTask = mode === "new" && createdTaskId !== null;

  function switchMode(next: AddPlanMode) {
    if (havePartialTask) return;
    setMode(next);
    setTaskId("");
    setTaskSearch("");
    setNewTaskTitle("");
    setNewTaskMinutes("");
    setNewTaskPriority("");
    setError(null);
  }

  function handleProjectChange(nextProjectId: string) {
    setSelectedProjectId(nextProjectId);
    setTaskId("");
    setTaskSearch("");
    setCreatedTaskId(null);
    setError(null);
  }

  function handleSubmit() {
    setError(null);
    createMutation.mutate();
  }

  return (
    <FormModal
      open={open}
      title={mode === "new" ? "临时加练" : "安排今日任务"}
      description={
        havePartialTask
          ? "任务已经创建，只需要把它加入今天的学习日计划。"
          : `把一项任务加入 ${today} 的学习日计划。`
      }
      onClose={onClose}
      onSubmit={handleSubmit}
      submitLabel={
        havePartialTask
          ? "重试加入今天"
          : mode === "new"
            ? "创建并加入今天"
            : "加入今日计划"
      }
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
          <div
            className="grid grid-cols-2 gap-1 rounded-xl bg-slate-100 p-1"
            role="group"
            aria-label="安排方式"
          >
            <button
              type="button"
              aria-pressed={mode === "existing"}
              disabled={havePartialTask}
              onClick={() => switchMode("existing")}
              className={modeButtonClass(mode === "existing")}
            >
              从项目挑选
            </button>
            <button
              type="button"
              aria-pressed={mode === "new"}
              disabled={havePartialTask}
              onClick={() => switchMode("new")}
              className={modeButtonClass(mode === "new")}
            >
              新建并加入今天
            </button>
          </div>

          <div>
            <label
              htmlFor="plan-project"
              className="mb-1.5 block text-sm font-medium text-slate-700"
            >
              项目
            </label>
            <select
              id="plan-project"
              value={effectiveProjectId}
              disabled={havePartialTask}
              onChange={(event) => handleProjectChange(event.target.value)}
              className={selectClass}
            >
              {projects.map((project) => (
                <option key={project.id} value={project.id}>
                  {project.name}
                </option>
              ))}
            </select>
          </div>

          {mode === "existing" ? (
            <>
              <div>
                <label
                  htmlFor="plan-task-search"
                  className="mb-1.5 block text-sm font-medium text-slate-700"
                >
                  搜索任务
                </label>
                <input
                  id="plan-task-search"
                  type="search"
                  value={taskSearch}
                  onChange={(event) => {
                    const next = event.target.value;
                    setTaskSearch(next);
                    if (taskId) {
                      const selected = openTasks.find((task) => task.id === taskId);
                      const lowered = next.trim().toLowerCase();
                      if (
                        selected &&
                        lowered &&
                        !selected.title.toLowerCase().includes(lowered)
                      ) {
                        setTaskId("");
                      }
                    }
                  }}
                  placeholder="输入任务标题关键词"
                  className={inputClass}
                />
              </div>
              <div>
                <label
                  htmlFor="plan-task"
                  className="mb-1.5 block text-sm font-medium text-slate-700"
                >
                  任务
                </label>
                {detailQuery.isPending ? (
                  <LoadingState label="加载任务中…" />
                ) : detailQuery.isError ? (
                  <Alert>{errorMessage(detailQuery.error)}</Alert>
                ) : openTasks.length === 0 ? (
                  <div className="rounded-xl border border-dashed border-slate-300 bg-slate-50 px-4 py-3 text-sm leading-6 text-slate-600">
                    该项目下没有未完成任务。{" "}
                    <button
                      type="button"
                      onClick={() => switchMode("new")}
                      className="font-semibold text-emerald-700 underline"
                    >
                      新建并加入今天
                    </button>
                  </div>
                ) : filteredTasks.length === 0 ? (
                  <div className="rounded-xl border border-dashed border-slate-300 bg-slate-50 px-4 py-3 text-sm leading-6 text-slate-600">
                    没有匹配的未完成任务。可以换个关键词，或{" "}
                    <button
                      type="button"
                      onClick={() => switchMode("new")}
                      className="font-semibold text-emerald-700 underline"
                    >
                      新建并加入今天
                    </button>
                    。
                  </div>
                ) : (
                  <select
                    id="plan-task"
                    value={taskId}
                    onChange={(event) => setTaskId(event.target.value)}
                    className={selectClass}
                  >
                    <option value="">请选择任务</option>
                    {filteredTasks.map((task) => (
                      <option key={task.id} value={task.id}>
                        {task.title}
                      </option>
                    ))}
                  </select>
                )}
              </div>
            </>
          ) : havePartialTask ? (
            <Alert tone="info">
              新任务已创建，但它还没有出现在今天的计划里。点击「重试加入今天」继续。
            </Alert>
          ) : (
            <>
              <div>
                <label
                  htmlFor="plan-new-task-title"
                  className="mb-1.5 block text-sm font-medium text-slate-700"
                >
                  新任务标题
                </label>
                <input
                  id="plan-new-task-title"
                  value={newTaskTitle}
                  onChange={(event) => setNewTaskTitle(event.target.value)}
                  placeholder="例如：复习第三章例题"
                  className={inputClass}
                />
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div>
                  <label
                    htmlFor="plan-new-task-minutes"
                    className="mb-1.5 block text-sm font-medium text-slate-700"
                  >
                    预计用时（分钟，可选）
                  </label>
                  <input
                    id="plan-new-task-minutes"
                    type="number"
                    min={1}
                    max={1440}
                    value={newTaskMinutes}
                    onChange={(event) => setNewTaskMinutes(event.target.value)}
                    placeholder="例如 30"
                    className={inputClass}
                  />
                </div>
                <div>
                  <label
                    htmlFor="plan-new-task-priority"
                    className="mb-1.5 block text-sm font-medium text-slate-700"
                  >
                    优先级（可选）
                  </label>
                  <select
                    id="plan-new-task-priority"
                    value={newTaskPriority}
                    onChange={(event) => setNewTaskPriority(event.target.value)}
                    className={selectClass}
                  >
                    <option value="">默认</option>
                    <option value="1">P1 最高</option>
                    <option value="2">P2</option>
                    <option value="3">P3</option>
                    <option value="4">P4</option>
                    <option value="5">P5 最低</option>
                  </select>
                </div>
              </div>
              <p className="text-xs leading-5 text-slate-500">
                新任务会先创建在当前项目中，再加入今天的计划；如果加入失败，可以直接重试。
              </p>
            </>
          )}
        </>
      )}
    </FormModal>
  );
}
