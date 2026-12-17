import type { ReactNode } from "react";

interface PlaceholderPageProps {
  title: string;
  description: string;
  children?: ReactNode;
}

export function PlaceholderPage({
  title,
  description,
  children,
}: PlaceholderPageProps) {
  return (
    <section className="space-y-3">
      <p className="text-xs font-semibold uppercase tracking-[0.18em] text-slate-500">
        后续版本
      </p>
      <h1 className="text-2xl font-semibold tracking-tight text-slate-950">
        {title}
      </h1>
      <p className="max-w-2xl text-sm leading-6 text-slate-600">{description}</p>
      {children}
    </section>
  );
}
