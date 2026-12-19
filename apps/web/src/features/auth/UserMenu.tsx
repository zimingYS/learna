import { useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";

import { useAuth } from "./AuthProvider";
import { describeAuthError } from "./errors";

interface UserMenuProps {
  variant: "sidebar" | "mobile";
}

const menuItemClass =
  "flex min-h-10 w-full items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2";

function SettingsIcon() {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      className="h-[18px] w-[18px] shrink-0"
    >
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1-2.8 2.8-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.6v.1h-4V21a1.7 1.7 0 0 0-1-1.6 1.7 1.7 0 0 0-1.9.3l-.1.1L4.2 17l.1-.1a1.7 1.7 0 0 0 .3-1.9A1.7 1.7 0 0 0 3 14H2.9v-4H3a1.7 1.7 0 0 0 1.6-1 1.7 1.7 0 0 0-.3-1.9L4.2 7 7 4.2l.1.1a1.7 1.7 0 0 0 1.9.3A1.7 1.7 0 0 0 10 3V2.9h4V3a1.7 1.7 0 0 0 1 1.6 1.7 1.7 0 0 0 1.9-.3l.1-.1L19.8 7l-.1.1a1.7 1.7 0 0 0-.3 1.9 1.7 1.7 0 0 0 1.6 1h.1v4H21a1.7 1.7 0 0 0-1.6 1Z" />
    </svg>
  );
}

export function UserMenu({ variant }: UserMenuProps) {
  const { user, logout } = useAuth();
  const [isOpen, setIsOpen] = useState(false);
  const [isLoggingOut, setIsLoggingOut] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!isOpen) {
      return;
    }

    function handlePointerDown(event: PointerEvent) {
      if (menuRef.current && !menuRef.current.contains(event.target as Node)) {
        setIsOpen(false);
      }
    }

    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setIsOpen(false);
        triggerRef.current?.focus();
      }
    }

    document.addEventListener("pointerdown", handlePointerDown);
    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("pointerdown", handlePointerDown);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [isOpen]);

  if (!user) {
    return null;
  }

  async function handleLogout() {
    setIsLoggingOut(true);
    setError(null);

    try {
      await logout();
    } catch (caught) {
      setError(describeAuthError(caught));
      setIsLoggingOut(false);
    }
  }

  const isSidebar = variant === "sidebar";
  const initial = user.displayName.trim().slice(0, 1).toUpperCase() || "U";

  return (
    <div ref={menuRef} className="relative">
      <button
        ref={triggerRef}
        type="button"
        className={
          isSidebar
            ? "flex min-h-11 w-full items-center gap-2.5 rounded-xl p-1.5 text-left transition-colors duration-150 hover:bg-slate-100 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2"
            : "flex h-11 w-11 items-center justify-center rounded-full transition-colors duration-150 hover:bg-slate-100 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2"
        }
        aria-label="打开账户菜单"
        aria-haspopup="menu"
        aria-expanded={isOpen}
        onClick={() => setIsOpen((value) => !value)}
      >
        <span
          aria-hidden="true"
          className="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-emerald-900 text-xs font-semibold text-white"
        >
          {initial}
        </span>
        {isSidebar ? (
          <>
            <span className="min-w-0 flex-1">
              <span className="block truncate text-sm font-medium text-slate-900">
                {user.displayName}
              </span>
              <span className="block truncate text-xs text-slate-500">
                {user.email}
              </span>
            </span>
            <svg
              aria-hidden="true"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth={1.75}
              strokeLinecap="round"
              strokeLinejoin="round"
              className={`h-4 w-4 shrink-0 text-slate-400 transition-transform duration-150 ${
                isOpen ? "rotate-180" : ""
              }`}
            >
              <path d="m6 15 6-6 6 6" />
            </svg>
          </>
        ) : null}
      </button>

      {isOpen ? (
        <div
          role="menu"
          className={`absolute z-30 w-64 rounded-2xl border border-slate-200/90 bg-white p-2 shadow-lg ${
            isSidebar ? "bottom-full left-0 mb-2 w-full" : "right-0 top-full mt-2"
          }`}
        >
          <div className="px-3 py-2">
            <p className="truncate text-sm font-medium text-slate-900">
              {user.displayName}
            </p>
            <p className="truncate text-xs text-slate-500">{user.email}</p>
          </div>
          <div className="my-1 border-t border-slate-200/80" />
          <Link
            to="/settings"
            role="menuitem"
            onClick={() => setIsOpen(false)}
            className={`${menuItemClass} text-slate-700 hover:bg-slate-100 hover:text-slate-950`}
          >
            <SettingsIcon />
            设置
          </Link>
          <button
            type="button"
            role="menuitem"
            onClick={() => {
              void handleLogout();
            }}
            disabled={isLoggingOut}
            className={`${menuItemClass} text-rose-600 hover:bg-rose-50 disabled:cursor-not-allowed disabled:opacity-60`}
          >
            {isLoggingOut ? "退出中…" : "退出登录"}
          </button>
          {error ? (
            <p role="alert" className="px-3 pb-1 text-xs leading-5 text-rose-600">
              {error}
            </p>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
