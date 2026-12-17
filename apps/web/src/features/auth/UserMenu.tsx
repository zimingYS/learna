import { useEffect, useRef, useState } from "react";

import { useAuth } from "./AuthProvider";
import { describeAuthError } from "./errors";

interface UserMenuProps {
  variant: "sidebar" | "mobile";
}

const logoutButtonClass =
  "rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-sm font-medium text-slate-700 transition-colors hover:bg-slate-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60";

export function UserMenu({ variant }: UserMenuProps) {
  const { user, logout } = useAuth();
  const [isOpen, setIsOpen] = useState(false);
  const [isLoggingOut, setIsLoggingOut] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!isOpen) {
      return;
    }

    function handlePointerDown(event: PointerEvent) {
      if (menuRef.current && !menuRef.current.contains(event.target as Node)) {
        setIsOpen(false);
      }
    }

    document.addEventListener("pointerdown", handlePointerDown);
    return () => document.removeEventListener("pointerdown", handlePointerDown);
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

  if (variant === "sidebar") {
    return (
      <div className="mt-4 border-t border-slate-200 pt-4">
        <p className="truncate text-sm font-medium text-slate-900">
          {user.displayName}
        </p>
        <p className="truncate text-xs text-slate-500">{user.email}</p>
        <button
          type="button"
          onClick={() => {
            void handleLogout();
          }}
          disabled={isLoggingOut}
          className={`mt-3 w-full ${logoutButtonClass}`}
        >
          {isLoggingOut ? "退出中…" : "退出登录"}
        </button>
        {error ? (
          <p role="alert" className="mt-2 text-xs leading-5 text-rose-600">
            {error}
          </p>
        ) : null}
      </div>
    );
  }

  return (
    <div ref={menuRef} className="relative">
      <button
        type="button"
        className="flex h-9 w-9 items-center justify-center rounded-full bg-slate-900 text-sm font-semibold text-white focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2"
        aria-label="打开账户菜单"
        aria-haspopup="menu"
        aria-expanded={isOpen}
        onClick={() => setIsOpen((value) => !value)}
      >
        {user.displayName.slice(0, 1).toUpperCase()}
      </button>
      {isOpen ? (
        <div
          role="menu"
          className="absolute right-0 z-30 mt-2 w-64 rounded-xl border border-slate-200 bg-white p-3 shadow-lg"
        >
          <p className="truncate text-sm font-medium text-slate-900">
            {user.displayName}
          </p>
          <p className="truncate text-xs text-slate-500">{user.email}</p>
          <button
            type="button"
            role="menuitem"
            onClick={() => {
              void handleLogout();
            }}
            disabled={isLoggingOut}
            className="mt-3 w-full rounded-lg bg-slate-900 px-3 py-2 text-sm font-medium text-white transition-colors hover:bg-slate-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60"
          >
            {isLoggingOut ? "退出中…" : "退出登录"}
          </button>
          {error ? (
            <p role="alert" className="mt-2 text-xs leading-5 text-rose-600">
              {error}
            </p>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
