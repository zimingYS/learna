from __future__ import annotations


class LlmError(Exception):
    """LLM 调用失败的统一基类; code 进内部信封, status_code 决定 HTTP"""

    code: str = "AI_UPSTREAM_ERROR"
    status_code: int = 502

    def __init__(self, message: str, *, detail: str | None = None) -> None:
        super().__init__(message)
        self.message = message
        # detail 只进日志与响应信封, 可能含 provider 返回片段, 但绝不含我方密钥
        self.detail = detail


class LlmNotConfigured(LlmError):
    """三项 LLM 配置缺任一项; 属部署问题, 回 503 而非 401"""

    code = "AI_NOT_CONFIGURED"
    status_code = 503


class LlmTimeout(LlmError):
    """模型侧超时, 与「我方请求没人接」区分开, 便于前端提示重试"""

    code = "AI_UPSTREAM_TIMEOUT"
    status_code = 504


class LlmUpstreamError(LlmError):
    """连接失败 / 非 2xx / 响应非 JSON 的外层结构损坏"""

    code = "AI_UPSTREAM_ERROR"
    status_code = 502


class LlmOutputInvalid(LlmError):
    """拿到的 JSON 不是预期结构; 与上游 5xx 区分, 便于判断是模型不听话还是服务挂了"""

    code = "AI_OUTPUT_INVALID"
    status_code = 502
