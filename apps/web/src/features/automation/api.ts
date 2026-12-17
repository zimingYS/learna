import { apiRequest } from "../../shared/api/client";

export interface ReminderSettings {
  dailyBriefEnabled: boolean;
  dailyBriefTime: string;
  taskRemindersEnabled: boolean;
  taskReminderLeadMinutes: number;
  deadlineT24: boolean;
  deadlineT2: boolean;
  quietStart: string;
  quietEnd: string;
  hardDeadlineDuringQuiet: boolean;
  hardDeadlineDuringVacation: boolean;
}

export interface Vacation {
  id: string;
  startDate: string;
  endDate: string | null;
  note: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface VacationList {
  items: Vacation[];
}

export function getReminderSettings(): Promise<ReminderSettings> {
  return apiRequest<ReminderSettings>("/account/reminder-settings");
}

export function updateReminderSettings(
  input: Partial<ReminderSettings>,
): Promise<ReminderSettings> {
  return apiRequest<ReminderSettings>("/account/reminder-settings", {
    method: "PUT",
    body: input,
  });
}

export function listVacations(): Promise<VacationList> {
  return apiRequest<VacationList>("/vacations");
}

export function createVacation(input: {
  startDate?: string;
  endDate?: string | null;
  note?: string;
}): Promise<Vacation> {
  return apiRequest<Vacation>("/vacations", { method: "POST", body: input });
}

export function updateVacation(
  vacationId: string,
  input: { endDate?: string | null; note?: string | null },
): Promise<Vacation> {
  return apiRequest<Vacation>(`/vacations/${vacationId}`, {
    method: "PATCH",
    body: input,
  });
}

export function deleteVacation(vacationId: string): Promise<void> {
  return apiRequest<void>(`/vacations/${vacationId}`, { method: "DELETE" });
}

export interface Notification {
  id: string;
  projectId: string | null;
  kind: string;
  title: string;
  body: string;
  relatedType: string | null;
  relatedId: string | null;
  createdAt: string;
  readAt: string | null;
}

export interface NotificationList {
  items: Notification[];
  unreadCount: number;
}

export function listNotifications(unreadOnly = false): Promise<NotificationList> {
  return apiRequest<NotificationList>(
    `/notifications${unreadOnly ? "?unreadOnly=true" : ""}`,
  );
}

export function markNotificationRead(notificationId: string): Promise<void> {
  return apiRequest<void>(`/notifications/${notificationId}/read`, {
    method: "POST",
  });
}

export function markAllNotificationsRead(): Promise<{ updated: number }> {
  return apiRequest<{ updated: number }>("/notifications/read-all", {
    method: "POST",
  });
}
