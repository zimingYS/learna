export interface ApiErrorDetail {
  field: string;
  message: string;
}

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly details: ApiErrorDetail[] | undefined;
  readonly requestId: string | undefined;

  constructor(
    status: number,
    code: string,
    message: string,
    details?: ApiErrorDetail[],
    requestId?: string,
  ) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.code = code;
    this.details = details;
    this.requestId = requestId;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function toDetails(value: unknown): ApiErrorDetail[] | undefined {
  if (!Array.isArray(value)) {
    return undefined;
  }

  const details: ApiErrorDetail[] = [];

  for (const item of value) {
    if (
      isRecord(item) &&
      typeof item.field === "string" &&
      typeof item.message === "string"
    ) {
      details.push({ field: item.field, message: item.message });
    }
  }

  return details.length > 0 ? details : undefined;
}

export async function apiErrorFromResponse(response: Response): Promise<ApiError> {
  const headerRequestId = response.headers.get("x-request-id") ?? undefined;

  try {
    const body: unknown = await response.json();

    if (isRecord(body) && isRecord(body.error)) {
      const { error } = body;

      if (typeof error.code === "string" && typeof error.message === "string") {
        return new ApiError(
          response.status,
          error.code,
          error.message,
          toDetails(error.details),
          typeof error.requestId === "string"
            ? error.requestId
            : headerRequestId,
        );
      }
    }
  } catch {
    // 非 JSON 错误（例如反向代理返回的纯文本或 HTML）；回退到状态码提示。
  }

  return new ApiError(
    response.status,
    "http_error",
    `请求失败（HTTP ${response.status}）`,
    undefined,
    headerRequestId,
  );
}
