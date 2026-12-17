import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { useQueryClient } from "@tanstack/react-query";

import { ApiError } from "../../shared/api/errors";
import { setCsrfToken, setUnauthorizedHandler } from "../../shared/api/client";
import {
  fetchCurrentUser,
  login as loginRequest,
  logout as logoutRequest,
  register as registerRequest,
  updateAccount as updateAccountRequest,
} from "./api";
import { describeAuthError } from "./errors";
import type {
  LoginInput,
  RegisterInput,
  SessionResponse,
  UpdateAccountInput,
  User,
} from "./types";

export type AuthStatus =
  | "loading"
  | "authenticated"
  | "unauthenticated"
  | "error";

export interface AuthContextValue {
  status: AuthStatus;
  user: User | null;
  currentLearningDate: string | null;
  error: string | null;
  login: (input: LoginInput) => Promise<void>;
  register: (input: RegisterInput) => Promise<void>;
  logout: () => Promise<void>;
  reloadSession: () => Promise<void>;
  updateAccount: (input: UpdateAccountInput) => Promise<void>;
}

const AuthContext = createContext<AuthContextValue | null>(null);

function isUnauthorized(error: unknown): boolean {
  return error instanceof ApiError && error.status === 401;
}

export function AuthProvider({ children }: { children: ReactNode }) {
  const queryClient = useQueryClient();
  const [status, setStatus] = useState<AuthStatus>("loading");
  const [user, setUser] = useState<User | null>(null);
  const [currentLearningDate, setCurrentLearningDate] = useState<string | null>(
    null,
  );
  const [error, setError] = useState<string | null>(null);

  const clearSession = useCallback(() => {
    setCsrfToken(null);
    setUser(null);
    setCurrentLearningDate(null);
    setError(null);
    queryClient.clear();
  }, [queryClient]);

  const applySession = useCallback((session: SessionResponse) => {
    setCsrfToken(session.csrfToken);
    setUser(session.user);
    setCurrentLearningDate(session.currentLearningDate);
    setError(null);
    setStatus("authenticated");
  }, []);

  const reloadSession = useCallback(async () => {
    setStatus("loading");
    setError(null);

    try {
      const session = await fetchCurrentUser();
      applySession(session);
    } catch (caught) {
      if (isUnauthorized(caught)) {
        clearSession();
        setStatus("unauthenticated");
      } else {
        setError(describeAuthError(caught));
        setStatus("error");
      }
    }
  }, [applySession, clearSession]);

  useEffect(() => {
    setUnauthorizedHandler(() => {
      clearSession();
      setStatus("unauthenticated");
    });

    void reloadSession();

    return () => setUnauthorizedHandler(null);
  }, [clearSession, reloadSession]);

  const login = useCallback(
    async (input: LoginInput) => {
      const session = await loginRequest(input);
      queryClient.clear();
      applySession(session);
    },
    [applySession, queryClient],
  );

  const register = useCallback(
    async (input: RegisterInput) => {
      const session = await registerRequest(input);
      queryClient.clear();
      applySession(session);
    },
    [applySession, queryClient],
  );

  const logout = useCallback(async () => {
    try {
      await logoutRequest();
    } catch (caught) {
      if (!isUnauthorized(caught)) {
        throw caught;
      }
    }

    clearSession();
    setStatus("unauthenticated");
  }, [clearSession]);

  const updateAccount = useCallback(
    async (input: UpdateAccountInput) => {
      const response = await updateAccountRequest(input);
      setUser(response.user);
      setCurrentLearningDate(response.currentLearningDate);
      await queryClient.invalidateQueries();
    },
    [queryClient],
  );

  const value = useMemo<AuthContextValue>(
    () => ({
      status,
      user,
      currentLearningDate,
      error,
      login,
      register,
      logout,
      reloadSession,
      updateAccount,
    }),
    [
      status,
      user,
      currentLearningDate,
      error,
      login,
      register,
      logout,
      reloadSession,
      updateAccount,
    ],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useAuth(): AuthContextValue {
  const context = useContext(AuthContext);

  if (!context) {
    throw new Error("useAuth must be used inside an AuthProvider.");
  }

  return context;
}
