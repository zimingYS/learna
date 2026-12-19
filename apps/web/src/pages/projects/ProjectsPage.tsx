import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import { ProjectCreateDialog } from "../../features/projects/ProjectCreateDialog";
import { listProjects, type Project } from "../../features/projects/api";
import { projectTypeLabels } from "../../features/projects/labels";
import { formatDateTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { PageHeader } from "../../shared/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import type { ProjectStatus } from "../../shared/ui/StatusBadge";
import {
  AiExcludedBadge,
  ProjectStatusBadge,
  projectStatusLabel,
} from "../../shared/ui/StatusBadge";
import {
  badgeClass,
  cardClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
} from "../../shared/ui/styles";

type Filter = "all" | ProjectStatus;

const filters: Array<{ value: Filter; label: string }> = [
  { value: "all", label: "全部" },
  { value: "active", label: projectStatusLabel("active") },
  { value: "paused", label: projectStatusLabel("paused") },
  { value: "completed", label: projectStatusLabel("completed") },
  { value: "archived", label: projectStatusLabel("archived") },
];

function filterButtonClass(isActive: boolean): string {
  return [
    "shrink-0 whitespace-nowrap rounded-full px-3.5 py-1.5 text-sm font-medium transition-colors duration-150 active:translate-y-px",
    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2",
    isActive
      ? "bg-slate-900 text-white shadow-sm"
      : "border border-slate-300 bg-white text-slate-600 hover:border-slate-400 hover:bg-slate-50 hover:text-slate-950",
  ].join(" ");
}

export function ProjectsPage() {
  const { user } = useAuth();
  const [filter, setFilter] = useState<Filter>("all");
  const [createOpen, setCreateOpen] = useState(false);

  const projectsQuery = useQuery({
    queryKey: filter === "all" ? ["projects"] : ["projects", "filter", filter],
    queryFn: () => listProjects(filter === "all" ? undefined : filter),
  });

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
              ? "从模板、规则引导或空白项目开始。阶段、目标和任务都可以在创建后继续调整。"
              : "切换状态筛选，或者创建一个新项目。"
          }
          action={
            filter === "all" ? (
              <button type="button" onClick={() => setCreateOpen(true)} className={primaryButtonClass}>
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
        description="用项目承载一段学习：项目可以有阶段、目标、任务、记录与知识库。子项目用于拆开较大的学习主题。"
        actions={
          <>
            <Link to="/templates" className={secondaryButtonClass}>
              模板
            </Link>
            <button type="button" onClick={() => setCreateOpen(true)} className={primaryButtonClass}>
              新建项目
            </button>
          </>
        }
      />

      <div className="flex flex-wrap gap-2" role="group" aria-label="按状态筛选项目">
        {filters.map((option) => (
          <button
            key={option.value}
            type="button"
            onClick={() => setFilter(option.value)}
            aria-pressed={filter === option.value}
            className={filterButtonClass(filter === option.value)}
          >
            {option.label}
          </button>
        ))}
      </div>

      {renderContent()}

      <ProjectCreateDialog open={createOpen} onClose={() => setCreateOpen(false)} />
    </div>
  );
}

function ProjectCard({ project, timezone }: { project: Project; timezone: string }) {
  return (
    <Link
      to={`/projects/${project.id}`}
      className={`${cardClass} group block h-full transition-[transform,box-shadow,border-color] duration-200 hover:-translate-y-0.5 hover:border-slate-300 hover:shadow-md focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2 motion-reduce:transform-none motion-reduce:transition-none`}
    >
      <div className="flex items-start justify-between gap-3">
        <h2 className="line-clamp-2 text-base font-semibold text-slate-950 transition-colors duration-200 group-hover:text-emerald-950">
          {project.name}
        </h2>
        <ProjectStatusBadge status={project.status} />
      </div>
      <div className="mt-2 flex flex-wrap gap-2">
        <span className={`${badgeClass} bg-sky-100 text-sky-800`}>
          {projectTypeLabels[project.projectType]}
        </span>
        {project.templateId ? (
          <span className={`${badgeClass} bg-violet-100 text-violet-800`}>
            来自模板 v{project.templateVersion ?? 1}
          </span>
        ) : null}
        {project.parentProjectId ? (
          <span className={`${badgeClass} bg-slate-100 text-slate-600`}>子项目</span>
        ) : null}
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
