import { useState, type FormEvent } from "react";
import { Link, useLocation } from "react-router-dom";

import { AuthField } from "../../features/auth/AuthField";
import { useAuth } from "../../features/auth/AuthProvider";
import { describeAuthError } from "../../features/auth/errors";
import {
  COMMON_TIMEZONES,
  getDefaultTimezone,
} from "../../features/auth/timezone";
import { ApiError } from "../../shared/api/errors";

type RegisterField =
  | "displayName"
  | "email"
  | "password"
  | "confirmPassword"
  | "timezone";

type RegisterFieldErrors = Partial<Record<RegisterField, string>>;

const SERVER_FIELD_BY_NAME = new Map<string, RegisterField>([
  ["displayName", "displayName"],
  ["email", "email"],
  ["password", "password"],
  ["timezone", "timezone"],
]);

export function RegisterPage() {
  const { register } = useAuth();
  const location = useLocation();
  const [displayName, setDisplayName] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [timezone, setTimezone] = useState(getDefaultTimezone);
  const [fieldErrors, setFieldErrors] = useState<RegisterFieldErrors>({});
  const [formError, setFormError] = useState<string | null>(null);
  const [isSubmitting, setIsSubmitting] = useState(false);

  function clearFieldError(field: RegisterField) {
    setFieldErrors((current) => ({ ...current, [field]: undefined }));
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();

    const normalizedEmail = email.trim();
    const normalizedDisplayName = displayName.trim();
    const normalizedTimezone = timezone.trim();
    const nextErrors: RegisterFieldErrors = {};

    if (!normalizedEmail) {
      nextErrors.email = "请输入邮箱";
    }

    if (!password) {
      nextErrors.password = "请输入密码";
    } else if (Array.from(password).length < 8) {
      nextErrors.password = "密码至少需要 8 个字符";
    }

    if (password !== confirmPassword) {
      nextErrors.confirmPassword = "两次输入的密码不一致";
    }

    if (!normalizedTimezone) {
      nextErrors.timezone = "请输入 IANA 时区，例如 Asia/Shanghai";
    }

    setFieldErrors(nextErrors);
    setFormError(null);

    if (Object.keys(nextErrors).length > 0) {
      return;
    }

    setIsSubmitting(true);

    try {
      await register({
        email: normalizedEmail,
        password,
        timezone: normalizedTimezone,
        ...(normalizedDisplayName ? { displayName: normalizedDisplayName } : {}),
      });
    } catch (caught) {
      if (caught instanceof ApiError && caught.details) {
        const serverFieldErrors: RegisterFieldErrors = {};

        for (const detail of caught.details) {
          const field = SERVER_FIELD_BY_NAME.get(detail.field);

          if (field) {
            serverFieldErrors[field] = detail.message;
          }
        }

        if (Object.keys(serverFieldErrors).length > 0) {
          setFieldErrors(serverFieldErrors);
          return;
        }
      }

      setFormError(describeAuthError(caught));
    } finally {
      setIsSubmitting(false);
    }
  }

  return (
    <div className="space-y-6">
      <header>
        <p className="text-xs font-semibold uppercase tracking-[0.18em] text-emerald-700">
          新账号
        </p>
        <h1 className="mt-2 text-2xl font-semibold tracking-tight text-slate-950">
          创建 Learna 账号
        </h1>
        <p className="mt-2 text-sm leading-6 text-slate-600">
          注册后即可使用今日页与个人学习工作台。
        </p>
      </header>

      <form className="space-y-4" onSubmit={handleSubmit} noValidate>
        <AuthField
          id="register-email"
          label="邮箱"
          type="email"
          name="email"
          autoComplete="email"
          placeholder="you@example.com"
          value={email}
          onChange={(event) => {
            setEmail(event.target.value);
            clearFieldError("email");
          }}
          error={fieldErrors.email}
          required
        />

        <AuthField
          id="register-display-name"
          label="显示名（可选）"
          type="text"
          name="displayName"
          autoComplete="name"
          placeholder="留给首页问候使用"
          value={displayName}
          onChange={(event) => {
            setDisplayName(event.target.value);
            clearFieldError("displayName");
          }}
          error={fieldErrors.displayName}
        />

        <AuthField
          id="register-password"
          label="密码"
          type="password"
          name="password"
          autoComplete="new-password"
          hint="至少 8 个字符。"
          value={password}
          onChange={(event) => {
            setPassword(event.target.value);
            clearFieldError("password");
          }}
          error={fieldErrors.password}
          required
        />

        <AuthField
          id="register-confirm-password"
          label="确认密码"
          type="password"
          name="confirmPassword"
          autoComplete="new-password"
          value={confirmPassword}
          onChange={(event) => {
            setConfirmPassword(event.target.value);
            clearFieldError("confirmPassword");
          }}
          error={fieldErrors.confirmPassword}
          required
        />

        <AuthField
          id="register-timezone"
          label="学习时区"
          type="text"
          name="timezone"
          list="register-timezone-options"
          hint="使用 IANA 时区名；学习日以账户时区凌晨 4:00 划分。"
          value={timezone}
          onChange={(event) => {
            setTimezone(event.target.value);
            clearFieldError("timezone");
          }}
          error={fieldErrors.timezone}
          required
        />
        <datalist id="register-timezone-options">
          {COMMON_TIMEZONES.map((zone) => (
            <option key={zone} value={zone} />
          ))}
        </datalist>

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
          className="w-full rounded-xl bg-slate-900 px-4 py-2.5 text-sm font-semibold text-white transition-colors hover:bg-slate-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60"
        >
          {isSubmitting ? "注册中…" : "注册"}
        </button>
      </form>

      <p className="text-center text-sm text-slate-600">
        已有账号？{" "}
        <Link
          to="/login"
          state={location.state}
          className="font-medium text-emerald-700 hover:text-emerald-600"
        >
          去登录
        </Link>
      </p>
    </div>
  );
}
