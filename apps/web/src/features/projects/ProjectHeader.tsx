import type { ReactNode } from "react";
import { Link, NavLink } from "react-router-dom";

import {
  AiExcludedBadge,
  ProgressBar,
  ProjectStatusBadge,
} from "../../shared/ui/StatusBadge";
import { badgeClass } from "../../shared/ui/styles";
import { formatMinutes } from "../../shared/lib/date";
import type { GoalProgress, Project } from "./api";
import {
  effectivePriorityLabel,
  progressSummary,
  projectTypeLabels,
} from "./labels";

export type ProjectTab = "overview" | "kb" | "ai";

const tabs: Array<{ id: ProjectTab; label: string; suffix: string }> = [
  { id: "overview", label: "概览", suffix: "" },
  { id: "kb", label: "知识库", suffix: "/kb" },
  { id: "ai", label: "AI 对话", suffix: "/ai" },
];

export function ProjectHeader({
  project,
  actions,
  projectProgress,
  parentName,
}: {
  project: Project;
  actions?: ReactNode;
  projectProgress?: GoalProgress;
  parentName?: string | null;
}) {
  return (
    <div className="space-y-4">
      <Link
        to="/projects"
        className="inline-flex text-sm font-medium text-slate-500 transition-colors hover:text-slate-800"
      >
        ← 返回项目列表
      </Link>
      <header className="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="break-words text-2xl font-semibold tracking-tight text-slate-950">
              {project.name}
            </h1>
            <ProjectStatusBadge status={project.status} />
            {project.aiExcluded ? <AiExcludedBadge /> : null}
          </div>
          <div className="mt-2 flex flex-wrap items-center gap-2">
            <span className={`${badgeClass} bg-emerald-50 text-emerald-700`}>
              {projectTypeLabels[project.projectType]}
            </span>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              {project.isRequired ? "必需" : "可选"} · 权重 {project.weight}
            </span>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              {effectivePriorityLabel(
                project.effectivePriority,
                project.priority,
              )}
            </span>
            {project.templateId ? (
              <span className={`${badgeClass} bg-violet-50 text-violet-700`}>
                来自模板 · v{project.templateVersion ?? 1}
              </span>
            ) : null}
          </div>
          {project.parentProjectId ? (
            <p className="mt-2 text-xs text-slate-500">
              父项目：
              <Link
                to={`/projects/${project.parentProjectId}`}
                className="font-medium text-emerald-700 hover:underline"
              >
                {parentName || "查看父项目"}
              </Link>
            </p>
          ) : null}
          {project.outcome ? (
            <div className="mt-3 max-w-3xl rounded-2xl border border-emerald-200/70 bg-emerald-50/70 px-4 py-3">
              <p className="text-[11px] font-semibold uppercase tracking-[0.16em] text-emerald-700">
                目标成果
              </p>
              <p className="mt-1 whitespace-pre-wrap text-sm leading-6 text-emerald-950">
                {project.outcome}
              </p>
            </div>
          ) : null}
          {project.currentLevel || project.weeklyMinutes != null ? (
            <dl className="mt-3 flex max-w-3xl flex-wrap gap-x-10 gap-y-3">
              {project.currentLevel ? (
                <div className="min-w-0 max-w-xl">
                  <dt className="text-xs font-medium text-slate-500">现在能独立做到</dt>
                  <dd className="mt-0.5 whitespace-pre-wrap text-sm leading-6 text-slate-700">
                    {project.currentLevel}
                  </dd>
                </div>
              ) : null}
              {project.weeklyMinutes != null ? (
                <div>
                  <dt className="text-xs font-medium text-slate-500">每周可投入</dt>
                  <dd className="mt-0.5 text-sm leading-6 text-slate-700">
                    {formatMinutes(project.weeklyMinutes)}
                  </dd>
                </div>
              ) : null}
            </dl>
          ) : null}
          {project.description ? (
            <p className="mt-2 max-w-3xl whitespace-pre-wrap text-sm leading-6 text-slate-600">
              {project.description}
            </p>
          ) : null}
          <p className="mt-2 text-xs text-slate-500">
            {project.startDate || project.dueDate
              ? `${project.startDate ?? "未设开始"} → ${project.dueDate ?? "未设截止"}`
              : "未设置起止日期"}
          </p>
          {projectProgress ? (
            <div className="mt-3 max-w-md space-y-2">
              <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-500">
                <span>项目进度</span>
                <span>{progressSummary(projectProgress)}</span>
              </div>
              <ProgressBar percent={projectProgress.percent} />
            </div>
          ) : null}
        </div>
        {actions ? (
          <div className="flex flex-wrap items-center gap-2">{actions}</div>
        ) : null}
      </header>
      <nav aria-label="项目页面" className="flex gap-1 border-b border-slate-200">
        {tabs.map((tab) => (
          <NavLink
            key={tab.id}
            to={`/projects/${project.id}${tab.suffix}`}
            end={tab.id === "overview"}
            className={({ isActive }) =>
              [
                "-mb-px border-b-2 px-4 py-2.5 text-sm font-medium transition-colors",
                isActive
                  ? "border-emerald-600 text-emerald-700"
                  : "border-transparent text-slate-500 hover:border-slate-300 hover:text-slate-800",
              ].join(" ")
            }
          >
            {tab.label}
          </NavLink>
        ))}
      </nav>
    </div>
  );
}
