const UNSAFE_METHODS = new Set(["POST", "PUT", "PATCH", "DELETE"]);

export class ApiError extends Error {
  constructor(message, { status = 0, code = "http_error", details = null } = {}) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.code = code;
    this.details = details;
  }
}

export class LearnaApiClient {
  constructor(baseUrl) {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
    this.cookie = "";
    this.csrfToken = "";
    this.user = null;
    this.currentLearningDate = null;
  }

  absorbCookies(response) {
    if (typeof response.headers.getSetCookie !== "function") {
      return;
    }

    for (const cookieLine of response.headers.getSetCookie()) {
      const pair = cookieLine.split(";", 1)[0];
      if (!pair.startsWith("learna_session=")) {
        continue;
      }
      this.cookie = /Max-Age=0/i.test(cookieLine) ? "" : pair;
    }
  }

  captureSession(payload) {
    if (payload === null || typeof payload !== "object") {
      return;
    }
    if (typeof payload.csrfToken === "string") {
      this.csrfToken = payload.csrfToken;
    }
    if (typeof payload.currentLearningDate === "string") {
      this.currentLearningDate = payload.currentLearningDate;
    }
    if (payload.user !== undefined) {
      this.user = payload.user;
    }
  }

  async request(method, path, body, options = {}) {
    const headers = { Accept: "application/json" };
    if (body !== undefined) {
      headers["Content-Type"] = "application/json";
    }
    if (this.cookie) {
      headers.Cookie = this.cookie;
    }
    if (UNSAFE_METHODS.has(method) && this.csrfToken && options.csrf !== false) {
      headers["X-CSRF-Token"] = this.csrfToken;
    }

    const startedAt = performance.now();
    const response = await fetch(`${this.baseUrl}${path}`, {
      method,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
      signal: options.signal ?? AbortSignal.timeout(options.timeoutMs ?? 15_000),
    });
    this.absorbCookies(response);

    const contentType = response.headers.get("content-type") ?? "";
    let payload = null;
    if (response.status !== 204) {
      if (contentType.includes("application/json")) {
        payload = await response.json().catch(() => null);
      } else {
        const text = await response.text();
        payload = text ? { raw: text } : null;
      }
    }
    const durationMs = performance.now() - startedAt;

    if (!response.ok) {
      const apiError = payload?.error;
      throw new ApiError(apiError?.message ?? `请求失败（HTTP ${response.status}）`, {
        status: response.status,
        code: apiError?.code ?? "http_error",
        details: apiError?.details ?? null,
      });
    }

    this.captureSession(payload);
    return { data: payload, status: response.status, durationMs };
  }

  register(input) {
    return this.request("POST", "/api/v1/auth/register", input);
  }

  login(input) {
    return this.request("POST", "/api/v1/auth/login", input);
  }

  logout() {
    return this.request("POST", "/api/v1/auth/logout");
  }

  me() {
    return this.request("GET", "/api/v1/auth/me");
  }
}
