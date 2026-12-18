import { Link, NavLink, Outlet } from "react-router-dom";

import { UserMenu } from "../../features/auth/UserMenu";
import { NotificationCenter } from "../../features/automation/NotificationCenter";

interface NavigationItem {
  to: string;
  label: string;
  end?: boolean;
}

const navigationItems: NavigationItem[] = [
  { to: "/", label: "首页", end: true },
  { to: "/projects", label: "项目" },
  { to: "/templates", label: "模板" },
  { to: "/search", label: "搜索" },
  { to: "/knowledge", label: "知识库" },
  { to: "/attachments", label: "附件" },
  { to: "/sharing", label: "共享" },
  { to: "/mastery", label: "掌握度" },
  { to: "/practice", label: "练习" },
  { to: "/ai", label: "AI" },
  { to: "/stats", label: "统计" },
  { to: "/settings", label: "设置" },
];

function navItemClass(isActive: boolean): string {
  return [
    "flex items-center rounded-xl px-3 py-2 text-sm font-medium transition-colors",
    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2",
    isActive
      ? "bg-slate-900 text-white shadow-sm"
      : "text-slate-600 hover:bg-slate-100 hover:text-slate-950",
  ].join(" ");
}

const brandLinkClass =
  "flex items-center gap-3 rounded-xl px-2 py-1 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2";

const primaryActionClass =
  "inline-flex items-center justify-center rounded-xl bg-emerald-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition-colors hover:bg-emerald-500 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2";

export function AppLayout() {
  return (
    <div className="min-h-screen bg-slate-50 text-slate-950">
      <aside className="fixed inset-y-0 left-0 z-20 hidden w-60 flex-col border-r border-slate-200 bg-white px-4 py-6 md:flex">
        <Link to="/" className={brandLinkClass}>
          <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-slate-900 text-sm font-semibold text-white">
            L
          </span>
          <span>
            <span className="block text-base font-semibold tracking-tight">
              Learna
            </span>
            <span className="block text-xs text-slate-500">V0.5 · 知识系统</span>
          </span>
        </Link>

        <nav className="mt-8 flex-1 space-y-1" aria-label="主导航">
          {navigationItems.map((item) => (
            <NavLink
              key={item.to}
              to={item.to}
              end={item.end}
              className={({ isActive }) => navItemClass(isActive)}
            >
              {item.label}
            </NavLink>
          ))}
        </nav>

        <Link to="/records/new" className={primaryActionClass}>
          记一笔
        </Link>
        <div className="mt-2 flex items-center justify-between rounded-xl px-1">
          <span className="text-xs text-slate-500">站内通知</span>
          <NotificationCenter />
        </div>
        <UserMenu variant="sidebar" />
      </aside>

      <div className="md:pl-60">
        <header className="sticky top-0 z-10 flex h-14 items-center justify-between border-b border-slate-200 bg-white/90 px-4 backdrop-blur md:hidden">
          <Link to="/" className={brandLinkClass}>
            <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-slate-900 text-xs font-semibold text-white">
              L
            </span>
            <span className="text-base font-semibold tracking-tight">Learna</span>
          </Link>
          <div className="flex items-center gap-2">
            <NotificationCenter />
            <Link
              to="/records/new"
              className="rounded-lg bg-emerald-600 px-3 py-1.5 text-sm font-semibold text-white transition-colors hover:bg-emerald-500 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2"
            >
              记一笔
            </Link>
            <UserMenu variant="mobile" />
          </div>
        </header>

        <main className="mx-auto w-full max-w-6xl px-4 pb-24 pt-6 sm:px-6 md:px-8 md:pb-12 md:pt-10">
          <Outlet />
        </main>
      </div>

      <nav
        className="fixed inset-x-0 bottom-0 z-20 flex gap-0.5 overflow-x-auto border-t border-slate-200 bg-white px-1 py-2 md:hidden"
        aria-label="主导航"
      >
        {navigationItems.map((item) => (
          <NavLink
            key={item.to}
            to={item.to}
            end={item.end}
            className={({ isActive }) =>
              `${navItemClass(isActive)} min-w-16 shrink-0 justify-center px-1 py-2 text-center text-[11px]`
            }
          >
            {item.label}
          </NavLink>
        ))}
      </nav>
    </div>
  );
}
