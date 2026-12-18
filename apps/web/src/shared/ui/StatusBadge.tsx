import { badgeClass } from "./styles";
import type { components } from "../api/generated/schema";

export type ProjectStatus = components["schemas"]["ProjectStatus"];

const projectStatusLabels: Record<ProjectStatus, string> = {
  active: "进行中",
  paused: "暂停",
  completed: "已完成",
  archived: "已归档",
};

const projectStatusClass: Record<ProjectStatus, string> = {
  active: "bg-emerald-100 text-emerald-800",
  paused: "bg-amber-100 text-amber-800",
  completed: "bg-sky-100 text-sky-800",
  archived: "bg-slate-200 text-slate-700",
};

export function ProjectStatusBadge({ status }: { status: ProjectStatus }) {
  return (
    <span className={`${badgeClass} ${projectStatusClass[status]}`}>
      {projectStatusLabels[status]}
    </span>
  );
}

export function projectStatusLabel(status: ProjectStatus | "all"): string {
  return status === "all" ? "全部" : projectStatusLabels[status];
}

export function ProgressBar({
  percent,
  tone = "emerald",
}: {
  percent: number | null | undefined;
  tone?: "emerald" | "sky" | "amber";
}) {
  const known = percent != null && Number.isFinite(percent);
  const clamped = known ? Math.max(0, Math.min(100, percent)) : 0;
  const toneClass = {
    emerald: "bg-emerald-500",
    sky: "bg-sky-500",
    amber: "bg-amber-500",
  }[tone];

  return (
    <div
      className="h-2 w-full overflow-hidden rounded-full bg-slate-100 shadow-[inset_0_1px_2px_rgb(15_23_42/0.05)]"
      role="progressbar"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={known ? Math.round(clamped) : undefined}
      aria-label={known ? "进度" : "进度未知"}
    >
      <div
        className={`h-full rounded-full transition-[width] duration-500 ease-out motion-reduce:transition-none ${known ? toneClass : "bg-slate-300"}`}
        style={{ width: `${known ? clamped : 100}%` }}
      />
    </div>
  );
}

export function AiExcludedBadge() {
  return (
    <span className={`${badgeClass} bg-slate-100 text-slate-600`}>不参与 AI</span>
  );
}
