import { useState } from "react";
import { useQueries, useQuery } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import { ProjectCreateDialog } from "../../features/projects/ProjectCreateDialog";
import {
  getProject,
  listProjects,
  type Project,
  type ProjectDetail,
} from "../../features/projects/api";
import { projectTypeLabels } from "../../features/projects/labels";
import { summarizeProjectNextStep } from "../../features/projects/nextStep";
import { formatDateTime, formatMinutes } from "../../shared/lib/date";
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
  const projectDetails = useQueries({
    queries: projects.map((project) => ({
      queryKey: ["project", project.id],
      queryFn: () => getProject(project.id),
    })),
  });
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
        {projects.map((project, index) => (
          <li key={project.id}>
            <ProjectCard
              project={project}
              detail={projectDetails[index]?.data}
              detailPending={projectDetails[index]?.isPending ?? false}
              timezone={timezone}
            />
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

function ProjectCard({
  project,
  detail,
  detailPending,
  timezone,
}: {
  project: Project;
  detail?: ProjectDetail;
  detailPending: boolean;
  timezone: string;
}) {
  const summary = detail
    ? summarizeProjectNextStep(
        detail.stages,
        detail.goals,
        detail.tasks,
        new Set<string>(),
      )
    : null;
  const stageName = summary?.activeStage?.name ?? summary?.nextStage?.name ?? null;

  return (
    <Link
      to={`/projects/${project.id}`}
      className={`${cardClass} group flex h-full flex-col transition-[transform,box-shadow,border-color] duration-200 hover:-translate-y-0.5 hover:border-slate-300 hover:shadow-md focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2 motion-reduce:transform-none motion-reduce:transition-none`}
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
      </div>
      <p
        className={`mt-3 line-clamp-2 min-h-10 text-sm leading-6 ${
          project.outcome ? "text-slate-700" : "text-slate-500"
        }`}
      >
        {project.outcome || project.description || "还没写下目标成果"}
      </p>
      <div className="mt-4 rounded-xl border border-slate-100 bg-slate-50/80 p-3">
        {detailPending ? (
          <p className="text-xs text-slate-500">正在整理当前阶段与下一步…</p>
        ) : summary ? (
          <>
            <div className="flex items-center justify-between gap-2 text-xs">
              <span className="font-medium text-slate-500">当前阶段</span>
              <span className="truncate text-slate-700">{stageName ?? "还没设阶段"}</span>
            </div>
            <div className="mt-2 border-t border-slate-100 pt-2">
              <p className="text-xs font-medium text-slate-500">下一步</p>
              {summary.nextTask ? (
                <>
                  <p className="mt-1 line-clamp-2 text-sm font-medium text-slate-900">
                    {summary.nextTask.title}
                  </p>
                  <p className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-slate-500">
                    {summary.nextTask.estimatedMinutes != null ? (
                      <span>预计 {formatMinutes(summary.nextTask.estimatedMinutes)}</span>
                    ) : (
                      <span>还没估时</span>
                    )}
                    {summary.nextTask.resumePoint.trim() ? (
                      <span className="text-amber-700">有上次停下的位置</span>
                    ) : null}
                  </p>
                </>
              ) : (
                <p className="mt-1 text-sm text-slate-600">
                  {summary.remainingTaskCount > 0
                    ? "下一步被前置任务阻塞"
                    : (detail?.tasks.length ?? 0) === 0
                      ? "还没有任务"
                      : "任务都已完成"}
                </p>
              )}
            </div>
          </>
        ) : (
          <p className="text-xs text-slate-500">暂时无法读取阶段与下一步</p>
        )}
      </div>
      <div className="mt-auto flex items-center justify-between gap-3 pt-4 text-xs text-slate-500">
        <span className="flex min-w-0 items-center gap-2">
          {project.aiExcluded ? <AiExcludedBadge /> : null}
          <span className="line-clamp-1 min-w-0">
            {summary?.latestCompletedTask
              ? `最近完成：${summary.latestCompletedTask.title}`
              : "最近完成：暂无"}
          </span>
        </span>
        <span className="shrink-0 text-slate-400">
          更新于 {formatDateTime(project.updatedAt, timezone)}
        </span>
      </div>
    </Link>
  );
}
