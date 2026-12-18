import { Link, Outlet } from "react-router-dom";

export function AuthLayout() {
  return (
    <div className="flex min-h-screen flex-col items-center justify-center px-4 py-10">
      <Link
        to="/"
        className="mb-8 flex items-center gap-3 rounded-xl focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-4"
      >
        <span className="flex h-10 w-10 items-center justify-center rounded-2xl bg-gradient-to-br from-slate-800 to-slate-950 text-sm font-semibold text-white shadow-sm">
          L
        </span>
        <span>
          <span className="block text-xl font-semibold tracking-tight text-slate-950">
            Learna
          </span>
          <span className="block text-sm text-slate-500">
            计划、记录与 AI 辅助的学习工作台
          </span>
        </span>
      </Link>

      <main className="relative w-full max-w-md overflow-hidden rounded-2xl border border-slate-200/90 bg-white p-6 shadow-sm sm:p-8">
        <span
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-emerald-500/30 to-transparent"
        />
        <Outlet />
      </main>
    </div>
  );
}
