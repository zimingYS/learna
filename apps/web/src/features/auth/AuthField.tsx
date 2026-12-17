import type { InputHTMLAttributes } from "react";

interface AuthFieldProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "className"> {
  id: string;
  label: string;
  error?: string;
  hint?: string;
}

export function AuthField({
  id,
  label,
  error,
  hint,
  ...inputProps
}: AuthFieldProps) {
  const describedBy =
    [hint ? `${id}-hint` : null, error ? `${id}-error` : null]
      .filter(Boolean)
      .join(" ") || undefined;

  const borderClass = error
    ? "border-rose-400 focus:border-rose-500 focus:ring-rose-200"
    : "border-slate-300 focus:border-emerald-500 focus:ring-emerald-200";

  return (
    <div className="space-y-1.5">
      <label
        htmlFor={id}
        className="block text-sm font-medium text-slate-700"
      >
        {label}
      </label>
      <input
        id={id}
        {...inputProps}
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy}
        className={`w-full rounded-xl border bg-white px-3 py-2.5 text-sm text-slate-950 outline-none transition-colors placeholder:text-slate-400 focus:ring-2 ${borderClass}`}
      />
      {hint ? (
        <p id={`${id}-hint`} className="text-xs leading-5 text-slate-500">
          {hint}
        </p>
      ) : null}
      {error ? (
        <p
          id={`${id}-error`}
          role="alert"
          className="text-sm leading-5 text-rose-600"
        >
          {error}
        </p>
      ) : null}
    </div>
  );
}
