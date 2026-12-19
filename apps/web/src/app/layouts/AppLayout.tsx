import { useEffect, useState, type FormEvent, type ReactNode } from "react";
import { Link, Outlet, useLocation, useNavigate } from "react-router-dom";

import { UserMenu } from "../../features/auth/UserMenu";
import { NotificationCenter } from "../../features/automation/NotificationCenter";
import { QuickRecordDialog } from "../../features/records/QuickRecordDialog";

type NavigationIconName =
  | "home"
  | "folder"
  | "book"
  | "library"
  | "chart"
  | "sparkles"
  | "search"
  | "edit";

interface NavigationItem {
  to: string;
  label: string;
  icon: NavigationIconName;
  active: (pathname: string) => boolean;
}

function matchesPrefix(pathname: string, base: string): boolean {
  return pathname === base || pathname.startsWith(`${base}/`);
}

const primaryNavigation: NavigationItem[] = [
  {
    to: "/",
    label: "今日",
    icon: "home",
    active: (pathname) =>
      pathname === "/" || matchesPrefix(pathname, "/records"),
  },
  {
    to: "/projects",
    label: "项目",
    icon: "folder",
    active: (pathname) =>
      matchesPrefix(pathname, "/projects") || matchesPrefix(pathname, "/templates"),
  },
  {
    to: "/practice",
    label: "复习",
    icon: "book",
    active: (pathname) => matchesPrefix(pathname, "/practice"),
  },
  {
    to: "/knowledge",
    label: "资料库",
    icon: "library",
    active: (pathname) =>
      matchesPrefix(pathname, "/knowledge") ||
      matchesPrefix(pathname, "/attachments") ||
      matchesPrefix(pathname, "/sharing"),
  },
  {
    to: "/stats",
    label: "回顾",
    icon: "chart",
    active: (pathname) =>
      matchesPrefix(pathname, "/stats") ||
      matchesPrefix(pathname, "/mastery") ||
      matchesPrefix(pathname, "/archives") ||
      matchesPrefix(pathname, "/questions"),
  },
];

