import type { ReactNode } from "react";

export function PageHeader({
  eyebrow = "Learna V0.5",
  title,
  description,
  actions,
}: {
  eyebrow?: string;
  title: string;
  description?: ReactNode;
  actions?: ReactNode;
}) {
  return (
    <header className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
      <div className="min-w-0">
        <p className="text-xs font-semibold uppercase tracking-[0.2em] text-emerald-700">
          {eyebrow}
        </p>
        <h1 className="mt-2 text-balance break-words text-3xl font-semibold leading-tight tracking-tight text-slate-950">
          {title}
        </h1>
        {description ? (
          <div className="mt-2 max-w-2xl text-pretty text-sm leading-6 text-slate-600">
            {description}
          </div>
        ) : null}
      </div>
      {actions ? (
        <div className="flex shrink-0 flex-wrap items-center gap-2">{actions}</div>
      ) : null}
    </header>
  );
}
