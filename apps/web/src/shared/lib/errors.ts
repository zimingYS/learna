import { ApiError } from "../api/errors";

export function errorMessage(error: unknown): string {
  if (error instanceof ApiError || error instanceof Error) {
    return error.message;
  }

  return "操作失败，请稍后重试。";
}

export function fieldError(error: unknown, field: string): string | undefined {
  if (error instanceof ApiError) {
    return error.details?.find((detail) => detail.field === field)?.message;
  }

  return undefined;
}

export function notFoundMessage(error: unknown): string {
  if (error instanceof ApiError && error.status === 404) {
    return "不存在或无权限访问";
  }

  return errorMessage(error);
}
