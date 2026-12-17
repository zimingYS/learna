import type { ReactNode } from "react";
import { Link, NavLink } from "react-router-dom";

import { AiExcludedBadge, ProjectStatusBadge } from "../../shared/ui/StatusBadge";
import type { Project } from "./api";

export type ProjectTab = "overview" | "kb" | "ai";

const tabs: Array<{ id: ProjectTab; label: string; suffix: string }> = [
  { id: "overview", label: "概览", suffix: "" },
  { id: "kb", label: "知识库", suffix: "/kb" },
  { id: "ai", label: "AI 对话", suffix: "/ai" },
];

export function ProjectHeader({
  project,
  actions,
}: {
  project: Project;
  actions?: ReactNode;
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
        <div>
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="text-2xl font-semibold tracking-tight text-slate-950">
              {project.name}
            </h1>
            <ProjectStatusBadge status={project.status} />
            {project.aiExcluded ? <AiExcludedBadge /> : null}
          </div>
          {project.description ? (
            <p className="mt-2 max-w-3xl text-sm leading-6 text-slate-600">
              {project.description}
            </p>
          ) : null}
        </div>
        {actions ? <div className="flex flex-wrap items-center gap-2">{actions}</div> : null}
      </header>
      <nav
        aria-label="项目页面"
        className="flex gap-1 border-b border-slate-200"
      >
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
