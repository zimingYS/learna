import {request} from "./http";

// ==================== 类型 ====================

export interface UserProfile {
  id: string;
  email: string;
  display_name: string;
  created_at: string;
  updated_at: string;
}

export interface UpdateProfileInput {
  display_name: string;
}

export interface ChangePasswordInput {
  current_password: string;
  new_password: string;
}

export interface DeleteAccountInput {
  password: string;
  confirm_email: string;
}

/** 导出是用户个人数据的 JSON 快照，业务分类由服务端决定。 */
export interface UserExportData {
  exported_at: string;
  user: UserProfile;
  [key: string]: unknown;
}

// ==================== API ====================

export function fetchProfile(): Promise<UserProfile> {
  return request<UserProfile>({url: "/users/me", method: "GET"});
}

export function updateProfile(input: UpdateProfileInput): Promise<UserProfile> {
  return request<UserProfile>({url: "/users/me", method: "PATCH", data: input});
}

export function changePassword(input: ChangePasswordInput): Promise<null> {
  return request<null>({url: "/users/me/password", method: "POST", data: input});
}

export function exportAccount(): Promise<UserExportData> {
  return request<UserExportData>({url: "/users/me/export", method: "GET"});
}

export function deleteAccount(input: DeleteAccountInput): Promise<null> {
  return request<null>({url: "/users/me", method: "DELETE", data: input});
}
