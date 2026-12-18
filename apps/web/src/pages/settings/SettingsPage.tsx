import { useEffect, useState, type FormEvent } from "react";
import { useLocation, useNavigate } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import { COMMON_TIMEZONES } from "../../features/auth/timezone";
import { ReminderSection } from "../../features/automation/ReminderSection";
import { ReviewSettingsSection } from "../../features/practice/ReviewSettingsSection";
import { AvailabilitySection } from "../../features/availability/AvailabilitySection";
import { AccountPrivacySection } from "../../features/privacy/AccountPrivacySection";
import { MemorySection } from "../../features/privacy/MemorySection";
import { TagManager } from "../../features/tags/TagManager";
import { errorMessage } from "../../shared/lib/errors";
import { PageHeader } from "../../shared/ui/PageHeader";
import { Alert } from "../../shared/ui/states";
import {
  dangerButtonClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  selectClass,
} from "../../shared/ui/styles";

const settingSections = [
  { id: "settings-profile", label: "账户" },
  { id: "settings-availability", label: "可用时间" },
  { id: "settings-reminders", label: "提醒" },
  { id: "settings-review", label: "复习" },
  { id: "settings-privacy", label: "隐私与权限" },
  { id: "settings-memory", label: "AI 记忆" },
  { id: "settings-tags", label: "标签" },
  { id: "settings-session", label: "登录会话" },
] as const;

export function SettingsPage() {
  const { user, currentLearningDate, updateAccount, logout } = useAuth();
  const navigate = useNavigate();
  const location = useLocation();
  const [displayName, setDisplayName] = useState(user?.displayName ?? "");
  const [timezone, setTimezone] = useState(user?.timezone ?? "Asia/Shanghai");
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    if (user) {
      setDisplayName(user.displayName);
      setTimezone(user.timezone);
    }
  }, [user]);

  useEffect(() => {
    if (location.hash !== "#tags") {
      return;
    }
    const timer = window.setTimeout(() => {
      document.getElementById("tags")?.scrollIntoView({ behavior: "smooth", block: "start" });
    }, 0);
    return () => window.clearTimeout(timer);
  }, [location.hash]);

  if (!user) {
    return null;
  }

  const timezones = COMMON_TIMEZONES.includes(user.timezone as (typeof COMMON_TIMEZONES)[number])
    ? COMMON_TIMEZONES
    : [user.timezone, ...COMMON_TIMEZONES];

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPending(true);
    setError(null);
    setSuccess(null);

    try {
      await updateAccount({
        displayName: displayName.trim(),
        timezone,
      });
      setSuccess("账户已更新。新的学习时区从之后的学习日归属开始生效。");
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setPending(false);
    }
  }

  async function handleLogout() {
    setPending(true);
    setError(null);
    try {
      await logout();
      navigate("/login", { replace: true });
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setPending(false);
    }
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="设置"
        description={`当前学习日 ${currentLearningDate ?? "—"} · 账户时区 ${user.timezone}`}
      />

      <nav
        aria-label="设置分区"
        className="-mx-1 flex gap-2 overflow-x-auto px-1 pb-1 lg:hidden"
      >
        {settingSections.map((section) => (
          <a
            key={section.id}
            href={`#${section.id}`}
            className="whitespace-nowrap rounded-full border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium text-slate-600 transition-colors hover:border-emerald-200 hover:bg-emerald-50 hover:text-emerald-800 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2"
          >
            {section.label}
          </a>
        ))}
      </nav>

      <div className="grid gap-6 lg:grid-cols-[176px_minmax(0,1fr)] lg:items-start">
        <nav
          aria-label="设置分区"
          className="hidden lg:sticky lg:top-8 lg:block"
        >
          <p className="px-3 pb-1 text-[11px] font-semibold uppercase tracking-[0.18em] text-slate-400">
            设置分区
          </p>
          <div className="space-y-0.5">
            {settingSections.map((section) => (
              <a
                key={section.id}
                href={`#${section.id}`}
                className="block rounded-lg px-3 py-2 text-sm text-slate-600 transition-colors hover:bg-slate-100 hover:text-slate-950 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 focus-visible:ring-offset-2"
              >
                {section.label}
              </a>
            ))}
          </div>
        </nav>

        <div className="min-w-0 space-y-6">
      <section id="settings-profile" className="max-w-2xl scroll-mt-24 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
        <form onSubmit={handleSubmit} className="space-y-5">
          {error ? <Alert>{error}</Alert> : null}
          {success ? <Alert tone="success">{success}</Alert> : null}

          <div>
            <label className="mb-1.5 block text-sm font-medium text-slate-700">
              邮箱
            </label>
            <input value={user.email} readOnly disabled className={inputClass} />
            <p className="mt-1.5 text-xs text-slate-500">当前版本不支持修改邮箱。</p>
          </div>

          <div>
            <label htmlFor="settings-display-name" className="mb-1.5 block text-sm font-medium text-slate-700">
              显示名
            </label>
            <input
              id="settings-display-name"
              value={displayName}
              onChange={(event) => setDisplayName(event.target.value)}
              maxLength={80}
              required
              className={inputClass}
            />
          </div>

          <div>
            <label htmlFor="settings-timezone" className="mb-1.5 block text-sm font-medium text-slate-700">
              学习时区
            </label>
            <select
              id="settings-timezone"
              value={timezone}
              onChange={(event) => setTimezone(event.target.value)}
              className={selectClass}
            >
              {timezones.map((zone) => (
                <option key={zone} value={zone}>
                  {zone}
                </option>
              ))}
            </select>
            <p className="mt-1.5 text-xs leading-5 text-slate-500">
              学习日以该时区本地时间的 04:00 为分界。修改时区只影响之后的学习日归属，不重算历史档案与计划日期。
            </p>
          </div>

          <button type="submit" disabled={pending} className={primaryButtonClass}>
            {pending ? "保存中…" : "保存设置"}
          </button>
        </form>
      </section>

          <div id="settings-availability" className="scroll-mt-24">
            <AvailabilitySection />
          </div>

          <div id="settings-reminders" className="scroll-mt-24">
            <ReminderSection />
          </div>

          <div id="settings-review" className="scroll-mt-24">
            <ReviewSettingsSection />
          </div>

          <div id="settings-privacy" className="scroll-mt-24">
            <AccountPrivacySection />
          </div>

          <div id="settings-memory" className="scroll-mt-24">
            <MemorySection />
          </div>

          <div id="settings-tags" className="scroll-mt-24">
            <TagManager />
          </div>

          <section
            id="settings-session"
            className="max-w-2xl scroll-mt-24 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm"
          >
            <h2 className="text-base font-semibold text-slate-950">登录会话</h2>
        <p className="mt-1 text-sm leading-6 text-slate-600">
          退出后，本设备上的会话会被清除，并返回登录页。
        </p>
            <div className="mt-4 flex gap-2">
              <button
                type="button"
                onClick={handleLogout}
                disabled={pending}
                className={dangerButtonClass}
              >
                {pending ? "处理中…" : "退出登录"}
              </button>
              <button
                type="button"
                onClick={() => navigate("/")}
                className={secondaryButtonClass}
              >
                返回首页
              </button>
            </div>
          </section>
        </div>
      </div>
    </div>
  );
}
