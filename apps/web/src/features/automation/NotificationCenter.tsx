import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { errorMessage } from "../../shared/lib/errors";

import {
  listNotifications,
  markAllNotificationsRead,
  markNotificationRead,
  type Notification,
} from "./api";

const kindLabels: Record<string, string> = {
  daily_brief: "每日简报",
  task_reminder: "任务提醒",
  goal_deadline: "截止提醒",
  overdue: "逾期提醒",
  report_ready: "报告已生成",
  vacation: "假期",
};

export function NotificationCenter({ dark = false }: { dark?: boolean }) {
  const queryClient = useQueryClient();
  const [open, setOpen] = useState(false);
  const notificationsQuery = useQuery({
    queryKey: ["notifications"],
    queryFn: () => listNotifications(),
    refetchInterval: 60_000,
  });
  const readMutation = useMutation({
    mutationFn: (notificationId: string) => markNotificationRead(notificationId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["notifications"] });
    },
  });
  const readAllMutation = useMutation({
    mutationFn: markAllNotificationsRead,
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["notifications"] });
    },
  });
  const unreadCount = notificationsQuery.data?.unreadCount ?? 0;

  return (
    <>
      <button
        type="button"
        aria-label={`通知（${unreadCount} 条未读）`}
        title="通知"
        onClick={() => setOpen(true)}
        className={`relative inline-flex h-9 w-9 items-center justify-center rounded-xl text-lg ${
          dark
            ? "text-slate-300 hover:bg-slate-800 hover:text-white"
            : "text-slate-600 hover:bg-slate-100"
        }`}
      >
        🔔
        {unreadCount > 0 ? (
          <span className="absolute -right-0.5 -top-0.5 min-w-4 rounded-full bg-rose-500 px-1 text-[10px] font-semibold leading-4 text-white">
            {unreadCount > 99 ? "99+" : unreadCount}
          </span>
        ) : null}
      </button>
      {open ? (
        <div className="fixed inset-0 z-50 flex justify-end bg-slate-950/30 p-4" onClick={() => setOpen(false)}>
          <div
            role="dialog"
            aria-modal="true"
            aria-label="通知"
            onClick={(event) => event.stopPropagation()}
            className="flex max-h-[80vh] w-full max-w-md flex-col overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-2xl"
          >
            <div className="flex items-center justify-between border-b border-slate-200 px-4 py-3">
              <h2 className="text-sm font-semibold text-slate-950">通知</h2>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  disabled={unreadCount === 0 || readAllMutation.isPending}
                  onClick={() => readAllMutation.mutate()}
                  className="text-xs text-slate-600 hover:text-slate-900 disabled:opacity-40"
                >
                  全部已读
                </button>
                <button
                  type="button"
                  onClick={() => setOpen(false)}
                  aria-label="关闭通知"
                  className="text-slate-400 hover:text-slate-700"
                >
                  ✕
                </button>
              </div>
            </div>
            {readMutation.isError || readAllMutation.isError ? (
              <p className="border-b border-rose-200 bg-rose-50 px-4 py-2 text-xs text-rose-700">
                {errorMessage(readMutation.error ?? readAllMutation.error)}
              </p>
            ) : null}
            <div className="overflow-y-auto p-3">
              {notificationsQuery.isError ? (
                <p className="p-2 text-sm text-rose-700">{errorMessage(notificationsQuery.error)}</p>
              ) : null}
              {notificationsQuery.data && notificationsQuery.data.items.length === 0 ? (
                <p className="p-6 text-center text-sm text-slate-500">暂无通知。</p>
              ) : null}
              <ul className="space-y-2">
                {notificationsQuery.data?.items.map((notification) => (
                  <NotificationItem
                    key={notification.id}
                    notification={notification}
                    onRead={() => readMutation.mutate(notification.id)}
                  />
                ))}
              </ul>
            </div>
          </div>
        </div>
      ) : null}
    </>
  );
}

function NotificationItem({
  notification,
  onRead,
}: {
  notification: Notification;
  onRead: () => void;
}) {
  const unread = !notification.readAt;
  return (
    <li
      className={`rounded-xl border p-3 text-sm ${
        unread ? "border-emerald-200 bg-emerald-50/60" : "border-slate-200 bg-white"
      }`}
    >
      <div className="flex items-start justify-between gap-2">
        <p className="font-medium text-slate-900">{notification.title}</p>
        {unread ? (
          <button
            type="button"
            onClick={onRead}
            className="shrink-0 text-xs text-emerald-700 hover:underline"
          >
            标为已读
          </button>
        ) : null}
      </div>
      <p className="mt-1 whitespace-pre-wrap text-xs leading-5 text-slate-600">{notification.body}</p>
      <p className="mt-1 text-[11px] text-slate-400">
        {kindLabels[notification.kind] ?? notification.kind} ·{" "}
        {new Date(notification.createdAt).toLocaleString()}
      </p>
    </li>
  );
}