const assistantItem: NavigationItem = {
  to: "/ai",
  label: "AI 助手",
  icon: "sparkles",
  active: (pathname) => matchesPrefix(pathname, "/ai"),
};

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
  book: (
    <>
      <path d="M12 6.5C10 4.8 7.2 4.5 4 5v13c3.2-.5 6-.2 8 1.5 2-1.7 4.8-2 8-1.5V5c-3.2-.5-6-.2-8 1.5z" />
      <path d="M12 6.5v13" />
    </>
  ),
  library: (
    <>
      <path d="M4 5.5A1.5 1.5 0 0 1 5.5 4H9v16H5.5A1.5 1.5 0 0 1 4 18.5z" />
      <path d="M9 4h5.5A1.5 1.5 0 0 1 16 5.5v13a1.5 1.5 0 0 1-1.5 1.5H9" />
      <path d="m17.5 5 3 15" />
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
  sparkles: (
    <>
      <path d="m12 3 1.7 5.3L19 10l-5.3 1.7L12 17l-1.7-5.3L5 10l5.3-1.7z" />
      <path d="m19 16 .8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z" />
    </>
  ),
  search: (
    <>
      <circle cx="11" cy="11" r="7" />
      <path d="m20 20-4-4" />
    </>
  ),
  edit: (
    <>
      <path d="M4 20h4l10-10a2.8 2.8 0 0 0-4-4L4 16v4Z" />
      <path d="m13 7 4 4" />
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

function BrandMark({ className = "h-9 w-9" }: { className?: string }) {
  return (
    <span
      aria-hidden="true"
      className={`flex shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-emerald-700 to-emerald-950 text-white shadow-sm ${className}`}
    >
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth={1.6}
        strokeLinecap="round"
        strokeLinejoin="round"
        className="h-[55%] w-[55%]"
      >
        <path d="M12 6.5C10.1 5 7.3 4.6 4.5 5v13c2.8-.4 5.6 0 7.5 1.5 1.9-1.5 4.7-1.9 7.5-1.5V5c-2.8-.4-5.6 0-7.5 1.5Z" />
        <path d="M12 6.5v13" />
      </svg>
    </span>
  );
}

function sidebarNavItemClass(isActive: boolean): string {
  return [
    "flex min-h-11 items-center gap-3 rounded-xl px-3 py-2 text-sm font-medium transition-colors duration-150",
    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2",
    isActive
      ? "bg-emerald-100 text-emerald-900"
      : "text-slate-600 hover:bg-slate-100 hover:text-slate-900",
  ].join(" ");
}

function mobileNavItemClass(isActive: boolean): string {
  return [
    "flex min-h-14 min-w-0 flex-1 flex-col items-center justify-center gap-0.5 rounded-xl px-1 py-1.5 text-[11px] font-medium transition-colors duration-150",
    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2",
    isActive
      ? "bg-emerald-100 text-emerald-900"
      : "text-slate-500 hover:bg-slate-100 hover:text-slate-900",
  ].join(" ");
}

const headerIconButtonClass =
  "inline-flex h-11 w-11 shrink-0 items-center justify-center rounded-xl text-slate-600 transition-colors duration-150 hover:bg-slate-100 hover:text-slate-900 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2";

const brandLinkClass =
  "flex items-center gap-3 rounded-xl px-2 py-1 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2";

export function AppLayout() {
  const location = useLocation();
  const navigate = useNavigate();
  const { pathname } = location;
  const [searchText, setSearchText] = useState("");
  const [quickRecordOpen, setQuickRecordOpen] = useState(false);
  const [quickRecordToast, setQuickRecordToast] = useState<string | null>(null);

  useEffect(() => {
    if (pathname === "/search") {
      setSearchText(new URLSearchParams(location.search).get("q") ?? "");
    }
  }, [location.search, pathname]);

  useEffect(() => {
    if (!quickRecordToast) return;
    const timer = window.setTimeout(() => setQuickRecordToast(null), 4000);
    return () => window.clearTimeout(timer);
  }, [quickRecordToast]);

  function handleSearchSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const query = searchText.trim();
    navigate(query ? `/search?q=${encodeURIComponent(query)}` : "/search");
  }

  const assistantActive = assistantItem.active(pathname);

  return (
    <div className="min-h-screen text-slate-900">
      <a
        href="#main-content"
        className="sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-[60] focus:rounded-lg focus:bg-slate-900 focus:px-4 focus:py-2 focus:text-sm focus:font-medium focus:text-white"
      >
        跳到主要内容
      </a>

      <aside className="fixed inset-y-0 left-0 z-20 hidden w-60 flex-col border-r border-slate-200/80 bg-white px-4 py-6 md:flex">
        <Link to="/" className={brandLinkClass}>
          <BrandMark />
          <span>
            <span className="block text-base font-semibold tracking-tight text-slate-900">
              Learna
            </span>
            <span className="block text-xs text-slate-500">
              每天知道从哪继续
            </span>
          </span>
        </Link>

        <nav
          className="mt-7 min-h-0 flex-1 overflow-y-auto pr-1"
          aria-label="主导航"
        >
          <div className="space-y-1">
            {primaryNavigation.map((item) => {
              const active = item.active(pathname);
              return (
                <Link
                  key={item.to}
                  to={item.to}
                  aria-current={active ? "page" : undefined}
                  className={sidebarNavItemClass(active)}
                >
                  <NavIcon name={item.icon} />
                  {item.label}
                </Link>
              );
            })}
          </div>

          <div className="mt-5 border-t border-slate-200/80 pt-4">
            <Link
              to={assistantItem.to}
              aria-current={assistantActive ? "page" : undefined}
              className={sidebarNavItemClass(assistantActive)}
            >
              <NavIcon name={assistantItem.icon} />
              {assistantItem.label}
            </Link>
          </div>
        </nav>

        <div className="mt-4 border-t border-slate-200/80 pt-3">
          <UserMenu variant="sidebar" />
        </div>
      </aside>

      <div className="min-w-0 md:pl-60">
        <header className="sticky top-0 z-20 flex h-16 items-center gap-2 border-b border-slate-200/80 bg-white/85 px-3 backdrop-blur-md sm:px-6 md:gap-4 md:px-8">
          <Link
            to="/"
            className="flex min-h-11 items-center gap-2 rounded-lg pr-1 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2 md:hidden"
            aria-label="Learna 首页"
          >
            <BrandMark className="h-8 w-8 rounded-lg" />
            <span className="hidden text-[15px] font-semibold tracking-tight text-slate-900 min-[380px]:inline">
              Learna
            </span>
          </Link>

          <form
            role="search"
            onSubmit={handleSearchSubmit}
            className="relative hidden min-w-0 flex-1 md:block md:max-w-md"
          >
            <label htmlFor="global-search" className="sr-only">
              搜索全部内容
            </label>
            <svg
              aria-hidden="true"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth={1.75}
              strokeLinecap="round"
              strokeLinejoin="round"
              className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-slate-400"
            >
              <circle cx="11" cy="11" r="7" />
              <path d="m20 20-4-4" />
            </svg>
            <input
              id="global-search"
              type="search"
              value={searchText}
              onChange={(event) => setSearchText(event.target.value)}
              maxLength={100}
              placeholder="搜索项目、任务、笔记与记录…"
              className="h-10 w-full rounded-[10px] border border-slate-200 bg-slate-50/80 pl-10 pr-3 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 hover:border-slate-300 focus:border-emerald-600 focus:bg-white focus:ring-2 focus:ring-emerald-600/15"
            />
          </form>

          <div className="ml-auto flex items-center gap-0.5 sm:gap-1">
            <Link
              to="/search"
              className={`${headerIconButtonClass} md:hidden`}
              aria-label="搜索全部内容"
              title="搜索"
            >
              <NavIcon name="search" />
            </Link>
            <Link
              to={assistantItem.to}
              aria-current={assistantActive ? "page" : undefined}
              aria-label={assistantItem.label}
              title={assistantItem.label}
              className={`${headerIconButtonClass} ${
                assistantActive ? "bg-emerald-100 text-emerald-900" : ""
              }`}
            >
              <NavIcon name="sparkles" />
            </Link>
            <NotificationCenter />
            <button
              type="button"
              onClick={() => setQuickRecordOpen(true)}
              aria-label="记一笔"
              title="记一笔"
              className="inline-flex h-11 shrink-0 items-center justify-center gap-1.5 rounded-[10px] bg-emerald-600 px-3 text-sm font-semibold text-white shadow-sm transition-colors duration-150 hover:bg-emerald-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2 md:px-4"
            >
              <NavIcon name="edit" />
              <span className="hidden md:inline">记一笔</span>
            </button>
            <div className="md:hidden">
              <UserMenu variant="mobile" />
            </div>
          </div>
        </header>

        <main
          id="main-content"
          tabIndex={-1}
          className="mx-auto w-full max-w-6xl px-4 pb-28 pt-6 outline-none sm:px-6 md:px-8 md:pb-12 md:pt-8"
        >
          <Outlet />
        </main>
      </div>

      <nav
        className="fixed inset-x-0 bottom-0 z-20 border-t border-slate-200/80 bg-white/95 px-2 pb-[max(0.5rem,env(safe-area-inset-bottom))] pt-1.5 shadow-[0_-10px_28px_-18px_rgba(18,35,30,0.28)] backdrop-blur-sm md:hidden"
        aria-label="主要导航"
      >
        <div className="mx-auto grid max-w-lg grid-cols-5 gap-1">
          {primaryNavigation.map((item) => {
            const active = item.active(pathname);
            return (
              <Link
                key={item.to}
                to={item.to}
                aria-current={active ? "page" : undefined}
                className={mobileNavItemClass(active)}
              >
                <NavIcon name={item.icon} />
                <span>{item.label}</span>
              </Link>
            );
          })}
        </div>
      </nav>

      <QuickRecordDialog
        open={quickRecordOpen}
        onClose={() => setQuickRecordOpen(false)}
        onSaved={(minutes) => {
          setQuickRecordOpen(false);
          setQuickRecordToast(`已记录 ${minutes} 分钟，可在今日档案查看。`);
        }}
      />

      {quickRecordToast ? (
        <div
          role="status"
          aria-live="polite"
          className="fixed inset-x-4 bottom-24 z-50 mx-auto max-w-sm rounded-xl bg-slate-900 px-4 py-3 text-center text-sm font-medium text-white shadow-xl md:inset-x-auto md:bottom-6 md:left-auto md:right-6 md:mx-0 md:text-left"
        >
          {quickRecordToast}
        </div>
      ) : null}
    </div>
  );
}
