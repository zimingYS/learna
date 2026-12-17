import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import { createProject, listProjects, type Project } from "../../features/projects/api";
import { formatDateTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { FormModal } from "../../shared/ui/Modal";
import { PageHeader } from "../../shared/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import type { ProjectStatus } from "../../shared/ui/StatusBadge";
import {
  AiExcludedBadge,
  ProjectStatusBadge,
  projectStatusLabel,
} from "../../shared/ui/StatusBadge";
import {
  inputClass,
  primaryButtonClass,
  smallButtonClass,
  textareaClass,
} from "../../shared/ui/styles";

type Filter = "all" | ProjectStatus;

const filters: Array<{ value: Filter; label: string }> = [
  { value: "all", label: "全部" },
  { value: "active", label: projectStatusLabel("active") },
  { value: "paused", label: projectStatusLabel("paused") },
  { value: "completed", label: projectStatusLabel("completed") },
  { value: "archived", label: projectStatusLabel("archived") },
];

export function ProjectsPage() {
  const { user } = useAuth();
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const [filter, setFilter] = useState<Filter>("all");
  const [createOpen, setCreateOpen] = useState(false);
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [error, setError] = useState<string | null>(null);

  const projectsQuery = useQuery({
    queryKey: filter === "all" ? ["projects"] : ["projects", "filter", filter],
    queryFn: () => listProjects(filter === "all" ? undefined : filter),
  });

  const createMutation = useMutation({
    mutationFn: () =>
      createProject({
        name: name.trim(),
        description: description.trim(),
      }),
    onSuccess: async (project) => {
      await queryClient.invalidateQueries({ queryKey: ["projects"] });
      setCreateOpen(false);
      setName("");
      setDescription("");
      navigate(`/projects/${project.id}`);
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  function openCreate() {
    setError(null);
    createMutation.reset();
    setCreateOpen(true);
  }

  function handleCreate() {
    if (!name.trim()) {
      setError("项目名称不能为空。");
      return;
    }
    if (name.trim().length > 120) {
      setError("项目名称最多 120 个字符。");
      return;
    }
    setError(null);
    createMutation.mutate();
  }

  const projects = projectsQuery.data ?? [];
  const timezone = user?.timezone ?? "UTC";

  function renderContent() {
    if (projectsQuery.isPending) {
      return <LoadingState label="加载项目…" />;
    }

    if (projectsQuery.isError) {
      return (
        <ErrorState
          message={errorMessage(projectsQuery.error)}
          onRetry={() => void projectsQuery.refetch()}
        />
      );
    }

    if (projects.length === 0) {
      return (
        <EmptyState
          title={filter === "all" ? "还没有项目" : "没有符合筛选条件的项目"}
          description={
            filter === "all"
              ? "创建第一个项目，把学习目标拆成可以每天推进的任务。"
              : "切换状态筛选，或者创建一个新项目。"
          }
          action={
            filter === "all" ? (
              <button type="button" onClick={openCreate} className={primaryButtonClass}>
                新建项目
              </button>
            ) : (
              <button
                type="button"
                onClick={() => setFilter("all")}
                className={smallButtonClass}
              >
                查看全部项目
              </button>
            )
          }
        />
      );
    }

    return (
      <ul className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
        {projects.map((project) => (
          <li key={project.id}>
            <ProjectCard project={project} timezone={timezone} />
          </li>
        ))}
      </ul>
    );
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="项目"
        description="用项目承载一段学习：目标、任务、记录与知识库都属于项目。"
        actions={
          <button type="button" onClick={openCreate} className={primaryButtonClass}>
            新建项目
          </button>
        }
      />

      <div className="flex flex-wrap gap-2" role="group" aria-label="按状态筛选项目">
        {filters.map((option) => (
          <button
            key={option.value}
            type="button"
            onClick={() => setFilter(option.value)}
            aria-pressed={filter === option.value}
            className={
              filter === option.value
                ? "rounded-full bg-slate-900 px-3.5 py-1.5 text-sm font-medium text-white"
                : "rounded-full border border-slate-300 bg-white px-3.5 py-1.5 text-sm font-medium text-slate-600 transition-colors hover:bg-slate-50"
            }
          >
            {option.label}
          </button>
        ))}
      </div>

      {renderContent()}

      <FormModal
        open={createOpen}
        title="新建项目"
        description="创建后可以继续添加目标、任务，并开始记录学习。"
        onClose={() => setCreateOpen(false)}
        onSubmit={handleCreate}
        submitLabel="创建项目"
        pending={createMutation.isPending}
        error={error}
      >
        <div>
          <label htmlFor="project-name" className="mb-1.5 block text-sm font-medium text-slate-700">
            项目名称
          </label>
          <input
            id="project-name"
            value={name}
            onChange={(event) => setName(event.target.value)}
            maxLength={120}
            placeholder="例如：考研数学 · 基础阶段"
            required
            className={inputClass}
          />
          <p className="mt-1 text-xs text-slate-500">1–120 个字符</p>
        </div>
        <div>
          <label htmlFor="project-description" className="mb-1.5 block text-sm font-medium text-slate-700">
            描述（可选）
          </label>
          <textarea
            id="project-description"
            value={description}
            onChange={(event) => setDescription(event.target.value)}
            rows={3}
            placeholder="这段学习要解决什么问题？"
            className={textareaClass}
          />
        </div>
      </FormModal>
    </div>
  );
}

function ProjectCard({ project, timezone }: { project: Project; timezone: string }) {
  return (
    <Link
      to={`/projects/${project.id}`}
      className="block h-full rounded-2xl border border-slate-200 bg-white p-5 shadow-sm transition-shadow hover:shadow-md focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2"
    >
      <div className="flex items-start justify-between gap-3">
        <h2 className="line-clamp-2 text-base font-semibold text-slate-950">
          {project.name}
        </h2>
        <ProjectStatusBadge status={project.status} />
      </div>
      <p className="mt-2 line-clamp-2 min-h-10 text-sm leading-6 text-slate-600">
        {project.description || "暂无描述"}
      </p>
      <div className="mt-4 flex flex-wrap items-center gap-2 text-xs text-slate-500">
        {project.aiExcluded ? <AiExcludedBadge /> : null}
        <span>更新于 {formatDateTime(project.updatedAt, timezone)}</span>
      </div>
    </Link>
  );
}
