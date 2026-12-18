import { useState, type ReactNode } from "react";
import { Link, NavLink, Outlet, useLocation } from "react-router-dom";

import { UserMenu } from "../../features/auth/UserMenu";
import { NotificationCenter } from "../../features/automation/NotificationCenter";
import { Modal } from "../../shared/ui/Modal";
import { primaryButtonClass } from "../../shared/ui/styles";

type NavigationIconName =
  | "home"
  | "folder"
  | "target"
  | "book"
  | "chart"
  | "library"
  | "paperclip"
  | "share"
  | "layout"
  | "search"
  | "sparkles"
  | "sliders"
  | "menu";

interface NavigationItem {
  to: string;
  label: string;
  icon: NavigationIconName;
  end?: boolean;
}

interface NavigationGroup {
  title: string;
  items: NavigationItem[];
}

const navigationGroups: NavigationGroup[] = [
  {
    title: "学习",
    items: [
      { to: "/", label: "首页", icon: "home", end: true },
      { to: "/projects", label: "项目", icon: "folder" },
      { to: "/mastery", label: "掌握度", icon: "target" },
      { to: "/practice", label: "练习", icon: "book" },
      { to: "/stats", label: "统计", icon: "chart" },
    ],
  },
  {
    title: "内容",
    items: [
      { to: "/knowledge", label: "知识库", icon: "library" },
      { to: "/attachments", label: "附件", icon: "paperclip" },
      { to: "/sharing", label: "共享", icon: "share" },
      { to: "/templates", label: "模板", icon: "layout" },
      { to: "/search", label: "搜索", icon: "search" },
    ],
  },
  {
    title: "助手",
    items: [{ to: "/ai", label: "AI", icon: "sparkles" }],
  },
  {
    title: "系统",
    items: [{ to: "/settings", label: "设置", icon: "sliders" }],
  },
];

const mobilePrimaryItems = navigationGroups
  .flatMap((group) => group.items)
  .filter((item) => ["/", "/projects", "/knowledge", "/ai"].includes(item.to));

const navigationItems = navigationGroups.flatMap((group) => group.items);

function matchesPath(pathname: string, item: NavigationItem): boolean {
  return item.end
    ? pathname === item.to
    : pathname === item.to || pathname.startsWith(`${item.to}/`);
}

const navigationIcons: Record<NavigationIconName, ReactNode> = {
  home: (
    <>
      <path d="M3 10.5 12 3l9 7.5" />
      <path d="M5.5 9.5V21h13V9.5" />
      <path d="M9.5 21v-6h5v6" />
    </>
  ),
  folder: (
    <path d="M3 7.5A2.5 2.5 0 0 1 5.5 5h3.6l2 2.2h7.4A2.5 2.5 0 0 1 21 9.7v7.8a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5z" />
  ),
  target: (
    <>
      <circle cx="12" cy="12" r="8.5" />
      <circle cx="12" cy="12" r="4" />
      <circle cx="12" cy="12" r="0.8" fill="currentColor" stroke="none" />
    </>
  ),
  book: (
    <>
      <path d="M12 6.5C10 4.8 7.2 4.5 4 5v13c3.2-.5 6-.2 8 1.5 2-1.7 4.8-2 8-1.5V5c-3.2-.5-6-.2-8 1.5z" />
      <path d="M12 6.5v13" />
    </>
  ),
  chart: (
    <>
      <path d="M4 20V10" />
      <path d="M10 20V4" />
      <path d="M16 20v-7" />
      <path d="M22 20H2" />
    </>
  ),
  library: (
    <>
      <path d="M4 5.5A1.5 1.5 0 0 1 5.5 4H9v16H5.5A1.5 1.5 0 0 1 4 18.5z" />
      <path d="M9 4h5.5A1.5 1.5 0 0 1 16 5.5v13a1.5 1.5 0 0 1-1.5 1.5H9" />
      <path d="m17.5 5 3 15" />
    </>
  ),
  paperclip: (
    <path d="m21 11.5-8.5 8.5a5 5 0 0 1-7.1-7.1l8.5-8.5a3.3 3.3 0 0 1 4.7 4.7l-8.5 8.5a1.7 1.7 0 0 1-2.4-2.4l7.9-7.9" />
  ),
  share: (
    <>
      <circle cx="18" cy="5" r="2.5" />
      <circle cx="6" cy="12" r="2.5" />
      <circle cx="18" cy="19" r="2.5" />
      <path d="m8.2 10.8 7.6-4.4" />
      <path d="m8.2 13.2 7.6 4.4" />
    </>
  ),
  layout: (
    <>
      <rect x="3" y="4" width="18" height="16" rx="2" />
      <path d="M3 10h18" />
      <path d="M9 10v10" />
    </>
  ),
  search: (
    <>
      <circle cx="11" cy="11" r="7" />
      <path d="m20 20-4-4" />
    </>
  ),
  sparkles: (
    <>
      <path d="m12 3 1.7 5.3L19 10l-5.3 1.7L12 17l-1.7-5.3L5 10l5.3-1.7z" />
      <path d="m19 16 .8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z" />
    </>
  ),
  sliders: (
    <>
      <path d="M4 6h8" />
      <path d="M17 6h3" />
      <circle cx="14.5" cy="6" r="2" />
      <path d="M4 12h3" />
      <path d="M12 12h8" />
      <circle cx="9.5" cy="12" r="2" />
      <path d="M4 18h8" />
      <path d="M17 18h3" />
      <circle cx="14.5" cy="18" r="2" />
    </>
  ),
  menu: (
    <>
      <path d="M4 7h16" />
      <path d="M4 12h16" />
      <path d="M4 17h16" />
    </>
  ),
};

