import { apiRequest } from "../../shared/api/client";
import type {
  AccountResponse,
  LoginInput,
  RegisterInput,
  SessionResponse,
  UpdateAccountInput,
} from "./types";

export function fetchCurrentUser(): Promise<SessionResponse> {
  return apiRequest<SessionResponse>("/auth/me");
}

export function login(input: LoginInput): Promise<SessionResponse> {
  return apiRequest<SessionResponse>("/auth/login", {
    method: "POST",
    body: input,
  });
}

export function register(input: RegisterInput): Promise<SessionResponse> {
  const payload: RegisterInput = {
    email: input.email,
    password: input.password,
    timezone: input.timezone,
  };

  if (input.displayName) {
    payload.displayName = input.displayName;
  }

  return apiRequest<SessionResponse>("/auth/register", {
    method: "POST",
    body: payload,
  });
}

export function logout(): Promise<void> {
  return apiRequest<void>("/auth/logout", { method: "POST" });
}

export function updateAccount(input: UpdateAccountInput): Promise<AccountResponse> {
  return apiRequest<AccountResponse>("/account", { method: "PATCH", body: input });
}
