import { useState, type FormEvent } from "react";
import { Link, useLocation } from "react-router-dom";

import { AuthField } from "../../features/auth/AuthField";
import { useAuth } from "../../features/auth/AuthProvider";
import { describeAuthError } from "../../features/auth/errors";

interface LoginFieldErrors {
  email?: string;
  password?: string;
}

export function LoginPage() {
  const { login } = useAuth();
  const location = useLocation();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [fieldErrors, setFieldErrors] = useState<LoginFieldErrors>({});
  const [formError, setFormError] = useState<string | null>(null);
  const [isSubmitting, setIsSubmitting] = useState(false);

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();

    const normalizedEmail = email.trim();
    const nextErrors: LoginFieldErrors = {};

    if (!normalizedEmail) {
      nextErrors.email = "请输入邮箱";
    }
    if (!password) {
      nextErrors.password = "请输入密码";
    }

    setFieldErrors(nextErrors);
    setFormError(null);

    if (Object.keys(nextErrors).length > 0) {
      return;
    }

    setIsSubmitting(true);

    try {
      await login({ email: normalizedEmail, password });
    } catch (caught) {
      setFormError(describeAuthError(caught));
    } finally {
      setIsSubmitting(false);
    }
  }

  return (
    <div className="space-y-6">
      <header>
        <p className="text-xs font-semibold uppercase tracking-[0.18em] text-emerald-700">
          欢迎回来
        </p>
        <h1 className="mt-2 text-2xl font-semibold tracking-tight text-slate-950">
          登录 Learna
        </h1>
        <p className="mt-2 text-sm leading-6 text-slate-600">
          用账号进入你的学习工作台。
        </p>
      </header>

      <form className="space-y-4" onSubmit={handleSubmit} noValidate>
        <AuthField
          id="login-email"
          label="邮箱"
          type="email"
          name="email"
          autoComplete="email"
          placeholder="you@example.com"
          value={email}
          onChange={(event) => {
            setEmail(event.target.value);
            setFieldErrors((current) => ({ ...current, email: undefined }));
          }}
          error={fieldErrors.email}
          required
        />

        <AuthField
          id="login-password"
          label="密码"
          type="password"
          name="password"
          autoComplete="current-password"
          value={password}
          onChange={(event) => {
            setPassword(event.target.value);
            setFieldErrors((current) => ({ ...current, password: undefined }));
          }}
          error={fieldErrors.password}
          required
        />

        {formError ? (
          <p
            role="alert"
            className="rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-sm leading-5 text-rose-700"
          >
            {formError}
          </p>
        ) : null}

        <button
          type="submit"
          disabled={isSubmitting}
          className="inline-flex w-full items-center justify-center gap-2 whitespace-nowrap rounded-xl bg-slate-900 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition-[color,background-color,box-shadow,transform] duration-150 hover:bg-slate-800 hover:shadow-md active:translate-y-px focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60 disabled:active:translate-y-0"
        >
          {isSubmitting ? "登录中…" : "登录"}
        </button>
      </form>

      <p className="text-center text-sm text-slate-600">
        还没有账号？{" "}
        <Link
          to="/register"
          state={location.state}
          className="font-medium text-emerald-700 hover:text-emerald-600"
        >
          创建一个
        </Link>
      </p>
    </div>
  );
}
