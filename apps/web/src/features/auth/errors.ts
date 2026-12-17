import { ApiError } from "../../shared/api/errors";

/** Turn API and network failures into a message that is safe to show in auth UI. */
export function describeAuthError(error: unknown): string {
  if (error instanceof ApiError) {
    if (error.details && error.details.length > 0) {
      return error.details.map((detail) => detail.message).join("；");
    }

    return error.message;
  }

  if (error instanceof Error && error.message) {
    return error.message;
  }

  return "操作失败，请稍后重试。";
}