function NavIcon({ name }: { name: NavigationIconName }) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className="h-[18px] w-[18px] shrink-0"
    >
      {navigationIcons[name]}
    </svg>
  );
}

function navItemClass(isActive: boolean): string {
  return [
    "flex items-center gap-3 rounded-xl px-3 py-2 text-sm font-medium transition-colors",
    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2",
    isActive
      ? "bg-slate-900 text-white shadow-sm"
      : "text-slate-600 hover:bg-slate-100 hover:text-slate-950",
  ].join(" ");
}

function mobileNavItemClass(isActive: boolean): string {
  return [
    "flex min-w-0 flex-1 flex-col items-center justify-center gap-0.5 rounded-xl px-1 py-1.5 text-[10px] font-medium transition-colors",
    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2",
    isActive
      ? "bg-slate-900 text-white shadow-sm"
      : "text-slate-500 hover:bg-slate-100 hover:text-slate-900",
  ].join(" ");
}

const brandLinkClass =
  "flex items-center gap-3 rounded-xl px-2 py-1 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2";

export function AppLayout() {
  const { pathname } = useLocation();
  const [moreOpen, setMoreOpen] = useState(false);
  const moreActive = navigationItems.some(
    (item) =>
      !mobilePrimaryItems.includes(item) && matchesPath(pathname, item),
  );

  return (
    <div className="min-h-screen text-slate-950">
      <a
        href="#main-content"
        className="sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-[60] focus:rounded-lg focus:bg-slate-900 focus:px-4 focus:py-2 focus:text-sm focus:font-medium focus:text-white"
      >
        跳到主要内容
      </a>

      <aside className="fixed inset-y-0 left-0 z-20 hidden w-60 flex-col border-r border-slate-200/90 bg-gradient-to-b from-white to-slate-50/80 px-4 py-6 md:flex">
        <Link to="/" className={brandLinkClass}>
          <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-gradient-to-br from-slate-800 to-slate-950 text-sm font-semibold text-white shadow-sm">
            L
          </span>
          <span>
            <span className="block text-base font-semibold tracking-tight">
              Learna
            </span>
            <span className="block text-xs text-slate-500">V0.5 · 知识系统</span>
          </span>
        </Link>

        <nav
          className="mt-5 min-h-0 flex-1 space-y-4 overflow-y-auto pr-1"
          aria-label="主导航"
        >
          {navigationGroups.map((group) => (
            <div key={group.title}>
              <p className="px-3 pb-1 text-[11px] font-semibold uppercase tracking-[0.18em] text-slate-400">
                {group.title}
              </p>
              <div className="space-y-0.5">
                {group.items.map((item) => (
                  <NavLink
                    key={item.to}
                    to={item.to}
                    end={item.end}
                    className={({ isActive }) => navItemClass(isActive)}
                  >
                    <NavIcon name={item.icon} />
                    {item.label}
                  </NavLink>
                ))}
              </div>
            </div>
          ))}
        </nav>

        <div className="mt-4 space-y-2">
          <Link to="/records/new" className={`${primaryButtonClass} w-full`}>
            记一笔
          </Link>
          <div className="flex items-center justify-between rounded-xl px-2 py-0.5">
            <span className="text-xs text-slate-500">站内通知</span>
            <NotificationCenter />
          </div>
        </div>
        <UserMenu variant="sidebar" />
      </aside>

      <div className="min-w-0 md:pl-60">
        <header className="sticky top-0 z-10 flex h-14 items-center justify-between border-b border-slate-200 bg-white/90 px-4 backdrop-blur md:hidden">
          <Link to="/" className={brandLinkClass}>
            <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-gradient-to-br from-slate-800 to-slate-950 text-xs font-semibold text-white shadow-sm">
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

        <main
          id="main-content"
          tabIndex={-1}
          className="mx-auto w-full max-w-6xl px-4 pb-28 pt-6 outline-none sm:px-6 md:px-8 md:pb-12 md:pt-10"
        >
          <Outlet />
        </main>
      </div>

      <nav
        className="fixed inset-x-0 bottom-0 z-20 border-t border-slate-200/90 bg-white/95 px-2 pb-[max(0.5rem,env(safe-area-inset-bottom))] pt-1.5 shadow-[0_-10px_28px_-18px_rgba(15,23,42,0.28)] backdrop-blur-sm md:hidden"
        aria-label="主要导航"
      >
        <div className="mx-auto flex max-w-lg items-stretch gap-1">
          {mobilePrimaryItems.map((item) => (
            <NavLink
              key={item.to}
              to={item.to}
              end={item.end}
              className={({ isActive }) => mobileNavItemClass(isActive)}
            >
              <NavIcon name={item.icon} />
              <span>{item.label}</span>
            </NavLink>
          ))}
          <button
            type="button"
            onClick={() => setMoreOpen(true)}
            aria-haspopup="dialog"
            aria-expanded={moreOpen}
            className={mobileNavItemClass(moreActive)}
          >
            <NavIcon name="menu" />
            <span>更多</span>
          </button>
        </div>
      </nav>

      <Modal
        open={moreOpen}
        title="全部功能"
        description="快速前往 Learna 的各个模块。"
        onClose={() => setMoreOpen(false)}
        size="md"
      >
        <div className="grid grid-cols-2 gap-x-4 gap-y-4 sm:grid-cols-3">
          {navigationGroups.map((group) => (
            <div key={group.title}>
              <p className="mb-1.5 px-2 text-[11px] font-semibold uppercase tracking-[0.18em] text-slate-400">
                {group.title}
              </p>
              <div className="space-y-0.5">
                {group.items.map((item) => (
                  <NavLink
                    key={item.to}
                    to={item.to}
                    end={item.end}
                    onClick={() => setMoreOpen(false)}
                    className={({ isActive }) => navItemClass(isActive)}
                  >
                    <NavIcon name={item.icon} />
                    {item.label}
                  </NavLink>
                ))}
              </div>
            </div>
          ))}
        </div>
        <div className="mt-4 border-t border-slate-100 pt-4">
          <Link
            to="/records/new"
            onClick={() => setMoreOpen(false)}
            className={`${primaryButtonClass} w-full`}
          >
            记一笔
          </Link>
        </div>
      </Modal>
    </div>
  );
}
