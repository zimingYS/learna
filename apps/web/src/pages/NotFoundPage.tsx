import { Link } from "react-router-dom";

export function NotFoundPage() {
  return (
    <section className="space-y-4">
      <p className="text-xs font-semibold uppercase tracking-[0.18em] text-slate-500">
        404
      </p>
      <h1 className="text-2xl font-semibold tracking-tight text-slate-950">
        页面不存在
      </h1>
      <p className="max-w-xl text-sm leading-6 text-slate-600">
        当前地址没有对应的页面，请返回首页继续。
      </p>
      <Link
        to="/"
        className="inline-flex items-center rounded-xl bg-slate-900 px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-slate-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2"
      >
        返回首页
      </Link>
    </section>
  );
}
