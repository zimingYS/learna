from __future__ import annotations

from functools import lru_cache

from pydantic import Field
from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    model_config = SettingsConfigDict(
        # 根 .env 兜底(README 让在根目录 cp .env.example), ai-service/.env 可覆盖
        # 容器内 ../.env 不存在, 缺失文件会被静默跳过, 密钥只走环境变量
        env_file=("../.env", ".env"),
        env_file_encoding="utf-8",
        env_ignore_empty=True,
        extra="ignore",
    )

    ai_service_token: str | None = None

    # LLM 走 OpenAI 兼容协议, 三项都显式配置才算可用; 不设默认值,
    # 避免换 provider 时静默连到旧端点或旧模型
    llm_base_url: str | None = None
    llm_api_key: str | None = None
    llm_model: str | None = None
    llm_timeout_seconds: float = Field(default=60.0, gt=0, le=300)
    llm_max_output_tokens: int = Field(default=2048, gt=0, le=16384)

    @property
    def internal_token(self) -> str:
        """内部凭据; 去首尾空白(密钥文件常带换行), 空串等价于未配置"""
        return (self.ai_service_token or "").strip()

    @property
    def llm_api_base(self) -> str:
        """规范化后的 base_url; 末尾斜杠会在拼 /chat/completions 时重复"""
        return (self.llm_base_url or "").strip().rstrip("/")

    @property
    def llm_secret(self) -> str:
        return (self.llm_api_key or "").strip()

    @property
    def llm_name(self) -> str:
        return (self.llm_model or "").strip()

    @property
    def llm_ready(self) -> bool:
        """三个必填项齐备才允许发起调用(fail-closed), 缺一项都按未配置处理"""
        return bool(self.llm_api_base and self.llm_secret and self.llm_name)


@lru_cache(maxsize=1)
def get_settings() -> Settings:
    return Settings()
