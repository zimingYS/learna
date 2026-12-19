import { Link } from "react-router-dom";

export interface SectionTab {
  to: string;
  label: string;
  active: boolean;
}

export function SectionTabs({
  label,
  tabs,
}: {
  label: string;
  tabs: SectionTab[];
}) {
  return (
    <nav
      aria-label={label}
      className="-mx-1 flex items-center gap-1 overflow-x-auto border-b border-slate-200 pb-px"
    >
      {tabs.map((tab) => (
        <Link
          key={tab.to}
          to={tab.to}
          aria-current={tab.active ? "page" : undefined}
          className={`inline-flex min-h-11 shrink-0 items-center whitespace-nowrap rounded-t-lg border-b-2 px-3 text-sm transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2 ${
            tab.active
              ? "border-emerald-600 font-semibold text-emerald-900"
              : "border-transparent font-medium text-slate-500 hover:border-slate-300 hover:text-slate-900"
          }`}
        >
          {tab.label}
        </Link>
      ))}
    </nav>
  );
}
