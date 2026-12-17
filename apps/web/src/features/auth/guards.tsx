import type { ReactNode } from "react";
import { Navigate, useLocation } from "react-router-dom";

import { AuthStatusScreen } from "./AuthStatusScreen";
import { useAuth } from "./AuthProvider";
import { resolvePostAuthTarget } from "./redirect";

function LoadingScreen() {
  return (
    <AuthStatusScreen
      title="正在确认登录状态"
      description="正在检查账户会话，请稍候。"
    />
  );
}

function UnavailableScreen({
  error,
  onRetry,
}: {
  error: string | null;
  onRetry: () => void;
}) {
  return (
    <AuthStatusScreen
      title="暂时无法确认登录状态"
      description={error ?? "请检查网络或稍后重试。"}
      tone="error"
      actionLabel="重试"
      onAction={onRetry}
    />
  );
}

export function RequireAuth({ children }: { children: ReactNode }) {
  const { status, error, reloadSession } = useAuth();
  const location = useLocation();

  if (status === "loading") {
    return <LoadingScreen />;
  }

  if (status === "error") {
    return (
      <UnavailableScreen
        error={error}
        onRetry={() => {
          void reloadSession();
        }}
      />
    );
  }

  if (status === "unauthenticated") {
    return <Navigate to="/login" replace state={{ from: location }} />;
  }

  return <>{children}</>;
}

export function GuestOnly({ children }: { children: ReactNode }) {
  const { status, error, reloadSession } = useAuth();
  const location = useLocation();

  if (status === "loading") {
    return <LoadingScreen />;
  }

  if (status === "error") {
    return (
      <UnavailableScreen
        error={error}
        onRetry={() => {
          void reloadSession();
        }}
      />
    );
  }

  if (status === "authenticated") {
    return <Navigate to={resolvePostAuthTarget(location.state)} replace />;
  }

  return <>{children}</>;
}
