import axios, {type AxiosRequestConfig} from "axios";

// 后端统一响应信封
export interface ApiResponse<T> {
  code: string;
  message: string;
  data: T | null;
  request_id: string;
}

// 统一 API 错误对象
interface ApiErrorOptions {
  code?: string;
  request_id?: string;
  status?: number;
}

export class ApiError extends Error {
  readonly code?: string;
  readonly request_id?: string;
  readonly status?: number;

  constructor(message: string, options: ApiErrorOptions = {}) {
    super(message);

    this.name = "ApiError";
    this.code = options.code;
    this.request_id = options.request_id;
    this.status = options.status;
  }
}

export const TOKEN_KEY = "learna_token";
export const USER_KEY = "learna_user";

// Axios 实例
const http = axios.create({
  baseURL: "/api/v1",
  timeout: 12_000,
});

// 请求拦截器, 自动注入JWT
http.interceptors.request.use((config) => {
  const token = localStorage.getItem(TOKEN_KEY);

  if (token) {
    config.headers.Authorization = `Bearer ${token}`;
  }

  return config;
})

// 响应拦截器，统一处理认证失败
http.interceptors.response.use(
  (response) => response,

  (error: unknown) => {
    if (axios.isAxiosError(error) && error.response?.status === 401) {
      const requestUrl = error.config?.url ?? "";

      // 登录和注册接口不参与 Token 过期跳转
      const isAuthRequest = requestUrl.endsWith("/auth/login") || requestUrl.endsWith("/auth/register");

      if (!isAuthRequest) {
        // 清理认证缓存
        localStorage.removeItem(TOKEN_KEY);
        localStorage.removeItem(USER_KEY);

        // 整页跳转，让 Pinia 重新初始化
        window.location.href = "/login";
      }
    }

    // 向上抛出错误
    return Promise.reject(error);
  }
)

// 统一把请求异常转成可直接展示的中文文案
export function describeError(error: unknown): string {
  if (error instanceof ApiError) {
    return localizeErrorMessage(error.message, error.status);
  }

  if (error instanceof Error) {
    return localizeErrorMessage(error.message);
  }

  return "请求失败，请稍后重试";
}

const STATUS_MESSAGES: Record<number, string> = {
  400: "请求参数有误，请检查后重试",
  401: "登录状态已失效，请重新登录",
  403: "没有权限执行此操作",
  404: "请求的内容不存在或已被删除",
  409: "当前数据已发生变化，请刷新后重试",
  422: "请求参数有误，请检查后重试",
  429: "操作过于频繁，请稍后重试",
  500: "服务器内部错误，请稍后重试",
  502: "上游服务暂时不可用，请稍后重试",
  503: "服务暂时不可用，请稍后重试",
  504: "服务响应超时，请稍后重试",
};

const CHINESE_PATTERN = /[\u3400-\u9fff]/;

/** 后端/网络错误中文化：已有中文消息原样保留，英文或空消息按状态码映射。 */
export function localizeErrorMessage(message?: string, status?: number): string {
  const trimmed = message?.trim();
  if (trimmed && CHINESE_PATTERN.test(trimmed)) {
    return trimmed;
  }
  if (status !== undefined && STATUS_MESSAGES[status]) {
    return STATUS_MESSAGES[status]!;
  }
  if (trimmed && /timeout/i.test(trimmed)) {
    return "请求超时，请稍后重试";
  }
  if (trimmed && /network error|failed to fetch|connection/i.test(trimmed)) {
    return "无法连接服务器，请检查网络后重试";
  }
  if (trimmed && /canceled|cancelled|abort/i.test(trimmed)) {
    return "请求已取消";
  }
  return "请求失败，请稍后重试";
}

// 判断未知数据是否为普通对象
function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

// 从未知对象中安全读取字符串字段
function getStringField(
  record: Record<string, unknown> | undefined,
  key: string,
): string | undefined {
  const value = record?.[key];

  return typeof value === "string" ? value : undefined;
}

// 统一请求出口
export async function request<T>(
  config: AxiosRequestConfig,
): Promise<T> {
  try {
    const response = await http.request<ApiResponse<T>>(config);
    const envelope = response.data;

    if (envelope.code !== "200") {
      throw new ApiError(localizeErrorMessage(envelope.message, response.status), {
        code: envelope.code,
        request_id: envelope.request_id,
        status: response.status,
      });
    }

    return envelope.data as T;
  } catch (error: unknown) {
    if (error instanceof ApiError) {
      throw error;
    }

    // 处理 Axios HTTP 错误和网络错误
    if (axios.isAxiosError(error)) {
      const status = error.response?.status;

      const body = isRecord(error.response?.data)
        ? error.response?.data
        : undefined;

      const bodyMessage = getStringField(body, "message");

      throw new ApiError(localizeErrorMessage(bodyMessage, status), {
        code: getStringField(body, "code"),
        request_id: getStringField(body, "request_id"),
        status,
      });
    }

    if (error instanceof Error) {
      throw new ApiError(localizeErrorMessage(error.message));
    }

    throw new ApiError("请求失败，请稍后重试");
  }
}

export default http;
