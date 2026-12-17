interface AuthStatusScreenProps {
  title: string;
  description: string;
  tone?: "status" | "error";
  actionLabel?: string;
  onAction?: () => void;
}

export function AuthStatusScreen({
  title,
  description,
  tone = "status",
  actionLabel,
  onAction,
}: AuthStatusScreenProps) {
  return (
    <div
      className="flex min-h-screen items-center justify-center bg-slate-50 px-4"
      role={tone === "error" ? "alert" : "status"}
    >
      <div className="w-full max-w-md rounded-2xl border border-slate-200 bg-white p-6 text-center shadow-sm">
        <h1 className="text-lg font-semibold tracking-tight text-slate-950">
          {title}
        </h1>
        <p className="mt-2 text-sm leading-6 text-slate-600">{description}</p>
        {actionLabel && onAction ? (
          <button
            type="button"
            onClick={onAction}
            className="mt-5 rounded-lg bg-slate-900 px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-slate-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2"
          >
            {actionLabel}
          </button>
        ) : null}
      </div>
    </div>
  );
}
